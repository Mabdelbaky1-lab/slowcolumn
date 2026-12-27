//! Which rows of a column are filled, kept as stretches: 60,000 filled rows under each other are one stretch.
//! From them come exact sums over whole columns of formulas without going through the rows.

use alloc::vec::Vec;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub a: u32,
    pub b: u32,
    /// Filled rows in all stretches before this one.
    before: u32,
    /// Sum of `upto(y)` for all rows y before `a`.
    area: u64,
}

#[derive(Default, Clone, Debug)]
pub struct Rows {
    pub spans: Vec<Span>,
    messy: bool,
}

impl Rows {
    /// The rows 1 to `last`, all filled.
    pub fn block(last: u32) -> Rows {
        let mut r = Rows { spans: alloc::vec![Span { a: 1, b: last, before: 0, area: 0 }], messy: false };
        r.finish();
        r
    }
    #[inline(always)]
    pub fn push(&mut self, row: u32) {
        if let Some(s) = self.spans.last_mut() {
            if s.b + 1 == row {
                s.b = row;
                return;
            }
            self.messy |= row <= s.b;
        }
        self.spans.push(Span { a: row, b: row, before: 0, area: 0 });
    }
    /// Brings the stretches in order and prepares the sums. Has to be called once after the last `push`.
    pub fn finish(&mut self) {
        if self.messy {
            self.spans.sort_by_key(|s| s.a);
            let mut o: Vec<Span> = Vec::new();
            for s in &self.spans {
                match o.last_mut() {
                    Some(l) if s.a <= l.b + 1 => l.b = l.b.max(s.b),
                    _ => o.push(*s),
                }
            }
            self.spans = o;
            self.messy = false;
        }
        self.spans.shrink_to_fit();
        let (mut before, mut area, mut at) = (0u32, 0u64, 0u32);
        for s in &mut self.spans {
            // rows at..a-1 see `before` filled rows each
            area += (s.a - at) as u64 * before as u64;
            s.before = before;
            s.area = area;
            let n = (s.b - s.a + 1) as u64;
            area += n * before as u64 + n * (n + 1) / 2;
            before += n as u32;
            at = s.b + 1;
        }
    }
    pub fn count(&self) -> u64 {
        self.spans.last().map_or(0, |s| s.before as u64 + (s.b - s.a + 1) as u64)
    }
    pub fn first(&self) -> u32 {
        self.spans.first().map_or(0, |s| s.a)
    }
    pub fn last(&self) -> u32 {
        self.spans.last().map_or(0, |s| s.b)
    }
    fn at(&self, y: i64) -> Option<&Span> {
        let i = self.spans.partition_point(|s| s.a as i64 <= y);
        i.checked_sub(1).map(|i| &self.spans[i])
    }
    /// How many rows from 1 to `y` are filled.
    #[inline]
    pub fn upto(&self, y: i64) -> u64 {
        self.at(y).map_or(0, |s| s.before as u64 + (y.min(s.b as i64) - s.a as i64 + 1) as u64)
    }
    /// The sum of `upto` over all rows from 1 to `y`.
    fn area(&self, y: i64) -> u64 {
        let Some(s) = self.at(y) else { return 0 };
        let n = (y.min(s.b as i64) - s.a as i64 + 1) as u64;
        let more = (y - s.b as i64).max(0) as u64;
        s.area + n * s.before as u64 + n * (n + 1) / 2 + more * (s.before as u64 + (s.b - s.a + 1) as u64)
    }
    /// Filled rows between two rows, both included.
    #[inline]
    pub fn between(&self, a: i64, b: i64) -> u64 {
        if b < a {
            0
        } else {
            self.upto(b) - self.upto(a - 1)
        }
    }
    /// The sum of `upto(r + d)` for r from `r0` to `r1`.
    fn sweep(&self, r0: i64, r1: i64, d: i64) -> u64 {
        self.area(r1 + d) - self.area(r0 + d - 1)
    }
    /// The filled rows that all formulas of a stretch read together. The formulas stand in the rows `r0` to `r1`;
    /// each reads from `top` to `bottom`, and a corner is either a fixed row or a distance from the row of the formula.
    pub fn read_by(&self, r0: i64, r1: i64, top: (i64, bool), bottom: (i64, bool)) -> u64 {
        if self.spans.is_empty() || r1 < r0 {
            return 0;
        }
        let n = (r1 - r0 + 1) as u64;
        match (top, bottom) {
            ((a, true), (b, true)) => n * self.between(a.min(b), a.max(b)),
            ((a, false), (b, false)) => self.sweep(r0, r1, a.max(b)) - self.sweep(r0, r1, a.min(b) - 1),
            ((fixed, true), (d, false)) | ((d, false), (fixed, true)) => {
                // The moving corner passes the fixed one at row fixed - d: before that the area hangs upwards, after it downwards.
                let turn = (fixed - d).clamp(r0 - 1, r1);
                let mut sum = 0;
                if turn >= r0 {
                    sum += (turn - r0 + 1) as u64 * self.upto(fixed) - self.sweep(r0, turn, d - 1);
                }
                if turn < r1 {
                    sum += self.sweep(turn + 1, r1, d) - (r1 - turn) as u64 * self.upto(fixed - 1);
                }
                sum
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The same question answered cell by cell.
    #[test]
    fn sums_agree_with_counting() {
        let mut seed = 7u64;
        let mut dice = |n: u64| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) % n
        };
        for round in 0..400 {
            let mut rows = Rows::default();
            let mut set = [false; 80];
            let messy = round % 5 == 0;
            let mut order: Vec<u32> = (1..60).filter(|_| dice(3) > 0).collect();
            if messy {
                order.reverse();
                order.extend([5, 6, 7]);
            }
            for r in order {
                rows.push(r);
                set[r as usize] = true;
            }
            rows.finish();
            assert_eq!(rows.count(), set.iter().filter(|x| **x).count() as u64);
            for _ in 0..50 {
                let (r0, len) = (1 + dice(40) as i64, dice(30) as i64);
                let corner = |fix: bool, v: i64| if fix { (1 + v % 70, true) } else { (v % 41 - 20, false) };
                let top = corner(dice(2) == 0, dice(1000) as i64);
                let bottom = corner(dice(2) == 0, dice(1000) as i64);
                let mut slow = 0;
                for r in r0..=r0 + len {
                    let y = |c: (i64, bool)| if c.1 { c.0 } else { c.0 + r };
                    let (a, b) = (y(top).min(y(bottom)), y(top).max(y(bottom)));
                    slow += (a.max(1)..=b.min(79)).filter(|&y| set[y as usize]).count() as u64;
                }
                assert_eq!(rows.read_by(r0, r0 + len, top, bottom), slow, "{top:?} {bottom:?} {r0}+{len} {:?}", rows.spans);
            }
        }
    }
}
