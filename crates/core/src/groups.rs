//! Every different formula is kept once. "Different" means: not a copy that was filled down or across.

use crate::formula::key;
use crate::source::Problem;
use alloc::{vec, vec::Vec};

/// In which way the program treats a formula.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum How {
    Plain,
    /// An array formula of the old kind, typed with Ctrl+Shift+Enter.
    Array,
    /// A formula whose result may spill into the cells next to it.
    Dynamic,
    /// The condition of a conditional format.
    Rule,
}

pub struct Group {
    pub sheet: u16,
    pub how: How,
    /// Where it stands for the first time.
    pub col: u16,
    pub row: u32,
    text: (u32, u32),
    key: (u32, u32),
    hash: u64,
    /// The file itself says "calculate this again every time".
    pub marked: bool,
}

/// Room for the texts of all different formulas together.
const MOST_TEXT: usize = 1 << 29;
/// The program allows 8,192 signs; in the file `&` and quotes take more.
const LONGEST: usize = 65_536;

pub struct Groups {
    pub all: Vec<Group>,
    texts: Vec<u8>,
    keys: Vec<u8>,
    table: Vec<u32>,
    scratch: Vec<u8>,
}

fn hash(d: &[u8], mut h: u64) -> u64 {
    const K: u64 = 0x9E37_79B9_7F4A_7C15;
    let (words, rest) = d.as_chunks::<8>();
    for w in words {
        h = (h.rotate_left(5) ^ u64::from_le_bytes(*w)).wrapping_mul(K);
        h ^= h >> 32;
    }
    let mut last = [0u8; 8];
    last[..rest.len()].copy_from_slice(rest);
    h = (h.rotate_left(5) ^ u64::from_le_bytes(last) ^ (d.len() as u64) << 56).wrapping_mul(K);
    h ^ h >> 29
}

impl Default for Groups {
    fn default() -> Self {
        Groups { all: Vec::new(), texts: Vec::new(), keys: Vec::new(), table: vec![0; 1024], scratch: Vec::new() }
    }
}

impl Group {
    /// The same formula, seen from another column.
    pub fn clone_at(&self, col: u32) -> Group {
        Group { sheet: self.sheet, how: self.how, col: col as u16, row: self.row, text: self.text, key: self.key, hash: self.hash, marked: self.marked }
    }
}

impl Groups {
    pub fn text(&self, g: u32) -> &[u8] {
        let t = self.all[g as usize].text;
        &self.texts[t.0 as usize..(t.0 + t.1) as usize]
    }
    /// A number that is the same for every copy of a formula, on every sheet and in every file. Another number means another formula, so two versions of a
    /// workbook can be compared.
    pub fn fingerprint(&self, g: u32) -> u64 {
        let x = &self.all[g as usize];
        let mut k = Vec::new();
        key(self.text(g), x.col as i32, x.row as i32, &mut k);
        hash(&k, x.how as u64)
    }
    /// The number of this formula. `near` is a guess, for example the formula in the row above: nearly always right, and then nothing has to be searched.
    pub fn number(&mut self, text: &[u8], sheet: u16, col: u32, row: u32, how: How, near: Option<u32>) -> Result<u32, Problem> {
        if text.len() > LONGEST {
            return Err(Problem::TooBig("formula"));
        }
        let mut k = core::mem::take(&mut self.scratch);
        k.clear();
        key(text, col as i32, row as i32, &mut k);
        let r = self.search(&k, text, sheet, col, row, how, near);
        self.scratch = k;
        r
    }
    #[allow(clippy::too_many_arguments)]
    fn search(&mut self, k: &[u8], text: &[u8], sheet: u16, col: u32, row: u32, how: How, near: Option<u32>) -> Result<u32, Problem> {
        let same = |g: &Group, keys: &[u8]| g.sheet == sheet && g.how == how && &keys[g.key.0 as usize..(g.key.0 + g.key.1) as usize] == k;
        if let Some(n) = near {
            if same(&self.all[n as usize], &self.keys) {
                return Ok(n);
            }
        }
        let h = hash(k, (sheet as u64) << 8 | how as u64);
        let mask = self.table.len() - 1;
        let mut i = h as usize & mask;
        while self.table[i] != 0 {
            let g = &self.all[self.table[i] as usize - 1];
            if g.hash == h && same(g, &self.keys) {
                return Ok(self.table[i] - 1);
            }
            i = (i + 1) & mask;
        }
        if self.texts.len() + self.keys.len() + text.len() + k.len() > MOST_TEXT {
            return Err(Problem::TooBig("different_formulas"));
        }
        let n = self.all.len() as u32;
        self.table[i] = n + 1;
        self.all.push(Group { sheet, how, col: col as u16, row, text: (self.texts.len() as u32, text.len() as u32), key: (self.keys.len() as u32, k.len() as u32), hash: h, marked: false });
        self.texts.extend_from_slice(text);
        self.keys.extend_from_slice(k);
        if self.all.len() * 2 > self.table.len() {
            let n = self.table.len() * 2;
            self.table.clear();
            self.table.resize(n, 0);
            for (g, x) in self.all.iter().enumerate() {
                let mut i = x.hash as usize & (n - 1);
                while self.table[i] != 0 {
                    i = (i + 1) & (n - 1);
                }
                self.table[i] = g as u32 + 1;
            }
        }
        Ok(n)
    }
    /// The keys are only needed while the sheets are read.
    pub fn close(&mut self) {
        self.keys = Vec::new();
        self.table = vec![0; 1024];
    }
}
