//! How many cells an area has: at one row, or for all formulas of a stretch together, without going through them.

use crate::formula::{Area, Where, LAST_COL, LAST_ROW};
use crate::rows::Rows;
use crate::sheet::Cells;
use alloc::{collections::BTreeMap, vec::Vec};
use core::cell::RefCell;

/// Which cells of an area count.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What {
    /// Cells that hold something.
    Filled,
    /// All cells up to the last row and column that the sheet uses.
    Used,
    /// All cells, also those far below the last used one.
    All,
    /// Used without Filled.
    UsedBlank,
    /// All without Used: empty cells behind the end of the used range.
    Beyond,
    /// All without Filled.
    AllBlank,
    /// Just one, whatever the area is.
    One,
    /// One if the area holds something, else nothing: a search reads at least one cell, but not in an empty list.
    Any,
}

/// Sheet and the four borders of an area, and how many cells it holds.
type Counted = BTreeMap<(u16, u32, u32, u32, u32), u64>;

pub struct Grid<'a> {
    pub cells: &'a [Cells],
    pub used: Vec<(u32, u32)>,
    memo: RefCell<Counted>,
}

/// The rows and columns of an area as numbers, seen from a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Block {
    pub c0: u32,
    pub r0: u32,
    pub c1: u32,
    pub r1: u32,
}

fn seen(v: i32, fixed: bool, from: u32, last: i32) -> u32 {
    if fixed {
        return v as u32;
    }
    // Names can point "one row up" from row 1; that is the last row of the sheet.
    (from as i32 + v - 1).rem_euclid(last) as u32 + 1
}

pub fn block(a: &Area, c: u32, r: u32) -> Block {
    let (c0, c1) = (seen(a.a.c, a.a.c_fix, c, LAST_COL), seen(a.b.c, a.b.c_fix, c, LAST_COL));
    let (r0, r1) = (seen(a.a.r, a.a.r_fix, r, LAST_ROW), seen(a.b.r, a.b.r_fix, r, LAST_ROW));
    Block { c0: c0.min(c1), r0: r0.min(r1), c1: c0.max(c1), r1: r0.max(r1) }
}

/// Is the area the same for every row of a column?
pub fn still(a: &Area) -> bool {
    a.a.r_fix && a.b.r_fix
}
/// One end stands still, the other moves with the row.
pub fn grows(a: &Area) -> bool {
    a.a.r_fix != a.b.r_fix
}

/// One end stands still, the other moves with the column: a running total from left to right.
pub fn grows_across(a: &Area) -> bool {
    a.a.c_fix != a.b.c_fix
}

impl<'a> Grid<'a> {
    pub fn new(cells: &'a [Cells]) -> Self {
        Grid { cells, used: cells.iter().map(|c| c.used()).collect(), memo: RefCell::new(BTreeMap::new()) }
    }
    /// Cells of an area that lie inside the used part of sheet `i`.
    pub fn used_part(&self, i: usize, a: &crate::sheet::Rect) -> f64 {
        let (uc, ur) = self.used[i];
        let (c1, r1) = (a.c1.min(uc), a.r1.min(ur));
        if c1 < a.c0 || r1 < a.r0 {
            0.0
        } else {
            (c1 - a.c0 + 1) as f64 * (r1 - a.r0 + 1) as f64
        }
    }
    fn sheets(&self, on: Where, here: u16) -> core::ops::Range<usize> {
        match on {
            Where::Here => here as usize..here as usize + 1,
            Where::Sheet(s) => s as usize..s as usize + 1,
            Where::Sheets(a, b) => a as usize..b as usize + 1,
            Where::Outside(_) | Where::Lost => 0..0,
        }
    }
    /// The number of cells for the formula in column `c`, row `r` of sheet `s`.
    pub fn at(&self, a: &Area, what: What, s: u16, c: u32, r: u32) -> f64 {
        if what == What::One {
            return 1.0;
        }
        if what == What::Any {
            return self.at(a, What::Filled, s, c, r).min(1.0);
        }
        let b = block(a, c, r);
        let all = (b.c1 - b.c0 + 1) as f64 * (b.r1 - b.r0 + 1) as f64;
        if let Where::Outside(_) = a.on {
            return if matches!(what, What::All | What::Beyond | What::AllBlank) { all } else { 0.0 };
        }
        let mut n = 0.0;
        for i in self.sheets(a.on, s) {
            let Some(&(uc, ur)) = self.used.get(i) else { continue };
            let used = || {
                let (c1, r1) = (b.c1.min(uc), b.r1.min(ur));
                if c1 < b.c0 || r1 < b.r0 {
                    0.0
                } else {
                    (c1 - b.c0 + 1) as f64 * (r1 - b.r0 + 1) as f64
                }
            };
            n += match what {
                What::Filled => self.filled(i as u16, b),
                What::Used => used(),
                What::All => all,
                What::UsedBlank => used() - self.filled(i as u16, b),
                What::Beyond => all - used(),
                What::AllBlank => all - self.filled(i as u16, b),
                What::One | What::Any => 1.0,
            };
        }
        n
    }
    fn filled(&self, i: u16, b: Block) -> f64 {
        let columns = &self.cells[i as usize].columns;
        let last = (b.c1 as usize).min(columns.len());
        if b.c0 as usize > last {
            return 0.0;
        }
        let wide = last - b.c0 as usize >= 8;
        let key = (i, b.c0, b.r0, b.c1, b.r1);
        if wide {
            if let Some(n) = self.memo.borrow().get(&key) {
                return *n as f64;
            }
        }
        let n: u64 = columns[b.c0 as usize - 1..last].iter().map(|c| c.filled.between(b.r0 as i64, b.r1 as i64)).sum();
        if wide {
            let mut m = self.memo.borrow_mut();
            if m.len() > 100_000 {
                m.clear();
            }
            m.insert(key, n);
        }
        n as f64
    }
    /// The same for all formulas in the rows `r0` to `r1` of the column together. Exact, and independent of the number of rows.
    pub fn run(&self, a: &Area, what: What, s: u16, c: u32, r0: u32, r1: u32) -> f64 {
        let n = (r1 - r0 + 1) as f64;
        if still(a) || r0 == r1 || what == What::One {
            return n * self.at(a, what, s, c, r0);
        }
        if what == What::Any {
            return (r0..=r1).map(|r| self.at(a, what, s, c, r)).sum();
        }
        // Over the edge of the sheet only names can go. Then row by row: correct, and rare enough.
        let over = |e: crate::formula::End| !e.r_fix && (r0 as i32 + e.r < 1 || r1 as i32 + e.r > LAST_ROW);
        if over(a.a) || over(a.b) {
            return (r0..=r1).map(|r| self.at(a, what, s, c, r)).sum();
        }
        let b = block(a, c, r0);
        let (top, bottom) = ((a.a.r as i64, a.a.r_fix), (a.b.r as i64, a.b.r_fix));
        let wide = |c1: u32| (c1.max(b.c0 - 1) - (b.c0 - 1)) as f64;
        let plain = |last: u32| {
            let mut v = Rows::default();
            if last > 0 {
                v = Rows::block(last);
            }
            v.read_by(r0 as i64, r1 as i64, top, bottom) as f64
        };
        let all = || plain(LAST_ROW as u32) * wide(b.c1);
        if let Where::Outside(_) = a.on {
            return if matches!(what, What::All | What::Beyond | What::AllBlank) { all() } else { 0.0 };
        }
        let mut sum = 0.0;
        for i in self.sheets(a.on, s) {
            let Some(&(uc, ur)) = self.used.get(i) else { continue };
            let used = || plain(ur) * wide(b.c1.min(uc));
            let filled = || {
                let columns = &self.cells[i].columns;
                let last = (b.c1 as usize).min(columns.len());
                let first = (b.c0 as usize - 1).min(last);
                columns[first..last].iter().map(|c| c.filled.read_by(r0 as i64, r1 as i64, top, bottom)).sum::<u64>() as f64
            };
            sum += match what {
                What::Filled => filled(),
                What::Used => used(),
                What::All => all(),
                What::UsedBlank => used() - filled(),
                What::Beyond => all() - used(),
                What::AllBlank => all() - filled(),
                What::One | What::Any => n,
            };
        }
        sum
    }
}
