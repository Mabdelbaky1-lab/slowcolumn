//! Unpacks one part of the container piece by piece. The memory stays the same however long the part is:
//! 64 KB for the packed bytes, 32 KB of history and a window of about 256 KB for the unpacked text.

use crate::crc::crc32;
use crate::source::{Problem, Source};
use alloc::{boxed::Box, vec, vec::Vec};

const IN: usize = 1 << 16;
const HISTORY: usize = 1 << 15;
const WINDOW: usize = 1 << 18;
/// Room for three letters, the longest repeat (258) and the 16-byte steps of the copy loop.
const SPARE: usize = 320;
/// No element of a healthy workbook is longer than this.
const LONGEST: usize = 1 << 25;

/// What the reader of the text wants next.
pub enum Flow {
    /// So many bytes are done. The rest is offered again together with new text.
    Used(usize),
    /// The reader has seen enough of this part.
    Enough,
}

pub trait Sink {
    fn take(&mut self, text: &[u8], last: bool) -> Result<Flow, Problem>;
    /// How many packed bytes stand behind the text that comes next. For the question "what makes the file big".
    fn packed(&mut self, _bytes: u64) {}
}

/// How far the whole run has come. It has stages with their own part of the way, so that a bar on a page never goes back.
#[derive(Clone, Copy)]
pub struct Meter {
    from: f64,
    to: f64,
    all: u64,
    pub done: u64,
}
impl Meter {
    /// The next stage goes from one point of the way to another and has so much to do.
    pub fn stage(from: f64, to: f64, all: u64) -> Meter {
        Meter { from, to, all, done: 0 }
    }
    pub fn part(&self) -> f64 {
        let x = if self.all == 0 { 1.0 } else { (self.done as f64 / self.all as f64).min(1.0) };
        self.from + (self.to - self.from) * x
    }
}

/// Where a part lies in the container and what the container promises about it.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub at: u64,
    pub packed: u64,
    pub size: u64,
    pub crc: u32,
    pub stored: bool,
}

pub fn unpack(src: &mut dyn Source, place: Place, sink: &mut dyn Sink, meter: &mut Meter) -> Result<(), Problem> {
    let mut out = Out { buf: vec![0; HISTORY + WINDOW + SPARE], o: 0, start: 0, summed: 0, crc: 0, total: 0, place, packed: 0, sink };
    let mut input = In { src, at: place.at, left: place.packed, buf: vec![0; IN], p: 0, e: 0, bits: 0, n: 0, pad: 0, meter };
    if place.stored {
        while input.left > 0 {
            let room = out.buf.len() - out.o - SPARE;
            let n = (input.left.min(IN as u64) as usize).min(room);
            let o = out.o;
            input.direct(&mut out.buf[o..o + n])?;
            out.o += n;
            out.packed = place.packed - input.left;
            if out.o + IN + SPARE > out.buf.len() && out.flush(false)? {
                return Ok(());
            }
        }
    } else if inflate(&mut input, &mut out)? {
        return Ok(());
    }
    out.flush(true).map(|_| ())
}

struct In<'a> {
    src: &'a mut dyn Source,
    at: u64,
    left: u64,
    buf: Vec<u8>,
    p: usize,
    e: usize,
    bits: u64,
    n: u32,
    /// Bits in the register that are not from the file. Using one of them means that the end is missing.
    pad: u32,
    meter: &'a mut Meter,
}

impl In<'_> {
    /// Bytes of the part that are already unpacked.
    fn used(&self, all: u64) -> u64 {
        all - self.left - (self.e - self.p) as u64
    }
    fn direct(&mut self, to: &mut [u8]) -> Result<(), Problem> {
        self.src.read_at(self.at, to)?;
        self.at += to.len() as u64;
        self.left -= to.len() as u64;
        self.meter.done += to.len() as u64;
        if self.src.go_on(self.meter.part()) {
            Ok(())
        } else {
            Err(Problem::Stopped)
        }
    }
    /// At least 56 bits in the register.
    #[inline(always)]
    fn fill(&mut self) -> Result<(), Problem> {
        if self.p + 8 <= self.e {
            let w = u64::from_le_bytes(self.buf[self.p..self.p + 8].try_into().unwrap_or([0; 8]));
            self.bits |= w << self.n;
            self.p += ((63 - self.n) >> 3) as usize;
            self.n |= 56;
            return Ok(());
        }
        self.more()
    }
    #[cold]
    #[inline(never)]
    fn more(&mut self) -> Result<(), Problem> {
        if self.pad > self.n {
            return Err(Problem::CutOff);
        }
        let rest = self.e - self.p;
        self.buf.copy_within(self.p..self.e, 0);
        self.p = 0;
        self.e = rest;
        let want = self.left.min((IN - rest) as u64) as usize;
        if want > 0 {
            let mut buf = core::mem::take(&mut self.buf);
            let r = self.direct(&mut buf[rest..rest + want]);
            self.buf = buf;
            r?;
            self.e += want;
        }
        while self.n <= 56 {
            let x = if self.p < self.e {
                self.p += 1;
                self.buf[self.p - 1]
            } else {
                self.pad += 8;
                0
            };
            self.bits |= (x as u64) << self.n;
            self.n += 8;
        }
        Ok(())
    }
    #[inline(always)]
    fn get(&mut self, k: u32) -> u32 {
        let v = self.bits & ((1u64 << k) - 1);
        self.bits >>= k;
        self.n = self.n.wrapping_sub(k);
        v as u32
    }
    #[inline(always)]
    fn code<const N: usize>(&mut self, h: &Table<N>) -> Result<u32, Problem> {
        let e = h.quick[self.bits as usize & (N - 1)];
        let k = e & 15;
        if k == 0 {
            return self.long_code(h);
        }
        self.bits >>= k;
        self.n = self.n.wrapping_sub(k);
        Ok(e)
    }
    #[cold]
    #[inline(never)]
    fn long_code<const N: usize>(&mut self, h: &Table<N>) -> Result<u32, Problem> {
        let (mut code, mut first, mut at) = (0i32, 0i32, 0i32);
        for l in 1..16 {
            code |= self.get(1) as i32;
            let c = h.count[l] as i32;
            if code - c < first {
                return h.symbols.get((at + code - first) as usize).map(|&s| (h.meaning)(s as usize)).ok_or(BROKEN);
            }
            at += c;
            first = (first + c) << 1;
            code <<= 1;
        }
        Err(BROKEN)
    }
}

const BROKEN: Problem = Problem::Damaged("packed_data");

struct Table<const N: usize> {
    /// Code length in bits 0..4, extra bits in 4..8, kind in 8..10, value from bit 16 on. 0: a longer code.
    quick: Box<[u32; N]>,
    count: [u16; 16],
    symbols: Vec<u16>,
    meaning: fn(usize) -> u32,
}

const LENGTH: u32 = 1 << 8;
const END: u32 = 2 << 8;
const BAD: u32 = 3 << 8;
const KIND: u32 = 3 << 8;

const LEN_BASE: [u16; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
const LEN_MORE: [u8; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const DIST_BASE: [u16; 30] = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
const DIST_MORE: [u8; 30] = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];

fn letter(s: usize) -> u32 {
    match s {
        0..=255 => (s as u32) << 16,
        256 => END,
        257..=285 => (LEN_BASE[s - 257] as u32) << 16 | LENGTH | (LEN_MORE[s - 257] as u32) << 4,
        _ => BAD,
    }
}
fn distance(s: usize) -> u32 {
    if s < 30 {
        (DIST_BASE[s] as u32) << 16 | (DIST_MORE[s] as u32) << 4
    } else {
        BAD
    }
}
fn plain(s: usize) -> u32 {
    (s as u32) << 16
}

impl<const N: usize> Table<N> {
    fn new(lengths: &[u8], meaning: fn(usize) -> u32) -> Result<Self, Problem> {
        let mut count = [0u16; 16];
        for &l in lengths {
            count[(l & 15) as usize] += 1;
        }
        count[0] = 0;
        // More codes than the lengths allow: the table is broken.
        let mut free = 1i32;
        for &c in &count[1..] {
            free = (free << 1) - c as i32;
            if free < 0 {
                return Err(BROKEN);
            }
        }
        let (mut at, mut code) = ([0u16; 16], [0u32; 16]);
        for l in 1..16 {
            at[l] = at[l - 1] + count[l - 1];
            code[l] = (code[l - 1] + count[l - 1] as u32) << 1;
        }
        let used: usize = count.iter().map(|&c| c as usize).sum();
        let mut t = Table { quick: Box::new([0; N]), count, symbols: vec![0; used], meaning };
        for (s, &l) in lengths.iter().enumerate() {
            let l = (l & 15) as usize;
            if l == 0 {
                continue;
            }
            t.symbols[at[l] as usize] = s as u16;
            at[l] += 1;
            let c = code[l];
            code[l] += 1;
            if 1 << l <= N {
                let mut i = (c.reverse_bits() >> (32 - l)) as usize;
                let entry = meaning(s) | l as u32;
                while i < N {
                    t.quick[i] = entry;
                    i += 1 << l;
                }
            }
        }
        Ok(t)
    }
}

struct Out<'s> {
    buf: Vec<u8>,
    o: usize,
    /// First byte that the reader has not finished.
    start: usize,
    summed: usize,
    crc: u32,
    total: u64,
    place: Place,
    packed: u64,
    sink: &'s mut dyn Sink,
}

impl Out<'_> {
    /// Hands the new text to the reader and makes room. `true`: the reader wants no more.
    #[inline(never)]
    fn flush(&mut self, last: bool) -> Result<bool, Problem> {
        self.crc = crc32(self.crc, &self.buf[self.summed..self.o]);
        self.total += (self.o - self.summed) as u64;
        self.summed = self.o;
        if self.total > self.place.size {
            return Err(Problem::Damaged("size"));
        }
        if last && (self.total != self.place.size || self.crc != self.place.crc) {
            return Err(Problem::Damaged("checksum"));
        }
        self.sink.packed(if last { self.place.packed } else { self.packed });
        match self.sink.take(&self.buf[self.start..self.o], last)? {
            Flow::Enough => return Ok(true),
            Flow::Used(n) => self.start = (self.start + n).min(self.o),
        }
        if last {
            return Ok(false);
        }
        let keep = self.start.min(self.o.saturating_sub(HISTORY));
        self.buf.copy_within(keep..self.o, 0);
        self.o -= keep;
        self.start -= keep;
        self.summed = self.o;
        if self.o + WINDOW / 2 + SPARE > self.buf.len() {
            if self.buf.len() >= LONGEST {
                return Err(Problem::TooBig("element"));
            }
            let n = self.buf.len() * 2;
            self.buf.resize(n, 0);
        }
        Ok(false)
    }
}

fn inflate(i: &mut In, out: &mut Out) -> Result<bool, Problem> {
    loop {
        i.fill()?;
        let last = i.get(1) == 1;
        match i.get(2) {
            0 => {
                let odd = i.n % 8;
                i.get(odd);
                let (n, not) = (i.get(16), i.get(16));
                if n != !not & 0xFFFF {
                    return Err(BROKEN);
                }
                let mut n = n as usize;
                while n > 0 {
                    out.packed = i.used(out.place.packed);
                    if out.o + SPARE > out.buf.len() && out.flush(false)? {
                        return Ok(true);
                    }
                    if i.n < 8 {
                        i.fill()?;
                    }
                    out.buf[out.o] = i.get(8) as u8;
                    out.o += 1;
                    n -= 1;
                }
                if i.pad > i.n {
                    return Err(Problem::CutOff);
                }
            }
            1 => {
                let mut l = [8u8; 288];
                l[144..256].fill(9);
                l[256..280].fill(7);
                if block(i, out, &Table::new(&l, letter)?, &Table::new(&[5u8; 30], distance)?)? {
                    return Ok(true);
                }
            }
            2 => {
                let nl = i.get(5) as usize + 257;
                let nd = i.get(5) as usize + 1;
                let nc = i.get(4) as usize + 4;
                if nl > 286 || nd > 30 {
                    return Err(BROKEN);
                }
                let mut c = [0u8; 19];
                for k in 0..nc {
                    i.fill()?;
                    c[[16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15][k]] = i.get(3) as u8;
                }
                let h: Table<128> = Table::new(&c, plain)?;
                let mut l = [0u8; 320];
                let mut k = 0;
                while k < nl + nd {
                    i.fill()?;
                    let s = i.code(&h)? >> 16;
                    let (v, r) = match s {
                        0..=15 => (s as u8, 1),
                        16 if k > 0 => (l[k - 1], 3 + i.get(2)),
                        17 => (0, 3 + i.get(3)),
                        18 => (0, 11 + i.get(7)),
                        _ => return Err(BROKEN),
                    };
                    let to = k + r as usize;
                    if to > nl + nd {
                        return Err(BROKEN);
                    }
                    l[k..to].fill(v);
                    k = to;
                }
                if l[256] == 0 {
                    return Err(BROKEN);
                }
                if block(i, out, &Table::new(&l[..nl], letter)?, &Table::new(&l[nl..nl + nd], distance)?)? {
                    return Ok(true);
                }
            }
            _ => return Err(BROKEN),
        }
        if last {
            return if i.pad > i.n { Err(Problem::CutOff) } else { Ok(false) };
        }
    }
}

fn block(i: &mut In, out: &mut Out, letters: &Table<2048>, distances: &Table<512>) -> Result<bool, Problem> {
    loop {
        if out.o + SPARE > out.buf.len() {
            out.packed = i.used(out.place.packed);
            if out.flush(false)? {
                return Ok(true);
            }
        }
        i.fill()?;
        let buf = &mut out.buf[..];
        let mut o = out.o;
        let mut e = i.code(letters)?;
        if e & KIND == 0 {
            buf[o] = (e >> 16) as u8;
            o += 1;
            e = i.code(letters)?;
            if e & KIND == 0 {
                buf[o] = (e >> 16) as u8;
                o += 1;
                e = i.code(letters)?;
                if e & KIND == 0 {
                    buf[o] = (e >> 16) as u8;
                    out.o = o + 1;
                    continue;
                }
            }
        }
        if e & KIND != LENGTH {
            out.o = o;
            return if e & KIND == END { Ok(false) } else { Err(BROKEN) };
        }
        let n = (e >> 16) as usize + i.get(e >> 4 & 15) as usize;
        i.fill()?;
        let d = i.code(distances)?;
        if d & KIND == BAD {
            return Err(BROKEN);
        }
        let back = (d >> 16) as usize + i.get(d >> 4 & 15) as usize;
        if back > o {
            return Err(BROKEN);
        }
        let from = o - back;
        if back >= 16 {
            let mut k = 0;
            while k < n {
                let w: [u8; 16] = buf[from + k..from + k + 16].try_into().unwrap_or([0; 16]);
                buf[o + k..o + k + 16].copy_from_slice(&w);
                k += 16;
            }
        } else if back == 1 {
            let x = buf[from];
            buf[o..o + n].fill(x);
        } else {
            for k in 0..n {
                buf[o + k] = buf[from + k];
            }
        }
        out.o = o + n;
    }
}
