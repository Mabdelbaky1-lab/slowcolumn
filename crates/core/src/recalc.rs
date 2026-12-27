//! Plays the calculation through, cell by cell, without calculating a single value: in which order, what hangs on what, and what one key press starts.

use crate::count::{block, Block, Grid};
use crate::formula::Where;
use crate::plan::{At, Plan};
use crate::source::Problem;
use crate::table::{Cost, Tables};
use alloc::{collections::BTreeSet, vec, vec::Vec};

/// More formulas than this are answered column by column instead of cell by cell.
pub const MOST_FORMULAS: usize = 4_000_000;
const WIDE: usize = 16;
/// Bit 0 of a mask: hangs on a cell that is always calculated. Bits 1 to 53: hangs on a sample cell into which somebody could type.
pub const SAMPLES: usize = 53;
const TYPED: u64 = (1 << SAMPLES) - 1;
/// Bits 54 to 61: hangs on an always calculated cell of this column. The last one stands for all columns that found no place.
pub const ROOTS: usize = 8;
const ROOT: u32 = 54;
/// Hangs on a function that is always calculated only in some versions or with some arguments.
const PERHAPS: u64 = 1 << 62;
/// Waits for itself, or for a cell that does. With "circles allowed" it is calculated again and again.
const ROUND: u64 = 1 << 63;

/// The largest value of a stretch of formulas, without looking at each of them.
struct Tree {
    depth: Vec<Vec<u32>>,
    end: Vec<Vec<f32>>,
    own: Vec<Vec<f32>>,
    mask: Vec<Vec<u64>>,
}
#[derive(Clone, Copy, Default)]
struct State {
    depth: u32,
    end: f32,
    /// The work of the longest chain inside the own column only.
    own: f32,
    mask: u64,
}
impl State {
    /// No chain is that long: "not looked at yet".
    const UNSEEN: State = State { depth: u32::MAX, end: 0.0, own: 0.0, mask: 0 };
    fn doubted(mut self, doubt: bool) -> State {
        if doubt && self.mask & 1 == 1 {
            self.mask = self.mask & !(1 | 0xFF << ROOT) | PERHAPS;
        }
        self
    }
    fn known(&self) -> bool {
        self.depth != u32::MAX
    }
    fn join(&mut self, o: State) {
        self.depth = self.depth.max(o.depth);
        self.end = self.end.max(o.end);
        self.own = self.own.max(o.own);
        self.mask |= o.mask;
    }
    /// Seen from another column: only what is waited for there counts.
    fn seen_from_elsewhere(self) -> State {
        State { own: 0.0, ..self }
    }
}
impl Tree {
    fn new(n: usize) -> Self {
        let mut t = Tree { depth: vec![], end: vec![], own: vec![], mask: vec![] };
        let mut n = n.max(1);
        loop {
            t.depth.push(vec![0; n]);
            t.end.push(vec![0.0; n]);
            t.own.push(vec![0.0; n]);
            t.mask.push(vec![0; n]);
            if n == 1 {
                return t;
            }
            n = n.div_ceil(WIDE);
        }
    }
    fn get(&self, level: usize, i: usize) -> State {
        State { depth: self.depth[level][i], end: self.end[level][i], own: self.own[level][i], mask: self.mask[level][i] }
    }
    fn set(&mut self, i: usize, s: State) {
        let mut i = i;
        for l in 0..self.depth.len() {
            let mut now = self.get(l, i);
            let before = now;
            now.join(s);
            if l > 0 && now.depth == before.depth && now.end == before.end && now.own == before.own && now.mask == before.mask {
                return;
            }
            self.depth[l][i] = now.depth;
            self.end[l][i] = now.end;
            self.own[l][i] = now.own;
            self.mask[l][i] = now.mask;
            i /= WIDE;
        }
    }
    /// Everything from `a` to `b`, without `b`.
    fn span(&self, mut a: usize, mut b: usize) -> State {
        let mut s = State::default();
        let mut l = 0;
        while a < b {
            while a < b && !a.is_multiple_of(WIDE) {
                s.join(self.get(l, a));
                a += 1;
            }
            while a < b && !b.is_multiple_of(WIDE) {
                b -= 1;
                s.join(self.get(l, b));
            }
            a /= WIDE;
            b /= WIDE;
            l += 1;
        }
        s
    }
}

/// Formulas of one stretch: same plan, rows `a` to `b`, numbered from `first` on.
#[derive(Clone, Copy, Debug)]
pub struct Stretch {
    pub at: At,
    pub plan: u32,
    pub first: u32,
}

/// Where the formulas of a column are.
struct Track {
    /// Indexes into the stretches.
    from: u32,
    to: u32,
    first: u32,
    count: u32,
    /// Cells that are filled by a formula elsewhere: rows, and the number of that formula. In order.
    filled: Vec<(u32, u32, u32)>,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Sum {
    pub formulas: u64,
    /// Formulas for which that is only possible. Their work stands in the dear case only.
    pub perhaps: u64,
    pub cost: Cost,
}
impl Sum {
    pub fn any(&self) -> bool {
        self.formulas + self.perhaps > 0
    }
}
/// How well the work of a column can be shared between cores. All times are middle prices on one core.
#[derive(Clone, Copy, Debug, Default)]
pub struct Flow {
    pub formulas: u64,
    pub work: f64,
    /// Work for the main thread: INDIRECT, macros, names with a formula in them, circles.
    pub main: f64,
    /// Making an index. Whether several cores share that is not known.
    pub once: f64,
    /// The longest chain of formulas of this column in which each waits for the one before, as far as it is known for sure. At least one formula.
    pub chain: f64,
    /// With any number of cores: when the first formula of the column begins and when the last one is ready.
    pub from: f64,
    pub to: f64,
}
impl Flow {
    /// Useful cores: at least and at most.
    pub fn cores(&self) -> (f64, f64) {
        if self.work <= 0.0 {
            return (1.0, f64::INFINITY);
        }
        let most = (self.work / self.chain.max(self.main)).min(self.formulas.max(1) as f64).max(1.0);
        ((self.work / (self.main + self.once + self.to - self.from)).clamp(1.0, most), most)
    }
    /// The same when only a part of the work is done again: its chains are at most as long as before.
    pub fn part(&self, formulas: u64, work: f64) -> (f64, f64) {
        let all = self.cores();
        if formulas >= self.formulas || self.work <= 0.0 {
            return all;
        }
        let most = all.1.min(formulas.max(1) as f64);
        ((all.0 * work / self.work).clamp(1.0, most), most)
    }
    pub fn add(&mut self, o: &Flow) {
        if o.formulas == 0 {
            return;
        }
        if self.formulas == 0 {
            *self = *o;
            return;
        }
        *self = Flow {
            formulas: self.formulas + o.formulas,
            work: self.work + o.work,
            main: self.main + o.main,
            once: self.once + o.once,
            chain: self.chain.max(o.chain),
            from: self.from.min(o.from),
            to: self.to.max(o.to),
        };
    }
}
impl core::ops::AddAssign for Sum {
    fn add_assign(&mut self, o: Sum) {
        self.formulas += o.formulas;
        self.perhaps += o.perhaps;
        self.cost += o.cost;
    }
}

/// A cell into which somebody could type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sample {
    pub sheet: u16,
    pub col: u32,
    pub row: u32,
}

#[derive(Default)]
pub struct Played {
    /// For each column that holds formulas: (sheet, column), what is calculated after every change.
    pub again: Vec<(u16, u32, Sum)>,
    /// The same for each sample cell, all columns together, and the dearest column.
    pub typing: Vec<(Sample, Sum, (u16, u32))>,
    /// The longest chain of cells that wait for each other.
    pub longest: u32,
    /// Work on the dearest chain, and all work: with the middle prices.
    pub chain_cost: f64,
    pub all_cost: f64,
    /// Formulas at which a circle closes: they wait for themselves.
    pub circular: u64,
    pub one_core_cost: f64,
    /// For each column like `again`: formulas in circles or behind them, and their work in one round.
    pub rounds: Vec<Sum>,
    /// For each of `roots`, and one more for all others: everything that is calculated again because of it.
    pub starts: Vec<Sum>,
    /// For each column like `again`: the bits of the roots on which it hangs.
    pub hangs: Vec<u8>,
    /// For each column like `again`.
    pub flows: Vec<Flow>,
}

/// The first `inputs` samples belong to what-if tables: for them only that is counted which hangs on them. For the others it is everything
/// that is calculated after typing there, also what is always calculated.
/// `roots`: the columns with formulas that are always calculated, at most `ROOTS - 1` of them.
/// `rounds`: so often a circle may be calculated, 1 when circles are not allowed.
/// `Err` when the person stopped it.
#[allow(clippy::too_many_arguments)]
pub fn play(
    grid: &Grid,
    plans: &[Plan],
    stretches: &[Stretch],
    fills: &[(u16, Block, u32)],
    samples: &[Sample],
    inputs: usize,
    roots: &[(u16, u32)],
    rounds: f64,
    tables: &Tables,
    go_on: &mut dyn FnMut() -> bool,
) -> Result<Played, Problem> {
    let total = stretches.last().map_or(0, |s| (s.first + (s.at.b - s.at.a + 1)) as usize);
    let mut out = Played { typing: samples.iter().map(|s| (*s, Sum::default(), (0, 0))).collect(), ..Default::default() };
    if total == 0 {
        return Ok(out);
    }
    // The stretches of one column stand next to each other, so the formulas of a column have consecutive numbers.
    let mut tracks: Vec<Vec<Option<Track>>> = grid.cells.iter().map(|c| c.columns.iter().map(|_| None).collect()).collect();
    for (i, s) in stretches.iter().enumerate() {
        let n = s.at.b - s.at.a + 1;
        let t = &mut tracks[s.at.sheet as usize][s.at.col as usize - 1];
        match t {
            Some(t) => {
                t.to = i as u32 + 1;
                t.count += n;
            }
            None => *t = Some(Track { from: i as u32, to: i as u32 + 1, first: s.first, count: n, filled: vec![] }),
        }
    }
    for (sheet, b, formula) in fills {
        let columns = &mut tracks[*sheet as usize];
        for c in b.c0..=b.c1.min(columns.len() as u32) {
            let t = columns[c as usize - 1].get_or_insert_with(|| Track { from: 0, to: 0, first: 0, count: 0, filled: vec![] });
            t.filled.push((b.r0, b.r1, *formula));
        }
    }
    for t in tracks.iter_mut().flatten().flatten() {
        t.filled.sort_unstable();
    }
    let mut next: Vec<u32> = (0..=total as u32).collect();
    let mut tree = Tree::new(total);
    let mut waiting = vec![0u64; total / 64 + 1];
    let mut circles = BTreeSet::new();
    struct Frame {
        id: u32,
        stretch: u32,
        area: u32,
        /// It has met a cell that waits for it.
        round: bool,
        /// The formula below it on the stack surely takes it. In a branch of `IF` it only may.
        sure: bool,
    }
    // A circle is only noted when every step of it is sure. Looking that up means going back along the waiting cells, so there is a limit;
    // behind it a circle counts as "only possible".
    let mut looks = 20_000_000u64;
    let mut stack: Vec<Frame> = Vec::new();
    fn open(next: &mut [u32], mut i: u32) -> u32 {
        while next[i as usize] != i {
            next[i as usize] = next[next[i as usize] as usize];
            i = next[i as usize];
        }
        i
    }
    // The first formula at or below this row of a column, as a number.
    let rank = |t: &Track, row: u32| -> u32 {
        if t.count == 0 {
            return t.first;
        }
        let s = &stretches[t.from as usize..t.to as usize];
        let i = if s.len() == 1 { (s[0].at.b < row) as usize } else { s.partition_point(|s| s.at.b < row) };
        match s.get(i) {
            Some(s) => s.first + row.max(s.at.a) - s.at.a,
            None => t.first + t.count,
        }
    };
    let sheets = |on: Where, here: u16| match on {
        Where::Here => here as usize..here as usize + 1,
        Where::Sheet(s) => s as usize..s as usize + 1,
        Where::Sheets(a, b) => a as usize..b as usize + 1,
        _ => 0..0,
    };
    // What each plan needs again and again.
    struct Ready {
        flat: Option<Cost>,
        /// Where its areas begin in the four lists below. One list for all stretches: a workbook can have a million of them.
        areas: u32,
    }
    // Bits of the samples that lie in an area that does not move.
    let mut bits: Vec<u64> = Vec::new();
    // The samples that have to be asked in every row: from here on in `asks`.
    let mut ask: Vec<u32> = Vec::new();
    let mut asks: Vec<u8> = Vec::new();
    // What was found out about an area that does not move. Asked once, then known.
    let mut seen: Vec<State> = Vec::new();
    let mut ready: Vec<Ready> = Vec::with_capacity(stretches.len());
    for s in stretches {
        let p = &plans[s.plan as usize];
        let flat = p.flat().then(|| p.costs((0, p.terms.len() as u32), grid, tables, At { b: s.at.a, ..s.at }));
        ready.push(Ready { flat, areas: bits.len() as u32 });
        for a in &p.areas {
            let (first, last) = (block(a, s.at.col, s.at.a), block(a, s.at.col, s.at.b));
            let mut mine = 0u64;
            ask.push(asks.len() as u32);
            for (k, x) in samples.iter().enumerate() {
                let near = sheets(a.on, s.at.sheet).contains(&(x.sheet as usize)) && x.col >= first.c0 && x.col <= first.c1;
                if near && x.row >= first.r0.min(last.r0) && x.row <= first.r1.max(last.r1) {
                    if crate::count::still(a) {
                        mine |= 2 << k
                    } else {
                        asks.push(k as u8)
                    }
                }
            }
            bits.push(mine);
            seen.push(State::UNSEEN);
        }
    }
    ask.push(asks.len() as u32);
    // The sums are kept for each column, not for each stretch: an irregular file can have hundreds of thousands of stretches.
    let mut names: Vec<(u16, u32)> = Vec::new();
    let mut column = Vec::with_capacity(stretches.len());
    for s in stretches {
        if names.last() != Some(&(s.at.sheet, s.at.col)) {
            names.push((s.at.sheet, s.at.col));
        }
        column.push(names.len() as u32 - 1);
    }
    let mut again: Vec<Sum> = vec![Sum::default(); names.len()];
    let mut touched = vec![0u64; stretches.len()];
    let mut typing: Vec<Vec<Sum>> = Vec::new();
    typing.resize_with(samples.len(), Vec::new);
    out.starts = vec![Sum::default(); ROOTS];
    out.hangs = vec![0; names.len()];
    out.flows = vec![Flow { from: f64::INFINITY, ..Flow::default() }; names.len()];
    let root: Vec<u32> = names.iter().map(|n| roots.iter().position(|r| r == n).unwrap_or(ROOTS - 1) as u32).collect();
    // For each column: formulas in circles or behind them.
    let mut turning: Vec<Sum> = vec![Sum::default(); names.len()];
    // From the first circle on a state can be read before it is complete, so nothing is kept any more.
    let mut unfinished = false;
    let mut steps = 0u32;
    for (si, s0) in stretches.iter().enumerate() {
        for start in s0.first..=s0.first + (s0.at.b - s0.at.a) {
            if open(&mut next, start) != start {
                continue;
            }
            stack.push(Frame { id: start, stretch: si as u32, area: 0, round: false, sure: true });
            waiting[start as usize / 64] |= 1 << (start % 64);
            'one: while let Some(f) = stack.last() {
                steps += 1;
                if steps & 0xFFFF == 0 && !go_on() {
                    return Err(Problem::Stopped);
                }
                let (id, k, mut round) = (f.id, f.stretch as usize, f.round);
                let s = &stretches[k];
                let p = &plans[s.plan as usize];
                let row = s.at.a + (id - s.first);
                // First everything that this formula waits for.
                let mut at = f.area as usize;
                while at < p.areas.len() {
                    let ai = at;
                    let sure = p.taken[ai];
                    let a = &p.areas[ai];
                    if !p.values[ai] || seen[ready[k].areas as usize + ai].known() {
                        at += 1;
                        continue;
                    }
                    let b = block(a, s.at.col, row);
                    for sheet in sheets(a.on, s.at.sheet) {
                        let Some(columns) = tracks.get(sheet) else { continue };
                        for c in b.c0..=b.c1.min(columns.len() as u32) {
                            let Some(t) = &columns[c as usize - 1] else { continue };
                            let mut found = None;
                            if t.count > 0 {
                                let (lo, hi) = (rank(t, b.r0), rank(t, b.r1 + 1));
                                let mut x = open(&mut next, lo);
                                // The cell itself, or one that already waits for it: a circle. It is noted and passed over.
                                while x < hi && waiting[x as usize / 64] >> (x % 64) & 1 == 1 {
                                    if sure && !circles.contains(&x) {
                                        // From this formula down to `x`: did everybody surely ask for the next one?
                                        let mut whole = true;
                                        for g in stack.iter().rev() {
                                            if g.id == x {
                                                break;
                                            }
                                            whole &= g.sure && looks > 0;
                                            looks = looks.saturating_sub(1);
                                            if !whole {
                                                break;
                                            }
                                        }
                                        if whole {
                                            circles.insert(x);
                                            out.circular += 1;
                                        }
                                    }
                                    round |= sure || !p.picked[ai];
                                    unfinished = true;
                                    x = if x + 1 < hi { open(&mut next, x + 1) } else { hi };
                                }
                                if x < hi {
                                    found = Some(x);
                                }
                            }
                            if found.is_none() && !t.filled.is_empty() {
                                let from = t.filled.partition_point(|f| f.1 < b.r0);
                                for (r0, _, g) in &t.filled[from..] {
                                    if *r0 > b.r1 {
                                        break;
                                    }
                                    if open(&mut next, *g) == *g && waiting[*g as usize / 64] >> (*g % 64) & 1 == 0 {
                                        found = Some(*g);
                                        break;
                                    }
                                }
                            }
                            if let Some(x) = found {
                                waiting[x as usize / 64] |= 1 << (x % 64);
                                if let Some(f) = stack.last_mut() {
                                    (f.area, f.round) = (at as u32, round);
                                }
                                let near = &stretches[k];
                                let stretch = if x >= near.first && x <= near.first + (near.at.b - near.at.a) { k } else { stretches.partition_point(|s| s.first <= x) - 1 };
                                stack.push(Frame { id: x, stretch: stretch as u32, area: 0, round: false, sure });
                                continue 'one;
                            }
                        }
                    }
                    at += 1;
                }
                // Now it is its turn.
                let mut st = State { mask: if round { ROUND } else { 0 }, ..State::default() };
                for (ai, a) in p.areas.iter().enumerate() {
                    let n = ready[k].areas as usize + ai;
                    st.mask |= bits[n];
                    let mine = &asks[ask[n] as usize..ask[n + 1] as usize];
                    if !mine.is_empty() {
                        let b = block(a, s.at.col, row);
                        for &q in mine {
                            let x = &samples[q as usize];
                            if x.row >= b.r0 && x.row <= b.r1 {
                                st.mask |= 2 << q;
                            }
                        }
                    }
                    if !p.values[ai] {
                        continue;
                    }
                    // `INDEX(area,3)` takes one cell, and nobody knows whether it is one of those that are always calculated.
                    let doubt = p.picked[ai] && !p.taken[ai];
                    if seen[n].known() {
                        st.join(seen[n].doubted(doubt));
                        continue;
                    }
                    let b = block(a, s.at.col, row);
                    let mut x = State::default();
                    for sheet in sheets(a.on, s.at.sheet) {
                        let Some(columns) = tracks.get(sheet) else { continue };
                        for c in b.c0..=b.c1.min(columns.len() as u32) {
                            let Some(t) = &columns[c as usize - 1] else { continue };
                            if t.count > 0 {
                                let (lo, hi) = (rank(t, b.r0), rank(t, b.r1 + 1));
                                let y = if hi == lo + 1 { tree.get(0, lo as usize) } else { tree.span(lo as usize, hi as usize) };
                                x.join(if sheet == s.at.sheet as usize && c == s.at.col { y } else { y.seen_from_elsewhere() });
                            }
                            if !t.filled.is_empty() {
                                let from = t.filled.partition_point(|f| f.1 < b.r0);
                                for (_, _, g) in t.filled[from..].iter().take_while(|f| f.0 <= b.r1) {
                                    x.join(tree.get(0, *g as usize).seen_from_elsewhere());
                                }
                            }
                        }
                    }
                    if crate::count::still(a) && !unfinished {
                        seen[n] = x;
                    }
                    st.join(x.doubted(doubt));
                }
                let cost = ready[k].flat.unwrap_or_else(|| p.costs((0, p.terms.len() as u32), grid, tables, At { a: row, b: row, ..s.at }));
                let mid = cost.middle();
                st.depth += 1;
                let begin = st.end as f64;
                st.end += mid as f32;
                st.own += mid as f32;
                st.mask |= p.volatile as u64 | (p.volatile as u64) << (ROOT + root[column[k] as usize]) | if p.perhaps_volatile { PERHAPS } else { 0 };
                out.all_cost += mid;
                if p.one_core || !p.strangers.is_empty() {
                    out.one_core_cost += mid;
                }
                let (c, always) = (column[k] as usize, st.mask & 1 == 1);
                let flow = &mut out.flows[c];
                flow.formulas += 1;
                flow.work += mid;
                // Microsoft: cells in circles are calculated on one thread.
                flow.main += if p.one_core || !p.strangers.is_empty() || st.mask & ROUND != 0 { mid } else { 0.0 };
                flow.chain = flow.chain.max(st.own as f64);
                flow.from = flow.from.min(begin);
                flow.to = flow.to.max(st.end as f64);
                if st.mask & ROUND != 0 {
                    turning[c] += Sum { formulas: 1, perhaps: 0, cost };
                }
                // At least one round, at most all that are allowed.
                let cost = Cost { lo: cost.lo, hi: cost.hi * if st.mask & ROUND != 0 { rounds } else { 1.0 } };
                if always {
                    again[c] += Sum { formulas: 1, perhaps: 0, cost };
                    let from = (st.mask >> ROOT) as u8;
                    out.hangs[c] |= from;
                    for (_, s) in out.starts.iter_mut().enumerate().filter(|(r, _)| from >> r & 1 == 1) {
                        *s += Sum { formulas: 1, perhaps: 0, cost };
                    }
                } else if st.mask & PERHAPS != 0 {
                    again[c] += Sum { formulas: 0, perhaps: 1, cost: Cost { lo: 0.0, hi: cost.hi } };
                }
                // What is always calculated is added to every sample at the end.
                let mut m = st.mask >> 1 & if always { (1 << inputs) - 1 } else { TYPED };
                touched[k] |= m << 1 | (always || st.mask & PERHAPS != 0) as u64;
                while m != 0 {
                    let q = m.trailing_zeros() as usize;
                    m &= m - 1;
                    if typing[q].is_empty() {
                        typing[q].resize(names.len(), Sum::default());
                    }
                    typing[q][c] += Sum { formulas: 1, perhaps: 0, cost };
                }
                out.longest = out.longest.max(st.depth);
                out.chain_cost = out.chain_cost.max(st.end as f64);
                tree.set(id as usize, st);
                next[id as usize] = id + 1;
                waiting[id as usize / 64] &= !(1 << (id % 64));
                stack.pop();
            }
        }
    }
    // An index that stands still may be there already, or it is made again: once for each stretch, not for each formula.
    for (k, x) in stretches.iter().enumerate().filter(|(k, _)| touched[*k] != 0) {
        let once = plans[x.plan as usize].once(grid, tables, x.at).hi;
        let c = column[k] as usize;
        if touched[k] & 1 == 1 {
            again[c].cost.hi += once;
        }
        let mut m = touched[k] >> 1;
        while m != 0 {
            typing[m.trailing_zeros() as usize][c].cost.hi += once;
            m &= m - 1;
        }
    }
    for (q, per) in typing.iter().enumerate() {
        let mut best = 0.0;
        for (c, name) in names.iter().enumerate() {
            let mut x = per.get(c).copied().unwrap_or_default();
            if q >= inputs {
                x += again[c];
            }
            out.typing[q].1 += x;
            if x.cost.middle() > best {
                best = x.cost.middle();
                out.typing[q].2 = *name;
            }
        }
    }
    out.rounds = turning;
    out.again = names.iter().zip(&again).map(|(n, s)| (n.0, n.1, *s)).collect();
    Ok(out)
}
