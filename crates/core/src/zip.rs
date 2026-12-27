//! The list of parts in the container. Only the list is read here; every part is unpacked later, piece by piece.

use crate::inflate::Place;
use crate::source::{Problem, Source};
use alloc::{string::String, vec, vec::Vec};

/// Limits against files that are made to break a reader.
const MOST_PARTS: u64 = 100_000;
const LONGEST_LIST: u64 = 1 << 26;
const MOST_TEXT: u64 = 1 << 35; // 32 GB in all; the text is never kept, so this limits time, not memory

pub struct Part {
    /// With forward slashes and without a slash at the start.
    pub name: String,
    /// The same in small letters: names of parts do not depend on the case.
    pub key: String,
    pub packed: u64,
    pub size: u64,
    pub crc: u32,
    method: u16,
    locked: bool,
    header: u64,
}

pub struct Zip {
    pub parts: Vec<Part>,
    order: Vec<u32>,
    size: u64,
}

fn n16(b: &[u8], at: usize) -> u64 {
    b.get(at..at + 2).map_or(0, |x| u16::from_le_bytes([x[0], x[1]]) as u64)
}
fn n32(b: &[u8], at: usize) -> u64 {
    b.get(at..at + 4).map_or(0, |x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as u64)
}
fn n64(b: &[u8], at: usize) -> u64 {
    n32(b, at) | n32(b, at + 4) << 32
}

impl Zip {
    pub fn open(src: &mut dyn Source) -> Result<Zip, Problem> {
        let size = src.size();
        let mut head = [0u8; 8];
        if size < 22 {
            return Err(if size == 0 { Problem::CutOff } else { Problem::NotAWorkbook });
        }
        src.read_at(0, &mut head)?;
        if head == [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1] {
            return Err(old_container(src).unwrap_or(Problem::Damaged("container")));
        }
        if &head[..2] != b"PK" {
            return Err(Problem::NotAWorkbook);
        }
        // The end record stands in the last 22 bytes, or earlier when a comment follows.
        let n = size.min(65_557) as usize;
        let mut tail = vec![0u8; n];
        src.read_at(size - n as u64, &mut tail)?;
        let end = (0..=n - 22).rev().find(|&i| &tail[i..i + 4] == b"PK\x05\x06" && i + 22 + n16(&tail, i + 20) as usize <= n).ok_or(Problem::CutOff)?;
        let end_at = size - n as u64 + end as u64;
        let (mut count, mut long, mut from) = (n16(&tail, end + 10), n32(&tail, end + 12), n32(&tail, end + 16));
        // Large containers, and some writers always, keep the real numbers in a second end record.
        if (count == 0xFFFF || long == 0xFFFF_FFFF || from == 0xFFFF_FFFF) && end_at >= 20 {
            let mut l = [0u8; 20];
            src.read_at(end_at - 20, &mut l)?;
            if &l[..4] == b"PK\x06\x07" {
                let mut e = [0u8; 56];
                let at = n64(&l, 8);
                if at.checked_add(56).is_none_or(|x| x > end_at) {
                    return Err(Problem::Damaged("list"));
                }
                src.read_at(at, &mut e)?;
                if &e[..4] != b"PK\x06\x06" {
                    return Err(Problem::Damaged("list"));
                }
                (count, long, from) = (n64(&e, 32), n64(&e, 40), n64(&e, 48));
            }
        }
        if count > MOST_PARTS || long > LONGEST_LIST {
            return Err(Problem::TooBig("parts"));
        }
        if from.checked_add(long).is_none_or(|x| x > end_at) {
            return Err(Problem::CutOff);
        }
        let mut list = vec![0u8; long as usize];
        src.read_at(from, &mut list)?;
        let (mut parts, mut at, mut text) = (Vec::with_capacity(count as usize), 0usize, 0u64);
        for _ in 0..count {
            let r = list.get(at..).filter(|r| r.len() >= 46 && &r[..4] == b"PK\x01\x02").ok_or(Problem::Damaged("list"))?;
            let (nl, xl, cl) = (n16(r, 28) as usize, n16(r, 30) as usize, n16(r, 32) as usize);
            let raw = r.get(46..46 + nl).ok_or(Problem::Damaged("list"))?;
            let extra = r.get(46 + nl..46 + nl + xl).ok_or(Problem::Damaged("list"))?;
            let (mut packed, mut size, mut header) = (n32(r, 20), n32(r, 24), n32(r, 42));
            let mut x = 0;
            while x + 4 <= extra.len() {
                let len = n16(extra, x + 2) as usize;
                if n16(extra, x) == 1 {
                    let mut p = x + 4;
                    for v in [&mut size, &mut packed, &mut header] {
                        if *v == 0xFFFF_FFFF && p + 8 <= (x + 4 + len).min(extra.len()) {
                            *v = n64(extra, p);
                            p += 8;
                        }
                    }
                }
                x += 4 + len;
            }
            let name: String = String::from_utf8_lossy(raw).trim_start_matches(['/', '\\']).replace('\\', "/");
            // Deflate cannot make anything more than 1,032 times smaller.
            if size > packed.saturating_mul(1032).saturating_add(1024) {
                return Err(Problem::Damaged("size"));
            }
            text = text.saturating_add(size);
            if text > MOST_TEXT {
                return Err(Problem::TooBig("text"));
            }
            parts.push(Part { key: name.to_lowercase(), name, packed, size, crc: n32(r, 16) as u32, method: n16(r, 10) as u16, locked: n16(r, 8) & 1 == 1, header });
            at += 46 + nl + xl + cl;
        }
        let mut order: Vec<u32> = (0..parts.len() as u32).collect();
        order.sort_by(|&a, &b| parts[a as usize].key.cmp(&parts[b as usize].key));
        if order.windows(2).any(|w| parts[w[0] as usize].key == parts[w[1] as usize].key && !parts[w[0] as usize].key.ends_with('/')) {
            // Programs disagree about which of the two counts, so any answer could be about the wrong one.
            return Err(Problem::Damaged("two_parts_with_one_name"));
        }
        Ok(Zip { parts, order, size })
    }

    pub fn find(&self, name: &str) -> Option<usize> {
        let key = name.trim_start_matches('/').to_lowercase();
        let i = self.order.binary_search_by(|&i| self.parts[i as usize].key.as_str().cmp(&key)).ok()?;
        Some(self.order[i] as usize)
    }

    /// Where the packed bytes of a part begin. Compares the small header in front of the part with the list.
    pub fn place(&self, src: &mut dyn Source, part: usize) -> Result<Place, Problem> {
        let p = &self.parts[part];
        if p.locked {
            return Err(Problem::Password);
        }
        if p.method != 0 && p.method != 8 {
            return Err(Problem::Damaged("packing"));
        }
        let mut h = [0u8; 30];
        if p.header.checked_add(30).is_none_or(|x| x > self.size) {
            return Err(Problem::CutOff);
        }
        src.read_at(p.header, &mut h)?;
        if &h[..4] != b"PK\x03\x04" || n16(&h, 8) as u16 != p.method {
            return Err(Problem::Damaged("header"));
        }
        let at = p.header + 30 + n16(&h, 26) + n16(&h, 28);
        if at.checked_add(p.packed).is_none_or(|x| x > self.size) {
            return Err(Problem::CutOff);
        }
        if p.method == 0 && p.packed != p.size {
            return Err(Problem::Damaged("size"));
        }
        Ok(Place { at, packed: p.packed, size: p.size, crc: p.crc, stored: p.method == 0 })
    }
}

/// The container that Office used before 2007, and still uses around a file with a password. Its list of streams says which one it is.
fn old_container(src: &mut dyn Source) -> Result<Problem, Problem> {
    let size = src.size();
    if size < 512 {
        return Err(Problem::Damaged("container"));
    }
    let mut h = vec![0u8; 512];
    src.read_at(0, &mut h)?;
    let shift = n16(&h, 30);
    if shift != 9 && shift != 12 {
        return Err(Problem::Damaged("container"));
    }
    let sector = 1u64 << shift;
    let mut at = n32(&h, 48);
    let mut buf = vec![0u8; sector as usize];
    let mut found = Problem::Damaged("container");
    for _ in 0..64 {
        let from = (at + 1) * sector;
        if at >= 0xFFFF_FFFA || from >= size {
            break;
        }
        // Some writers leave the last sector shorter.
        buf.fill(0);
        src.read_at(from, &mut buf[..sector.min(size - from) as usize])?;
        for e in buf.as_chunks::<128>().0 {
            let n = (n16(e, 64) as usize).min(64);
            let name: Vec<u8> = e[..n].as_chunks::<2>().0.iter().map(|c| if c[1] == 0 { c[0] } else { b'?' }).take_while(|&c| c != 0).collect();
            match name.as_slice() {
                b"EncryptedPackage" | b"EncryptionInfo" | b"\x06DataSpaces" => return Ok(Problem::Password),
                b"Workbook" | b"Book" => found = Problem::OldXls,
                b"WordDocument" | b"PowerPoint Document" => found = Problem::OtherDocument,
                _ => {}
            }
        }
        // The next sector of the list stands in the table of sectors. The header says where the first 109 pieces of that table lie.
        // In a file of more than 7 MB the places of the other pieces stand in a chain of sectors of their own.
        let each = sector / 4;
        let mut one = |s: u64, i: u64| -> Result<u64, Problem> {
            let at = (s + 1) * sector + 4 * i;
            let mut t = [0u8; 4];
            if s >= 0xFFFF_FFFA || at + 4 > size {
                return Ok(0xFFFF_FFFE);
            }
            src.read_at(at, &mut t)?;
            Ok(n32(&t, 0))
        };
        let piece = at / each;
        let table = if piece < 109 {
            n32(&h, 76 + 4 * piece as usize)
        } else {
            let (mut s, mut k) = (n32(&h, 68), piece - 109);
            while k >= each - 1 && s < 0xFFFF_FFFA {
                s = one(s, each - 1)?;
                k -= each - 1;
            }
            one(s, k)?
        };
        at = one(table, at % each)?;
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crc::crc32;
    use crate::inflate::{unpack, Flow, Meter, Sink};
    use crate::source::Bytes;

    /// One part `A/b.XML` with 48 letters, packed by another program.
    const FILE: &[u8] = b"PK\x03\x04\x14\x00\x00\x00\x08\x00\x00\x00\x21\x5c\x30\x6c\x6a\xfb\x12\x00\x00\x00\x30\x00\x00\x00\x07\x00\x00\x00A/b.XML\x4b\x4c\x84\x81\x24\x38\x80\x0b\x25\x2a\x64\xa4\xe6\xe4\xe4\x23\x93\x00PK\x01\x02\x14\x03\x14\x00\x00\x00\x08\x00\x00\x00\x21\x5c\x30\x6c\x6a\xfb\x12\x00\x00\x00\x30\x00\x00\x00\x07\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x80\x01\x00\x00\x00\x00A/b.XMLPK\x05\x06\x00\x00\x00\x00\x01\x00\x01\x00\x35\x00\x00\x00\x37\x00\x00\x00\x00\x00";
    const TEXT: &[u8] = b"aaaaaaaaaabbbbbbbbbbaaaaaaaaaa hello hello hello";

    struct All(Vec<u8>);
    impl Sink for All {
        fn take(&mut self, text: &[u8], _last: bool) -> Result<Flow, Problem> {
            self.0.extend_from_slice(text);
            Ok(Flow::Used(text.len()))
        }
    }
    fn text_of(file: &[u8]) -> Result<Vec<u8>, Problem> {
        let mut src = Bytes(file);
        let z = Zip::open(&mut src)?;
        let p = z.find("a/B.xml").ok_or(Problem::Damaged("test"))?;
        let place = z.place(&mut src, p)?;
        let mut all = All(Vec::new());
        unpack(&mut src, place, &mut all, &mut Meter::stage(0.0, 1.0, 1))?;
        Ok(all.0)
    }
    #[test]
    fn one_part() {
        assert_eq!(text_of(FILE).unwrap(), TEXT);
        assert_eq!(crc32(0, TEXT), 0xFB6A_6C30);
    }
    #[test]
    fn no_byte_can_change_the_text_unseen() {
        // The names, the packed bytes, the two sums and the sizes: whatever changes, the text is the same or there is a clear reason.
        for i in 0..FILE.len() {
            for flip in [1u8, 0x80, 0xFF] {
                let mut f = FILE.to_vec();
                f[i] ^= flip;
                if let Ok(t) = text_of(&f) {
                    assert_eq!(t, TEXT, "byte {i}");
                }
            }
        }
    }
    #[test]
    fn cut_anywhere() {
        for n in 0..FILE.len() {
            assert!(text_of(&FILE[..n]).is_err(), "{n} bytes");
        }
    }
    #[test]
    fn stored() {
        let mut f = Vec::new();
        let head = |f: &mut Vec<u8>, sign: &[u8], more: &[u8]| {
            f.extend_from_slice(sign);
            f.extend_from_slice(more);
            f.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
        };
        head(&mut f, b"PK\x03\x04\x0a\x00\x00\x00", &[]);
        f.extend_from_slice(&0xFB6A_6C30u32.to_le_bytes());
        for n in [48u32, 48] {
            f.extend_from_slice(&n.to_le_bytes());
        }
        f.extend_from_slice(b"\x07\x00\x00\x00A/b.XML");
        f.extend_from_slice(TEXT);
        let at = f.len() as u32;
        head(&mut f, b"PK\x01\x02\x0a\x00\x0a\x00\x00\x00", &[]);
        f.extend_from_slice(&0xFB6A_6C30u32.to_le_bytes());
        for n in [48u32, 48] {
            f.extend_from_slice(&n.to_le_bytes());
        }
        f.extend_from_slice(b"\x07\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00A/b.XML");
        let long = f.len() as u32 - at;
        f.extend_from_slice(b"PK\x05\x06\x00\x00\x00\x00\x01\x00\x01\x00");
        f.extend_from_slice(&long.to_le_bytes());
        f.extend_from_slice(&at.to_le_bytes());
        f.extend_from_slice(&[0, 0]);
        assert_eq!(text_of(&f).unwrap(), TEXT);
    }
}
