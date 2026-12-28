//! What one formula does, as a list of pieces of work. Each piece has a price, an area whose cells it goes through, and the reason why it is there.
//! The same list serves for one cell and for a whole column.

use crate::book::{column_key, Book, Version, EVERYWHERE};
use crate::count::{block, grows, grows_across, still, Grid, What};
use crate::formula::{parse, Area, End, Formula, Node, Refusal, Shape, Where, LAST_COL, LAST_ROW, N};
use crate::groups::{Group, How};
use crate::table::{halvings, role, Cost, Extra, Kind, Part, Tables, P};
use alloc::{rc::Rc, string::String, vec::Vec};

/// Why a piece of work is there. The page has a sentence for each.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Why {
    /// What every formula costs, and small steps with single values.
    Small,
    /// Reads all cells of an area.
    Read,
    /// Compares the cells of an area with a condition.
    Compare,
    /// Looks for an exact value in a list.
    Search,
    /// Halves a sorted list.
    Nearest,
    /// Calculates with every cell of an area, also the empty ones.
    Array,
    Sort,
    Solve,
    /// Cells whose place is only known during the calculation.
    Place,
    Link,
    Pivot,
    Outside,
    Unknown,
}
impl Why {
    pub fn word(&self) -> &'static str {
        match self {
            Why::Small => "small_steps",
            Why::Read => "reads_all",
            Why::Compare => "compares_all",
            Why::Search => "exact_search",
            Why::Nearest => "nearest_search",
            Why::Array => "array",
            Why::Sort => "sorts",
            Why::Solve => "trial_and_error",
            Why::Place => "place_unknown",
            Why::Link => "other_workbook",
            Why::Pivot => "pivot_table",
            Why::Outside => "outside",
            Why::Unknown => "unknown_function",
        }
    }
}

pub const NONE: u32 = u32::MAX;
/// Instead of the cell with a key: the key is surely a number, for example `100` or `TODAY()-30`.
pub const NUMBER: u32 = u32::MAX - 1;
/// The key is a text in the formula that no condition can misunderstand.
pub const WORD: u32 = u32::MAX - 2;
/// The same, and digits stand beside a word in it: "Shop 07". With numbers in the list that is a doubt.
pub const TAGGED_WORD: u32 = u32::MAX - 3;

/// A number of cells or values: `extra` times the cells of an area, or only `extra`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub area: u32,
    pub what: What,
    pub extra: f64,
}
const ONE: Size = Size { area: NONE, what: What::One, extra: 1.0 };
const ZERO: Size = Size { area: NONE, what: What::One, extra: 0.0 };
fn fixed(n: f64) -> Size {
    Size { area: NONE, what: What::One, extra: n }
}

/// Low and high border of a size.
type Two = (Size, Size);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Term {
    price: u32,
    /// The line of the price table for the time that is shown. Another one than `price` only where the borders hold a way of working that nobody has measured;
    /// `NONE`: in the measured way this piece of work does not exist.
    shown: u32,
    part: Part,
    lo: Size,
    hi: Size,
    /// The work is done so often: a number in `Plan::loops`.
    times: u32,
    /// Also multiplied by the number of halvings.
    log: bool,
    /// Done once for the whole column of formulas and not for each of them: making an index.
    pub once: bool,
    pub why: Why,
    /// Index into the table of functions, or `NONE`.
    pub func: u32,
    pub grow: bool,
    /// It also grows from column to column.
    pub across: bool,
    pub whole: bool,
}

/// How many cells are read, at least and at most.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reads {
    least: Size,
    most: Size,
    /// A number in `Plan::loops`.
    times: u32,
}

/// One use of a function that does real work.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Called {
    pub func: u32,
    pub why: Why,
    /// Its pieces of work in `terms`, with everything inside its brackets.
    pub terms: (u32, u32),
    /// The result is different from row to row.
    pub moves: bool,
    /// Two calls of one formula with the same number do the same work.
    pub hash: u64,
    /// For searches: the list, and what is looked for.
    pub list: u32,
    pub wanted: u64,
    /// Stands inside another call with the same `moves == false`.
    pub inside_same: bool,
}

/// Work whose size or whose better form depends on the values. The second look goes through these.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Asked {
    /// An exact search from the first cell on: the list, the cell with the key (or `NONE`), and the lines of the price table for the cheap and the dear case.
    Search { list: u32, key: u32, cheap: u32, dear: u32, maybe: bool },
    /// An area that grows from row to row and is read as a whole.
    Grow { area: u32, func: u32 },
    /// Inside an array formula: a list is compared with one value; `key` is its cell, `NUMBER` or `NONE`.
    /// `word`: a text of the formula that can be written in another way, and its plain spelling (`look::spelling`).
    Compare { list: u32, key: u32, op: u8, word: (u64, u64) },
    /// Inside an array formula: an area that is added up. `product`: it is calculated with first, `(A=x)*F`. Then a text in it is an error and TRUE is 1;
    /// as an argument of its own, `SUMPRODUCT(--(A=x),F)`, both count as nothing, just as in a conditional sum.
    Amount { area: u32, product: bool },
}

#[derive(Default, PartialEq)]
pub struct Plan {
    pub terms: Vec<Term>,
    /// How often pieces of work are repeated. Nearly every formula has one entry here, "once", so it is not kept with each piece.
    loops: Vec<[Two; 2]>,
    pub reads: Vec<Reads>,
    /// Empty cells behind the used range that are gone through all the same.
    pub empties: Vec<Reads>,
    pub areas: Vec<Area>,
    /// For each area: does the value depend on it (`true`) or only on its place?
    pub values: Vec<bool>,
    /// For each area: are its cells surely taken? Of `INDEX(G:G,5)` only one cell is taken, and nobody knows which; a branch of `IF` may never be calculated.
    pub taken: Vec<bool>,
    /// For each area: `INDEX` takes one cell out of it.
    pub picked: Vec<bool>,
    pub calls: Vec<Called>,
    pub asked: Vec<Asked>,
    /// All functions that occur, as indexes into the table.
    pub functions: Vec<u32>,
    /// Functions that are not in the table.
    pub strangers: Vec<Vec<u8>>,
    pub volatile: bool,
    pub perhaps_volatile: bool,
    pub one_core: bool,
    pub asks: bool,
    /// Reads cells whose place cannot be known.
    pub blind: bool,
    pub links: bool,
    pub lost: bool,
    pub names: u32,
    pub refused: Option<Refusal>,
}

#[derive(Clone, Copy, Debug)]
enum Val {
    One,
    Area(u32),
    /// Values in memory.
    List(Many),
    /// One cell somewhere in this area.
    Pick(u32),
    /// Cells at a place that nobody knows before the calculation.
    Place(Many),
    Fn(u32),
}

/// How many values there are, seen from the last row of the column.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Many {
    least: Size,
    /// As many as lie inside the used part of a sheet.
    used: Size,
    /// Cells without content: between the others, and behind the end of the used part.
    blank: Size,
    beyond: Size,
    rows: f64,
    cols: f64,
    /// Most of them are texts.
    text: bool,
}
impl Many {
    const SINGLE: Many = Many { least: ONE, used: ONE, blank: ZERO, beyond: ZERO, rows: 1.0, cols: 1.0, text: false };
    fn new(n: f64) -> Self {
        Many { least: fixed(n), used: fixed(n), rows: n, ..Many::SINGLE }
    }
    fn up_to(most: Size, rows: f64, cols: f64) -> Self {
        Many { used: most, rows, cols, ..Many::SINGLE }
    }
    /// After a calculation there is a value for every place, also for the empty ones.
    fn made(self) -> Self {
        Many { least: self.used, blank: self.beyond, text: false, ..self }
    }
    fn scaled(mut self, k: f64) -> Self {
        for s in [&mut self.least, &mut self.used, &mut self.blank, &mut self.beyond] {
            s.extra *= k;
        }
        self
    }
    fn often(&self) -> Two {
        (self.least, self.used)
    }
}

struct Got {
    val: Val,
    moves: bool,
    hash: u64,
}

#[derive(Clone, Copy)]
struct Ctx {
    array: bool,
    /// The function that calculates with whole lists, in whose brackets this stands.
    func: u32,
    maybe: bool,
    times: [Two; 2],
}

const ONCE: [Two; 2] = [(ONE, ONE), (ONE, ONE)];
const MOST_TERMS: usize = 20_000;

pub struct Maker<'a> {
    pub book: &'a Book,
    pub grid: &'a Grid<'a>,
    pub tables: &'a Tables,
    plan: Plan,
    here: (u16, u32, u32),
    env: Vec<(String, Val, bool)>,
    fns: Vec<(Rc<Formula>, u32, u32)>,
    deep: u32,
    /// The two sides of the last comparison, when they are texts of the formula with more than one spelling.
    words: [(u64, u64); 2],
    search_index: Option<bool>,
    compare_index: Option<bool>,
    /// The program is the one in which the lines for single functions were measured.
    mac: bool,
    /// Goes into the next pieces of work: see `Term::shown`.
    shown: Option<u32>,
}

fn mix(h: u64, x: u64) -> u64 {
    (h.rotate_left(7) ^ x).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ h >> 31
}
fn mix_all(h: u64, d: &[u8]) -> u64 {
    d.iter().fold(mix(h, d.len() as u64), |h, c| mix(h, *c as u64))
}
fn near(mut e: End) -> End {
    // One row up from row 1 is stored as "1,048,575 rows down".
    if !e.r_fix {
        if e.r > LAST_ROW / 2 {
            e.r -= LAST_ROW;
        } else if e.r < -LAST_ROW / 2 {
            e.r += LAST_ROW;
        }
    }
    if !e.c_fix {
        if e.c > LAST_COL / 2 {
            e.c -= LAST_COL;
        } else if e.c < -LAST_COL / 2 {
            e.c += LAST_COL;
        }
    }
    e
}

/// Has this program an index? `None`: not known, then both prices are used.
pub fn index_known(tables: &Tables, since: P, version: Version) -> Option<bool> {
    let from = tables.price(since).call.lo;
    match version {
        // The lines for single functions were measured on a Mac. One with a price for the rows of an index has an index.
        Version::Mac => {
            let (name, kind) = if since == P::SinceSearch { (&b"MATCH"[..], Kind::Exact) } else { (&b"COUNTIF"[..], Kind::Equal) };
            tables.function(name).and_then(|f| tables.kind(f as u32, kind)).map(|l| tables.prices[l].row.hi > 0.0)
        }
        _ if from <= 0.0 => Some(true),
        Version::Build(b) => Some(b as f64 >= from),
        Version::Old => Some(false),
        Version::NotKnown => None,
    }
}

impl<'a> Maker<'a> {
    /// `version`: the program that calculates the workbook.
    pub fn new(book: &'a Book, grid: &'a Grid<'a>, tables: &'a Tables, version: Version) -> Self {
        let since = |p: P| index_known(tables, p, version);
        Maker {
            book,
            grid,
            tables,
            plan: Plan::default(),
            here: (0, 1, 1),
            env: Vec::new(),
            fns: Vec::new(),
            deep: 0,
            words: [(0, 0); 2],
            search_index: since(P::SinceSearch),
            compare_index: since(P::SinceCompare),
            mac: version == Version::Mac,
            shown: None,
        }
    }
    /// Rules for colours: nobody has seen that the program keeps an index for them, so none is counted on.
    pub fn without_index(&mut self) {
        (self.search_index, self.compare_index, self.mac) = (Some(false), Some(false), false);
    }
    /// The work of a formula that stands in column `g.col` down to `last_row`. Its text is written as seen from column `written` and row `g.row`.
    pub fn make(&mut self, g: &Group, text: &[u8], last_row: u32, written: u16) -> Plan {
        self.plan = Plan::default();
        self.here = (g.sheet, g.col as u32, last_row);
        self.env.clear();
        self.fns.clear();
        self.deep = 0;
        let ctx = Ctx { array: matches!(g.how, How::Array | How::Dynamic), func: NONE, maybe: false, times: ONCE };
        self.small(P::Formula, 1.0, &ctx);
        self.plan.volatile |= g.marked;
        let mut f = Formula::default();
        match parse(text, written as i32, g.row as i32, self.book, &mut f) {
            Err(e) => self.plan.refused = Some(e),
            Ok(root) => {
                let f = Rc::new(f);
                if let Ok(got) = self.node(&f, root, &ctx) {
                    // The value of the cell itself.
                    if ctx.array {
                        self.load(got.val, &ctx, NONE);
                    } else {
                        self.single(got.val, &ctx);
                    }
                }
            }
        }
        let mut plan = core::mem::take(&mut self.plan);
        // What was not understood can hold NOW() or OFFSET.
        plan.perhaps_volatile |= plan.refused.is_some();
        // The long numbers of the calls hold every constant of the formula. Only "the same as an earlier one" is asked, so a short number is enough.
        // With it a million formulas that differ only in a constant have one plan.
        let long: Vec<u64> = plan.calls.iter().map(|c| c.hash).collect();
        for (c, h) in plan.calls.iter_mut().zip(&long) {
            c.hash = long.iter().position(|x| x == h).unwrap_or(0) as u64;
            if c.list == NONE || c.why != Why::Search {
                c.wanted = 0;
            }
        }
        // A workbook can have a million different plans, so none of them keeps room that it does not use.
        plan.terms.shrink_to_fit();
        plan.loops.shrink_to_fit();
        plan.reads.shrink_to_fit();
        plan.empties.shrink_to_fit();
        plan.areas.shrink_to_fit();
        plan.values.shrink_to_fit();
        plan.taken.shrink_to_fit();
        plan.picked.shrink_to_fit();
        plan.calls.shrink_to_fit();
        plan.asked.shrink_to_fit();
        plan.functions.shrink_to_fit();
        plan
    }

    // ---- writing down work

    #[allow(clippy::too_many_arguments)]
    fn work(&mut self, price: usize, part: Part, lo: Size, hi: Size, ctx: &Ctx, why: Why, func: u32) {
        let grow = [lo, hi].iter().any(|s| s.area != NONE && grows(&self.plan.areas[s.area as usize]));
        let across = [lo, hi].iter().any(|s| s.area != NONE && grows_across(&self.plan.areas[s.area as usize]));
        let whole = [lo, hi].iter().any(|s| s.area != NONE && matches!(self.plan.areas[s.area as usize].shape, Shape::Cols | Shape::Rows));
        let lo = if ctx.maybe { ZERO } else { lo };
        let times = self.often(ctx.times);
        self.plan.terms.push(Term { price: price as u32, shown: self.shown.unwrap_or(price as u32), part, lo, hi, times, log: false, once: part == Part::Row, why, func, grow, across, whole });
    }
    fn small(&mut self, p: P, n: f64, ctx: &Ctx) {
        self.work(p as usize, Part::Call, fixed(n), fixed(n), ctx, Why::Small, NONE);
    }
    fn reads(&mut self, least: Size, most: Size, ctx: &Ctx) {
        // In a branch that may never be calculated a circle is only possible. Nobody is accused of that.
        if most.area != NONE && !ctx.maybe {
            self.plan.taken[most.area as usize] = true;
        }
        let least = if ctx.maybe { ZERO } else { least };
        let times = self.often(ctx.times);
        self.plan.reads.push(Reads { least, most, times });
    }
    fn often(&mut self, t: [Two; 2]) -> u32 {
        let l = &mut self.plan.loops;
        l.iter().position(|x| *x == t).unwrap_or_else(|| {
            l.push(t);
            l.len() - 1
        }) as u32
    }
    fn area(&mut self, a: Area, value: bool) -> u32 {
        let i = match self.plan.areas.iter().position(|x| *x == a) {
            Some(i) => i,
            None => {
                self.plan.areas.push(a);
                self.plan.values.push(false);
                self.plan.taken.push(false);
                self.plan.picked.push(false);
                self.plan.areas.len() - 1
            }
        };
        self.plan.values[i] |= value;
        i as u32
    }
    fn n(&self, s: Size) -> f64 {
        if s.area == NONE {
            s.extra
        } else {
            s.extra * self.grid.at(&self.plan.areas[s.area as usize], s.what, self.here.0, self.here.1, self.here.2)
        }
    }
    fn shape(&self, a: u32) -> (f64, f64) {
        let b = block(&self.plan.areas[a as usize], self.here.1, self.here.2);
        ((b.r1 - b.r0 + 1) as f64, (b.c1 - b.c0 + 1) as f64)
    }
    /// All cells of an area, as they lie in the sheet.
    fn cells_of(&self, a: u32) -> Many {
        let s = |what| Size { area: a, what, extra: 1.0 };
        let (rows, cols) = self.shape(a);
        Many { least: s(What::Filled), used: s(What::Used), blank: s(What::AllBlank), beyond: s(What::Beyond), rows, cols, text: self.texts(a) }
    }
    /// Does the first column of the area hold more texts than numbers?
    fn texts(&self, a: u32) -> bool {
        let area = &self.plan.areas[a as usize];
        let sheet = match area.on {
            Where::Here => self.here.0,
            Where::Sheet(s) | Where::Sheets(s, _) => s,
            _ => return false,
        };
        let c = block(area, self.here.1, self.here.2).c0 as usize - 1;
        self.grid.cells.get(sheet as usize).and_then(|s| s.columns.get(c)).is_some_and(|c| c.texts > c.numbers)
    }
    /// The part of a list that holds texts out of formulas, at most.
    fn made(&self, v: Val) -> f64 {
        let Val::Area(a) = v else { return 0.0 };
        let a = &self.plan.areas[a as usize];
        let sheet = match a.on {
            Where::Here => self.here.0,
            Where::Sheet(s) | Where::Sheets(s, _) => s,
            _ => return 0.0,
        };
        let c = block(a, self.here.1, self.here.2);
        let columns = self.grid.cells.get(sheet as usize).into_iter().flat_map(|s| s.columns.iter().skip(c.c0 as usize - 1).take((c.c1 - c.c0 + 1) as usize));
        let (made, filled) = columns.fold((0.0, 0.0), |(m, f), c| (m + c.made as f64, f + (c.texts + c.numbers + c.errors) as f64));
        if filled > 0.0 && made > 0.0 {
            // The area can be just the part with the formulas.
            if still(a) && (c.r1 - c.r0) as f64 >= filled {
                (made / filled).min(1.0)
            } else {
                1.0
            }
        } else {
            made.min(1.0)
        }
    }
    fn ask(&mut self, a: Asked) {
        if !self.plan.asked.contains(&a) {
            self.plan.asked.push(a);
        }
    }
    /// The area, if this is a single cell.
    fn cell(&self, v: Val) -> u32 {
        match v {
            Val::Area(a) if self.plan.areas[a as usize].shape == Shape::Cell => a,
            _ => NONE,
        }
    }
    fn growing(&self, v: Val) -> bool {
        matches!(v, Val::Area(a) if grows(&self.plan.areas[a as usize]))
    }
    /// More than one value?
    fn many(&self, v: Val) -> bool {
        match v {
            Val::List(_) | Val::Place(_) => true,
            Val::Area(a) => self.plan.areas[a as usize].shape != Shape::Cell,
            _ => false,
        }
    }

    /// One step of the calculation for every value of a list. Empty cells behind the used part cost less, but they count.
    fn each(&mut self, line: usize, m: Many, ctx: &Ctx, why: Why, func: u32) {
        self.work(line, Part::Call, ONE, ONE, ctx, Why::Small, func);
        self.work(line, Part::Cell, m.least, m.used, ctx, why, func);
        self.empty(m, m.beyond, ctx, why, func);
    }
    fn empty(&mut self, m: Many, most: Size, ctx: &Ctx, why: Why, func: u32) {
        if m.blank.extra != 0.0 || most.extra != 0.0 {
            match self.tables.extra(Extra::Empty) {
                Some(line) => self.work(line, Part::Cell, m.blank, most, ctx, why, func),
                None => self.work(P::Array as usize, Part::Blank, m.blank, most, ctx, why, func),
            }
        }
    }

    /// Reads every cell that holds something. Empty cells up to the end of the used range cost next to nothing.
    fn read_all(&mut self, v: Val, price: usize, ctx: &Ctx, why: Why, func: u32) {
        // A class for functions with single values says nothing about lists, for example the holidays in NETWORKDAYS.
        let price = if price < P::Last as usize && self.tables.prices[price].cell.hi == 0.0 { P::Read as usize } else { price };
        match v {
            Val::One | Val::Fn(_) => {}
            Val::Area(a) => {
                let s = |what| Size { area: a, what, extra: 1.0 };
                if let Where::Outside(_) = self.plan.areas[a as usize].on {
                    self.work(P::Link as usize, Part::Cell, ONE, s(What::All), ctx, Why::Link, func);
                    return;
                }
                self.work(price, Part::Cell, s(What::Filled), s(What::Filled), ctx, why, func);
                if self.plan.areas[a as usize].shape != Shape::Cell {
                    self.work(price, Part::Blank, s(What::UsedBlank), s(What::UsedBlank), ctx, why, func);
                }
                self.reads(s(What::Filled), s(What::Used), ctx);
            }
            Val::List(m) => {
                self.work(price, Part::Cell, m.least, m.used, ctx, why, func);
                self.empty(m, m.beyond, ctx, why, func);
            }
            Val::Pick(_) => {
                self.work(price, Part::Cell, ZERO, ONE, ctx, why, func);
                self.reads(ZERO, ONE, ctx);
            }
            Val::Place(m) => {
                self.work(price, Part::Cell, ZERO, m.used, ctx, Why::Place, func);
                self.reads(ZERO, m.used, ctx);
            }
        }
    }
    fn single(&mut self, v: Val, ctx: &Ctx) {
        let one = |s: &mut Self| s.work(P::Value as usize, Part::Call, ZERO, ONE, ctx, Why::Small, NONE);
        match v {
            Val::Area(a) if self.plan.areas[a as usize].shape == Shape::Cell => {
                if let Where::Outside(_) = self.plan.areas[a as usize].on {
                    self.work(P::Link as usize, Part::Cell, ONE, ONE, ctx, Why::Link, NONE);
                    return;
                }
                one(self);
                let s = Size { area: a, what: What::Filled, extra: 1.0 };
                self.reads(s, Size { what: What::Used, ..s }, ctx);
            }
            Val::Area(_) | Val::Pick(_) | Val::Place(_) => {
                one(self);
                self.reads(ZERO, ONE, ctx);
            }
            _ => {}
        }
    }
    /// Takes all values of an area into memory, also the empty ones. That itself is part of the price of the step that needs them.
    fn load(&mut self, v: Val, ctx: &Ctx, func: u32) -> Many {
        match v {
            Val::Area(a) => {
                let s = |what| Size { area: a, what, extra: 1.0 };
                if self.plan.areas[a as usize].shape == Shape::Cell {
                    self.single(v, ctx);
                    return Many { text: self.texts(a), ..Many::SINGLE };
                }
                if let Where::Outside(_) = self.plan.areas[a as usize].on {
                    self.work(P::Link as usize, Part::Cell, ONE, s(What::All), ctx, Why::Link, func);
                    let (rows, cols) = self.shape(a);
                    return Many::up_to(s(What::All), rows, cols);
                }
                self.reads(s(What::Filled), s(What::Used), ctx);
                if !ctx.maybe {
                    let times = self.often(ctx.times);
                    self.plan.empties.push(Reads { least: s(What::Beyond), most: s(What::Beyond), times });
                }
                self.cells_of(a)
            }
            Val::List(m) => m,
            Val::Place(m) => {
                self.reads(ZERO, m.used, ctx);
                m
            }
            _ => {
                self.single(v, ctx);
                Many::SINGLE
            }
        }
    }
    /// The size of the result when lists are calculated with each other: that of the largest, or a whole table when a column meets a row.
    fn together(&self, parts: &[Many]) -> Many {
        let rows = parts.iter().fold(1.0, |m: f64, p| m.max(p.rows));
        let cols = parts.iter().fold(1.0, |m: f64, p| m.max(p.cols));
        let Some(big) = parts.iter().max_by(|a, b| (a.rows * a.cols).total_cmp(&(b.rows * b.cols))) else { return Many::SINGLE };
        let more = rows * cols / (big.rows * big.cols).max(1.0);
        Many { rows, cols, text: parts.iter().any(|p| p.text), ..big.scaled(more) }
    }
    fn inside(&self, ctx: &Ctx, t: Two) -> Ctx {
        let mut c = *ctx;
        if c.times[0] == (ONE, ONE) {
            c.times[0] = t;
        } else if c.times[1] == (ONE, ONE) {
            c.times[1] = t;
        } else {
            // Three loops inside each other: the last one as a plain number.
            c.times[1].0.extra *= self.n(t.0);
            c.times[1].1.extra *= self.n(t.1);
        }
        c
    }
    fn list(&self, m: Many) -> Val {
        if m.used == ONE {
            Val::One
        } else {
            Val::List(m)
        }
    }

    // ---- going through the formula

    fn node(&mut self, f: &Rc<Formula>, n: N, ctx: &Ctx) -> Result<Got, ()> {
        if self.plan.terms.len() > MOST_TERMS || self.deep > 150 {
            self.plan.refused = Some(Refusal::Deep);
            return Err(());
        }
        self.deep += 1;
        let r = self.node_inner(f, n, ctx);
        self.deep -= 1;
        r
    }
    fn node_inner(&mut self, f: &Rc<Formula>, n: N, ctx: &Ctx) -> Result<Got, ()> {
        let got = |val, moves, hash| Ok(Got { val, moves, hash });
        match f.nodes[n as usize] {
            Node::Num(v) => got(Val::One, false, mix(1, v.to_bits())),
            Node::Text(w) => got(Val::One, false, mix_all(2, &f.words[w as usize])),
            Node::Bool(b) => got(Val::One, false, mix(3, b as u64)),
            Node::Error => {
                self.plan.lost = true;
                got(Val::One, false, 4)
            }
            Node::Missing => got(Val::One, false, 5),
            Node::Constant(k) => got(Val::List(Many { rows: 1.0, cols: k as f64, ..Many::new(k as f64) }), false, mix(6, k as u64)),
            Node::Area(a) => {
                let a = Area { a: near(a.a), b: near(a.b), ..a };
                self.placed(a)
            }
            Node::Table(w, b) => self.table(&f.words[w as usize], &f.words[b as usize]),
            Node::Word(w, on) => self.named(&f.words[w as usize], on, ctx),
            Node::One(o, x) => {
                // -5 is a number, not a calculation.
                let number = matches!(f.nodes[x as usize], Node::Num(_));
                let x = self.node(f, x, ctx)?;
                if number {
                    return got(Val::One, false, mix(x.hash, o as u64));
                }
                self.operator(&[&x], [NONE; 2], o, ctx)
            }
            Node::Two(o, x, y) => {
                let word = |n: N| match f.nodes[n as usize] {
                    Node::Text(w) => core::str::from_utf8(&f.words[w as usize]).ok(),
                    _ => None,
                };
                let sure = [x, y].map(|n| match word(n).and_then(crate::look::harmless) {
                    Some(tagged) => {
                        if tagged {
                            TAGGED_WORD
                        } else {
                            WORD
                        }
                    }
                    None if f.surely_a_number(n) => NUMBER,
                    None => NONE,
                });
                self.words = [x, y].map(|n| word(n).filter(|t| crate::look::has_twins(t)).map_or((0, 0), crate::look::spelling));
                let words = self.words;
                let x = self.node(f, x, ctx)?;
                let y = self.node(f, y, ctx)?;
                self.words = words;
                self.operator(&[&x, &y], sure, o, ctx)
            }
            Node::Call(w, first, count, on) => self.call(f, w, first, count, on, ctx),
            Node::Apply(x, first, count) => {
                let g = self.node(f, x, ctx)?;
                match g.val {
                    Val::Fn(k) => self.apply(k, f, first, count, ctx, g.hash),
                    _ => self.stranger(b"", f, first, count, ctx),
                }
            }
            Node::Range(x, y) => {
                let quiet = *ctx;
                let x = self.node(f, x, &quiet)?;
                let y = self.node(f, y, &quiet)?;
                let hash = mix(mix(7, x.hash), y.hash);
                let of = |v: Val| match v {
                    Val::Area(a) | Val::Pick(a) => Some(self.plan.areas[a as usize]),
                    _ => None,
                };
                if let (Some(p), Some(q)) = (of(x.val), of(y.val)) {
                    let both = Area { on: p.on, a: p.a, b: q.b, shape: Shape::Area };
                    if matches!((x.val, y.val), (Val::Area(_), Val::Area(_))) {
                        // `$F$2:INDEX(F:F,ROW())`: both ends are known. It grows like `$F$2:F2`.
                        return self.placed(both).map(|g| Got { hash, moves: g.moves || x.moves || y.moves, ..g });
                    }
                    // The end is known only during the calculation, but it lies inside the area of INDEX.
                    let i = self.area(both, true);
                    let d = self.shape(i);
                    return got(Val::Place(Many::up_to(Size { area: i, what: What::Used, extra: 1.0 }, d.0, d.1)), x.moves || y.moves, hash);
                }
                self.plan.blind = true;
                got(Val::Place(self.anywhere()), x.moves || y.moves, hash)
            }
            Node::Union(x, y) | Node::Meet(x, y) => {
                let (gx, gy) = (self.node(f, x, ctx)?, self.node(f, y, ctx)?);
                let hash = mix(mix(8, gx.hash), gy.hash);
                let size = |s: &Self, v: Val| match v {
                    Val::Area(a) => s.n(Size { area: a, what: What::Used, extra: 1.0 }),
                    Val::Place(m) | Val::List(m) => s.n(m.used),
                    _ => 1.0,
                };
                let (a, b) = (size(self, gx.val), size(self, gy.val));
                let n = if matches!(f.nodes[n as usize], Node::Union(..)) { a + b } else { a.min(b) };
                got(Val::Place(Many::up_to(fixed(n), n, 1.0)), gx.moves || gy.moves, hash)
            }
            Node::Spill(x) => {
                let x = self.node(f, x, ctx)?;
                self.spilled(x)
            }
            Node::Single(x) => {
                let x = self.node(f, x, &Ctx { array: false, ..*ctx })?;
                self.single(x.val, ctx);
                got(Val::One, true, mix(9, x.hash))
            }
        }
    }
    fn placed(&mut self, a: Area) -> Result<Got, ()> {
        let i = self.area(a, true);
        let moves = !still(&a);
        self.plan.links |= matches!(a.on, Where::Outside(_));
        self.plan.lost |= a.on == Where::Lost;
        // Columns as numbers, rows as distances: the same cell seen from two columns gets the same number.
        let b = block(&a, self.here.1, self.here.2);
        let on = match a.on {
            Where::Here => self.here.0 as u64,
            Where::Sheet(s) => s as u64,
            Where::Sheets(x, y) => 1 << 20 | (x as u64) << 32 | y as u64,
            Where::Outside(k) => 1 << 21 | k as u64,
            Where::Lost => 1 << 22,
        };
        let r = |e: End| (e.r as i64 as u64) << 1 | e.r_fix as u64;
        let h = [on, b.c0 as u64, b.c1 as u64, r(a.a), r(a.b)].iter().fold(10, |h, x| mix(h, *x));
        Ok(Got { val: Val::Area(i), moves, hash: h })
    }
    fn spilled(&mut self, x: Got) -> Result<Got, ()> {
        let hash = mix(11, x.hash);
        if let Val::Area(a) = x.val {
            let area = self.plan.areas[a as usize];
            let s = match area.on {
                Where::Here => self.here.0,
                Where::Sheet(s) => s,
                _ => {
                    self.plan.blind = true;
                    return Ok(Got { val: Val::Place(self.anywhere()), moves: x.moves, hash });
                }
            };
            let b = block(&area, self.here.1, self.here.2);
            let fills = &self.grid.cells[s as usize].fills;
            if still(&area) {
                // The file says how far the result reached when it was saved.
                if let Some(f) = fills.iter().find(|f| f.area.c0 == b.c0 && f.area.r0 == b.r0) {
                    let e = |c: u32, r: u32| End { c: c as i32, r: r as i32, c_fix: true, r_fix: true };
                    return self.placed(Area { on: area.on, a: e(f.area.c0, f.area.r0), b: e(f.area.c1, f.area.r1), shape: Shape::Area }).map(|g| Got { hash, ..g });
                }
            }
            let most = fills.iter().map(|f| f.area.cells()).max().unwrap_or(1) as f64;
            return Ok(Got { val: Val::Place(Many::up_to(fixed(most), most, 1.0)), moves: x.moves, hash });
        }
        Ok(Got { val: x.val, moves: x.moves, hash })
    }
    /// All cells of the largest sheet: more than that no reference inside this workbook can reach.
    fn anywhere(&self) -> Many {
        let (c, r) = self.grid.used.iter().fold((1.0, 1.0), |m: (f64, f64), u| if u.0 as f64 * u.1 as f64 > m.0 * m.1 { (u.0 as f64, u.1 as f64) } else { m });
        Many::up_to(fixed(c * r), r, c)
    }

    /// `sure`: which of the two parts is surely a number, or a text without any danger.
    fn operator(&mut self, parts: &[&Got], sure: [u32; 2], o: u8, ctx: &Ctx) -> Result<Got, ()> {
        let hash = parts.iter().fold(mix(12, o as u64), |h, p| mix(h, p.hash));
        let moves = parts.iter().any(|p| p.moves);
        let join = self.tables.extra(Extra::Join).unwrap_or(P::Text as usize);
        if !(ctx.array && parts.iter().any(|p| self.many(p.val))) {
            // {1,2}+1 outside of an array formula: only the first value counts
            for p in parts {
                self.single(p.val, ctx);
            }
            self.work(if o == b'&' { join } else { P::Operator as usize }, Part::Call, ONE, ONE, ctx, Why::Small, NONE);
            return Ok(Got { val: Val::One, moves, hash });
        }
        let sizes: Vec<_> = parts.iter().map(|p| self.load(p.val, ctx, ctx.func)).collect();
        let m = self.together(&sizes);
        for (i, p) in parts.iter().enumerate() {
            if let (Val::Area(a), true) = (p.val, self.many(p.val)) {
                match (o, parts.len()) {
                    // Seen from the list: `5 < list` is the same as `list > 5`.
                    (b'=' | b'<' | b'>' | b'l' | b'g' | b'n', 2) => {
                        let turned = match o {
                            b'<' => b'>',
                            b'>' => b'<',
                            b'l' => b'g',
                            b'g' => b'l',
                            o => o,
                        };
                        let key = if sure[1 - i] != NONE { sure[1 - i] } else { self.cell(parts[1 - i].val) };
                        self.ask(Asked::Compare { list: a, key, op: if i == 0 { o } else { turned }, word: if matches!(key, WORD | TAGGED_WORD) { self.words[1 - i] } else { (0, 0) } });
                    }
                    _ => self.ask(Asked::Amount { area: a, product: true }),
                }
            }
        }
        if o == b'&' {
            self.work(join, Part::Call, m.used, m.used, ctx, Why::Array, ctx.func);
            self.empty(m, m.beyond, ctx, Why::Array, ctx.func);
        } else {
            let step = if !matches!(o, b'=' | b'<' | b'>' | b'l' | b'g' | b'n') {
                Extra::Math
            } else if m.text {
                Extra::CompareText
            } else {
                Extra::CompareNumber
            };
            self.each(self.tables.extra(step).unwrap_or(P::Array as usize), m, ctx, Why::Array, ctx.func);
        }
        Ok(Got { val: Val::List(Many { text: o == b'&', ..m.made() }), moves, hash })
    }

    fn named(&mut self, w: &[u8], on: Where, ctx: &Ctx) -> Result<Got, ()> {
        let key = String::from_utf8_lossy(w).to_lowercase();
        let bare = key.strip_prefix("_xlpm.").unwrap_or(&key);
        if let Some((_, v, m)) = self.env.iter().rev().find(|e| e.0 == bare) {
            return Ok(Got { val: *v, moves: *m, hash: mix_all(13, bare.as_bytes()) });
        }
        if self.book.tables.contains_key(&key) {
            return self.table(w, b"");
        }
        let book = self.book;
        let scope = match on {
            Where::Sheet(s) => s,
            _ => self.here.0,
        };
        let name = book.names.get(&(key.clone(), scope)).or_else(|| book.names.get(&(key.clone(), EVERYWHERE)));
        let Some(name) = name.filter(|_| !matches!(on, Where::Outside(_))) else {
            if let Where::Outside(_) = on {
                self.plan.links = true;
                self.work(P::Link as usize, Part::Cell, ONE, fixed(1000.0), ctx, Why::Link, NONE);
            } else {
                self.plan.lost = true; // #NAME?
            }
            return Ok(Got { val: Val::One, moves: false, hash: mix_all(14, w) });
        };
        self.plan.names += 1;
        if self.deep > 60 {
            self.plan.refused = Some(Refusal::Deep);
            return Err(());
        }
        let mut f = Formula::default();
        // References in a name are written as seen from cell A1.
        match parse(&name.text, 1, 1, book, &mut f) {
            Err(e) => {
                self.plan.refused = Some(e);
                Err(())
            }
            Ok(root) => {
                // Microsoft: functions and operators inside the definition of a name run on the main thread only.
                // https://learn.microsoft.com/en-us/office/client-developer/excel/multithreaded-recalculation-in-excel (read 2026-12-27)
                self.plan.one_core |= f.nodes.iter().any(|n| matches!(n, Node::Call(..) | Node::One(..) | Node::Two(..)));
                let f = Rc::new(f);
                let outer = core::mem::take(&mut self.env);
                self.deep += 3;
                // Names are always calculated like array formulas.
                let r = self.node(&f, root, &Ctx { array: true, ..*ctx });
                self.deep -= 3;
                self.env = outer;
                r
            }
        }
    }

    fn table(&mut self, name: &[u8], spec: &[u8]) -> Result<Got, ()> {
        let key = String::from_utf8_lossy(name).to_lowercase();
        let book = self.book;
        let Some(t) = book.tables.get(&key) else {
            self.plan.lost = true;
            return Ok(Got { val: Val::One, moves: false, hash: mix_all(15, name) });
        };
        let (mut top, mut bottom) = (t.area.r0 + t.header, t.area.r1.saturating_sub(t.totals));
        let (mut c0, mut c1) = (t.area.c0, t.area.c1);
        let mut row = false;
        let (mut from, mut depth, mut plain) = (0usize, 0, Vec::new());
        let mut items: Vec<Vec<u8>> = Vec::new();
        // `[#This Row],[a]:[b]` or `a` or `[a]`. The sign ' protects the next one.
        let mut i = 0;
        while i < spec.len() {
            match spec[i] {
                b'\'' if i + 1 < spec.len() => {
                    plain.push(spec[i + 1]);
                    i += 1;
                }
                b'[' => {
                    depth += 1;
                    plain.clear();
                    from = 1;
                }
                b']' => {
                    depth -= 1;
                    items.push(core::mem::take(&mut plain));
                }
                b',' | b' ' | b':' if depth == 0 && from == 1 => {
                    if spec[i] == b':' {
                        items.push(b":".to_vec());
                    }
                }
                c => plain.push(c),
            }
            i += 1;
        }
        if from == 0 && !plain.is_empty() {
            items.push(plain);
        }
        let mut columns: Vec<u32> = Vec::new();
        let mut unknown = false;
        let mut special = false;
        for it in &items {
            let k = column_key(it);
            match k.as_str() {
                ":" => {}
                "#all" => (top, bottom, special) = (t.area.r0, t.area.r1, true),
                "#data" => {
                    top = if special { top } else { t.area.r0 + t.header };
                    special = true;
                }
                "#headers" => {
                    if special {
                        top = t.area.r0
                    } else {
                        (top, bottom) = (t.area.r0, t.area.r0)
                    }
                    special = true;
                }
                "#totals" => {
                    if special {
                        bottom = t.area.r1
                    } else {
                        (top, bottom) = (t.area.r1, t.area.r1)
                    }
                    special = true;
                }
                "#this row" => row = true,
                k => match t.columns.iter().position(|c| c == k) {
                    Some(p) => columns.push(t.area.c0 + p as u32),
                    None => unknown = true,
                },
            }
        }
        if let (Some(a), Some(b)) = (columns.iter().min(), columns.iter().max()) {
            (c0, c1) = (*a, *b);
        }
        if unknown {
            self.plan.lost = true;
        }
        let e = |c: u32, r: i32, fix: bool| End { c: c as i32, r, c_fix: true, r_fix: fix };
        let (a, b) = if row { (e(c0, 0, false), e(c1, 0, false)) } else { (e(c0, top as i32, true), e(c1, bottom.max(top) as i32, true)) };
        let shape = if a == b { Shape::Cell } else { Shape::Area };
        let on = if t.sheet == self.here.0 { Where::Here } else { Where::Sheet(t.sheet) };
        self.placed(Area { on, a, b, shape })
    }

    fn args(f: &Formula, first: u32, count: u32) -> &[N] {
        &f.list[first as usize..(first + count) as usize]
    }
    /// A number that stands in the formula itself.
    fn literal(f: &Formula, a: &[N], i: usize) -> Option<f64> {
        match f.nodes[*a.get(i)? as usize] {
            Node::Num(v) => Some(v),
            Node::Bool(b) => Some(b as u8 as f64),
            Node::Missing => Some(0.0),
            Node::One(b'-', x) => match f.nodes[x as usize] {
                Node::Num(v) => Some(-v),
                _ => None,
            },
            _ => None,
        }
    }
    /// A number that is the same in every row, or that follows the row: `ROW()-1` is `(1, -1)`, one times the row minus one.
    fn follows(&self, f: &Formula, n: N) -> Option<(f64, f64)> {
        let int = |x: f64| x.abs() < 1e9 && x as i64 as f64 == x;
        let whole = |v: (f64, f64)| (int(v.0) && int(v.1)).then_some(v);
        match f.nodes[n as usize] {
            Node::Num(v) => whole((0.0, v)),
            Node::Missing => Some((0.0, 0.0)),
            Node::One(b'-', x) => self.follows(f, x).map(|v| (-v.0, -v.1)),
            Node::Two(o, x, y) => {
                let (x, y) = (self.follows(f, x)?, self.follows(f, y)?);
                match o {
                    b'+' => Some((x.0 + y.0, x.1 + y.1)),
                    b'-' => Some((x.0 - y.0, x.1 - y.1)),
                    b'*' if x.0 == 0.0 => whole((x.1 * y.0, x.1 * y.1)),
                    b'*' if y.0 == 0.0 => whole((x.0 * y.1, x.1 * y.1)),
                    _ => None,
                }
            }
            Node::Call(w, first, count, Where::Here) => {
                let name = self.tables.functions[self.tables.function(&f.words[w as usize])?].name;
                let args = Self::args(f, first, count);
                let area = |i: usize| match f.nodes[*args.get(i)? as usize] {
                    Node::Area(a) => Some(Area { a: near(a.a), b: near(a.b), ..a }),
                    _ => None,
                };
                match (name, args.len()) {
                    ("ROW", 0) => Some((1.0, 0.0)),
                    ("ROW", 1) => area(0).filter(|a| a.shape == Shape::Cell).map(|a| (if a.a.r_fix { 0.0 } else { 1.0 }, a.a.r as f64)),
                    ("ROWS", 1) => {
                        let a = area(0)?;
                        let k = |fix: bool| if fix { 0.0 } else { 1.0 };
                        let v = (k(a.b.r_fix) - k(a.a.r_fix), (a.b.r - a.a.r + 1) as f64);
                        (v.0 >= 0.0).then_some(v)
                    }
                    // The file says how many cells are filled. That is the answer of COUNTA as long as nobody changes it.
                    ("COUNTA", 1) => area(0).filter(still).map(|a| (0.0, self.grid.at(&a, What::Filled, self.here.0, self.here.1, self.here.2))),
                    _ => None,
                }
            }
            _ => None,
        }
    }
    /// The smallest and the largest value that a number in the formula can have.
    fn between(&self, f: &Formula, n: N) -> Option<(f64, f64)> {
        if let Some((k, c)) = self.follows(f, n) {
            let (x, y) = (k + c, k * self.here.2 as f64 + c);
            return Some((x.min(y), x.max(y)));
        }
        match f.nodes[n as usize] {
            Node::One(b'-', x) => self.between(f, x).map(|v| (-v.1, -v.0)),
            Node::Two(o, x, y) => {
                let (x, y) = (self.between(f, x)?, self.between(f, y)?);
                match o {
                    b'+' => Some((x.0 + y.0, x.1 + y.1)),
                    b'-' => Some((x.0 - y.1, x.1 - y.0)),
                    _ => None,
                }
            }
            Node::Call(w, first, count, Where::Here) => {
                let name = self.tables.functions[self.tables.function(&f.words[w as usize])?].name;
                let args = Self::args(f, first, count);
                let all: Option<Vec<_>> = args.iter().map(|a| self.between(f, *a)).collect();
                let pick = |g: fn(f64, f64) -> f64| {
                    let all = all.clone()?;
                    let first = *all.first()?;
                    Some(all.iter().fold(first, |m, v| (g(m.0, v.0), g(m.1, v.1))))
                };
                match name {
                    "MIN" => pick(f64::min),
                    "MAX" => pick(f64::max),
                    "MOD" => match f.nodes[*args.get(1)? as usize] {
                        Node::Num(k) if k >= 1.0 => Some((0.0, k)),
                        _ => None,
                    },
                    _ => None,
                }
            }
            _ => None,
        }
    }
    /// One end of an area, moved by a number that may follow the row.
    fn moved(e: End, by: (f64, f64)) -> Option<End> {
        let r = End { r: e.r + by.1 as i32, ..e };
        match (by.0 as i32, e.r_fix) {
            (0, _) => Some(r),
            (1, true) => Some(End { r_fix: false, ..r }),
            (-1, false) => Some(End { r_fix: true, ..r }),
            _ => None,
        }
    }
    fn inside_sheet(&self, a: &Area) -> bool {
        let ok = |e: End| {
            let (r, c) = (if e.r_fix { e.r } else { e.r + self.here.2 as i32 }, if e.c_fix { e.c } else { e.c + self.here.1 as i32 });
            (1..=LAST_ROW).contains(&r) && (1..=LAST_COL).contains(&c)
        };
        ok(a.a) && ok(a.b)
    }

    fn stranger(&mut self, name: &[u8], f: &Rc<Formula>, first: u32, count: u32, ctx: &Ctx) -> Result<Got, ()> {
        let mut hash = mix_all(16, name);
        if !name.is_empty() && !self.plan.strangers.iter().any(|s| s == name) && self.plan.strangers.len() < 64 {
            self.plan.strangers.push(name.to_vec());
        }
        // An own function can ask to be calculated after every change. The file does not show it.
        self.plan.perhaps_volatile = true;
        self.work(P::Unknown as usize, Part::Call, ONE, ONE, ctx, Why::Unknown, NONE);
        for &a in Self::args(f, first, count) {
            let g = self.node(f, a, ctx)?;
            hash = mix(hash, g.hash);
            self.read_all(g.val, P::Unknown as usize, ctx, Why::Unknown, NONE);
        }
        // Nobody knows whether its result changes, so it is never called "the same in every row".
        Ok(Got { val: Val::One, moves: true, hash })
    }

    fn call(&mut self, f: &Rc<Formula>, w: u32, first: u32, count: u32, on: Where, ctx: &Ctx) -> Result<Got, ()> {
        let name = &f.words[w as usize];
        let known = if on == Where::Here { self.tables.function(name) } else { None };
        let Some(k) = known else {
            // A function that somebody defined in the list of names, or as a value in LET.
            let key = String::from_utf8_lossy(name).to_lowercase();
            let bare = key.strip_prefix("_xlpm.").unwrap_or(&key);
            let own = self.env.iter().rev().find(|e| e.0 == bare).map(|e| e.1).or_else(|| {
                let named = self.book.names.contains_key(&(key.clone(), self.here.0)) || self.book.names.contains_key(&(key.clone(), EVERYWHERE));
                (named && on == Where::Here).then(|| self.named(name, on, ctx).ok().map(|g| g.val)).flatten()
            });
            if let Some(Val::Fn(l)) = own {
                return self.apply(l, f, first, count, ctx, mix_all(17, key.as_bytes()));
            }
            if key == "__xludf.dummyfunction" {
                // An export from Google Sheets: a formula that only exists there. The stored value is all that is left.
                return Ok(Got { val: Val::One, moves: false, hash: 18 });
            }
            self.plan.asks |= key.starts_with("_xll.");
            return self.stranger(name, f, first, count, ctx);
        };
        let func = k as u32;
        if !self.plan.functions.contains(&func) {
            self.plan.functions.push(func);
        }
        let t = &self.tables.functions[k];
        self.plan.volatile |= t.volatile;
        self.plan.perhaps_volatile |= t.sometimes;
        self.plan.one_core |= t.one_core;
        self.plan.asks |= t.asks;
        let from = self.plan.terms.len() as u32;
        let calls_from = self.plan.calls.len();
        let mut list = (NONE, 0u64);
        let mut g = if t.roles == "!" { self.special(f, func, t.name, first, count, ctx, &mut list)? } else { self.usual(f, func, first, count, ctx)? };
        g.moves |= matches!(t.name, "RAND" | "RANDBETWEEN" | "RANDARRAY") || (count == 0 && matches!(t.name, "ROW" | "CELL"));
        g.hash = mix(mix_all(g.hash, t.name.as_bytes()), count as u64);
        let to = self.plan.terms.len() as u32;
        let why = self.plan.terms[from as usize..].iter().map(|t| t.why).filter(|w| *w != Why::Small).max();
        if let Some(why) = why {
            if !g.moves {
                for c in &mut self.plan.calls[calls_from..] {
                    c.inside_same = true;
                }
            }
            self.plan.calls.push(Called { func, why, terms: (from, to), moves: g.moves, hash: g.hash, list: list.0, wanted: list.1, inside_same: false });
        }
        Ok(g)
    }

    fn usual(&mut self, f: &Rc<Formula>, func: u32, first: u32, count: u32, ctx: &Ctx) -> Result<Got, ()> {
        let t = &self.tables.functions[func as usize];
        let args = Self::args(f, first, count);
        let (mut hash, mut moves) = (19u64, false);
        let inner = Ctx { array: ctx.array || t.lists, func: if t.lists { func } else { ctx.func }, ..*ctx };
        let mut got: Vec<(u8, Val, N)> = Vec::with_capacity(args.len());
        for (i, &a) in args.iter().enumerate() {
            let g = self.node(f, a, &inner)?;
            hash = mix(hash, g.hash);
            moves |= g.moves;
            if !matches!(f.nodes[a as usize], Node::Missing) {
                got.push((role(t.roles, i), g.val, a));
            }
        }
        for g in &got {
            if let Val::Area(a) = g.1 {
                if g.0 == b'r' && self.growing(g.1) {
                    self.ask(Asked::Grow { area: a, func });
                } else if t.name == "SUMPRODUCT" && self.many(g.1) {
                    self.ask(Asked::Amount { area: a, product: false });
                }
            }
        }
        let grow = got.iter().any(|g| matches!(g.0, b'r' | b'c' | b'k') && self.growing(g.1));
        let price = grow.then(|| self.tables.kind(func, Kind::Running)).flatten().unwrap_or(t.price);
        if t.roles.contains('c') {
            let val = self.conditions(f, func, &got, grow, ctx, inner.array);
            return Ok(Got { val, moves, hash });
        }
        let mut lists: Vec<Many> = Vec::new();
        let mut out: Option<Many> = None;
        for &(what, v, n) in &got {
            match what {
                b'r' => self.read_all(v, price, ctx, Why::Read, func),
                b'a' => {
                    let l = self.load(v, ctx, func);
                    out.get_or_insert(l);
                    lists.push(l);
                }
                b'k' => {
                    let l = if self.many(v) { self.load(v, ctx, func) } else { Many::SINGLE };
                    let least = if matches!(v, Val::Place(_)) { ZERO } else { l.least };
                    if t.own {
                        // Measured: the price holds the reading and the sorting.
                        self.work(price, Part::Cell, least, l.used, ctx, Why::Sort, func);
                    } else {
                        self.work(P::Read as usize, Part::Cell, least, l.used, ctx, Why::Sort, func);
                        self.work(price, Part::Cell, least, l.used, ctx, Why::Sort, func);
                        if let Some(t) = self.plan.terms.last_mut() {
                            t.log = true;
                        }
                    }
                    self.empty(l, l.beyond, ctx, Why::Sort, func);
                    // FREQUENCY gives one number more than there are limits. The others: at most as many as there were.
                    out = Some(if t.name == "FREQUENCY" {
                        Many { least: l.used, blank: ZERO, beyond: ZERO, text: false, ..l }
                    } else {
                        Many { least: ONE, blank: ZERO, beyond: ZERO, ..out.unwrap_or(l) }
                    });
                }
                b'p' => {
                    if let Val::Area(x) = v {
                        // Only the place matters. The area was noted as a value a moment ago; take that back unless it is used elsewhere.
                        self.place_only(f, x);
                        let d = self.shape(x);
                        let n = if t.name == "ROW" { d.0 } else { d.1 };
                        if ctx.array && n > 1.0 && matches!(t.name, "ROW" | "COLUMN") {
                            let m = self.cells_of(x);
                            let m = Many { least: m.used, blank: m.beyond, rows: if t.name == "ROW" { n } else { 1.0 }, cols: if t.name == "ROW" { 1.0 } else { n }, text: false, ..m };
                            let k = n / (d.0 * d.1);
                            let m = Many { rows: m.rows, cols: m.cols, ..m.scaled(k) };
                            self.each(self.tables.extra(Extra::Math).unwrap_or(P::Array as usize), m, ctx, Why::Array, func);
                            return Ok(Got { val: Val::List(m), moves, hash });
                        }
                    }
                }
                _ if inner.array && self.many(v) => {
                    let l = self.load(v, ctx, func);
                    lists.push(l);
                }
                _ => {
                    let _ = n;
                    self.single(v, ctx);
                }
            }
        }
        if t.name == "SEQUENCE" || t.name == "RANDARRAY" || t.name == "MUNIT" {
            let n = |i| Self::literal(f, args, i).map(|v: f64| v.max(1.0));
            let known = n(0).map(|r| r * n(1).unwrap_or(1.0));
            let m = known.map_or(Many::up_to(fixed(LAST_ROW as f64), LAST_ROW as f64, 1.0), Many::new);
            self.each(P::Array as usize, m, ctx, Why::Array, func);
            return Ok(Got { val: Val::List(m), moves, hash });
        }
        if t.roles.contains('a') && !lists.is_empty() {
            // Every list costs. The empty places behind the used part are counted for the longest list: whether the others cost as well is not known.
            let most = lists.iter().map(|l| self.n(l.beyond)).fold(0.0, f64::max);
            let mut seen = false;
            self.work(price, Part::Call, ONE, ONE, ctx, Why::Small, func);
            for l in &lists {
                self.work(price, Part::Cell, l.least, l.used, ctx, Why::Array, func);
                let longest = !seen && self.n(l.beyond) == most;
                seen |= longest;
                let l = if longest { *l } else { Many { blank: ZERO, ..*l } };
                self.empty(l, l.beyond, ctx, Why::Array, func);
            }
            // A list that is laid on its side: a column meets it as a row, and then every value meets every other one.
            if let ("TRANSPOSE", [l]) = (t.name, &lists[..]) {
                return Ok(Got { val: Val::List(Many { rows: l.cols, cols: l.rows, ..*l }), moves, hash });
            }
            if let ("MMULT", [a, b]) = (t.name, &lists[..]) {
                // Every row of the first table meets every column of the second one. Once was counted above.
                self.work(price, Part::Cell, ZERO, a.scaled((b.cols - 1.0).max(0.0)).used, ctx, Why::Array, func);
                let n = fixed(a.rows * b.cols);
                return Ok(Got { val: Val::List(Many { least: ONE, used: n, rows: a.rows, cols: b.cols, ..Many::SINGLE }), moves, hash });
            }
            if t.price == P::Array as usize && !matches!(t.name, "SUMPRODUCT" | "MDETERM") {
                // FILTER, TAKE, TRANSPOSE ...: the result is a list, at most as long as the first one
                let m = out.unwrap_or(Many::SINGLE);
                return Ok(Got { val: Val::List(Many { least: ONE, blank: ZERO, ..m }), moves, hash });
            }
            return Ok(Got { val: Val::One, moves, hash });
        }
        if t.lists && (t.roles.starts_with('k') || t.roles == "(k)") {
            self.work(price, Part::Call, ONE, ONE, ctx, Why::Small, func);
            return Ok(Got { val: self.list(out.unwrap_or(Many::SINGLE)), moves, hash });
        }
        if !lists.is_empty() {
            // A small function for every value of a list
            let m = self.together(&lists);
            self.work(price, Part::Call, m.used, m.used, ctx, Why::Array, func);
            self.empty(m, m.beyond, ctx, Why::Array, func);
            return Ok(Got { val: Val::List(Many { text: t.price == P::Text as usize, ..m.made() }), moves, hash });
        }
        let why = match t.price {
            c if c == P::Outside as usize => Why::Outside,
            c if c == P::Pivot as usize => Why::Pivot,
            _ => Why::Small,
        };
        self.work(price, Part::Call, ONE, ONE, ctx, why, func);
        Ok(Got { val: Val::One, moves, hash })
    }
    /// COUNTIF, SUMIFS and their family: lists that are compared with a condition.
    #[allow(clippy::too_many_arguments)]
    fn conditions(&mut self, f: &Formula, func: u32, got: &[(u8, Val, N)], grow: bool, ctx: &Ctx, array: bool) -> Val {
        let t = &self.tables.functions[func as usize];
        let mut times: Option<Many> = None;
        let mut kind = Kind::Equal;
        let mut star = 0.0f64;
        let mut lists = Vec::new();
        for (i, &(what, v, _)) in got.iter().enumerate() {
            if what != b'c' {
                continue;
            }
            lists.push(v);
            let Some(&(_, wanted, n)) = got.get(i + 1).filter(|g| g.0 == b'v') else { continue };
            kind = kind.max(condition(f, n));
            star = star.max(self.pattern(f, n, wanted));
            if array && self.many(wanted) {
                // A list of conditions: everything is done once for each of them.
                let l = self.load(wanted, ctx, func);
                times = Some(times.map_or(l, |t| self.together(&[t, l])));
            } else {
                self.single(wanted, ctx);
            }
        }
        let often = times.map_or(*ctx, |t| self.inside(ctx, t.often()));
        let numbers = t.name == "COUNTIF" && kind == Kind::Equal && matches!(lists.first(), Some(Val::Area(a)) if !self.texts(*a));
        let line = |s: &Self, k: Kind| s.tables.kind(func, k);
        let still = lists.iter().all(|v| matches!(v, Val::Area(a) if still(&self.plan.areas[*a as usize])));
        let plain = if kind == Kind::Pattern { P::Pattern } else { P::Compare } as usize;
        let running = line(self, Kind::Running).unwrap_or(plain);
        let exact = numbers.then(|| line(self, Kind::EqualNumber)).flatten().or_else(|| line(self, kind));
        // An index only exists for lists that stand still, and only in newer versions. The measured lines for "greater than" and for patterns
        // hold for every version.
        // Excel for the Mac read every cell when it was measured. Microsoft says that Excel for Windows keeps an index here, and nobody has measured that one:
        // then the line without an index is only the dear end. The time that is shown is always the measured one: Microsoft's own example (1,200 formulas over a
        // million cells, 20 seconds before and 8 seconds with the index) lies much nearer to it than to the cheap end.
        let no_index = |l: usize| self.tables.prices[l].row.hi <= 0.0;
        let (cheap, dear) = match (exact, self.compare_index) {
            _ if grow => (running, running),
            (Some(l), _) if kind != Kind::Equal => (l, l),
            (Some(l), _) if self.mac && still => (l, l),
            _ if !still => (running, running),
            // Without an index an old program reads every cell too. What was measured for that belongs between the borders.
            (Some(l), Some(false)) if no_index(l) => (if self.tables.prices[l].cell.lo < self.tables.prices[running].cell.lo { l } else { running }, running),
            (_, Some(false)) => (running, running),
            (Some(l), Some(true)) => (if no_index(l) { P::IndexCompare as usize } else { l }, l),
            (Some(l), None) => (if no_index(l) { P::IndexCompare as usize } else { l }, running),
            (None, v) => (P::IndexCompare as usize, if v == Some(true) { P::IndexCompare as usize } else { plain }),
        };
        let holds_all = |l: usize| l >= P::Last as usize; // measured lines hold the adding up already
        let measured = exact.filter(|l| kind == Kind::Equal && !grow && still && no_index(*l)).map(|l| l as u32);
        let exact = holds_all(cheap) && holds_all(dear);
        self.shown = measured;
        self.work(cheap, Part::Call, ONE, ZERO, &often, Why::Compare, func);
        self.work(dear, Part::Call, ZERO, ONE, &often, Why::Compare, func);
        for v in lists {
            self.shown = measured;
            self.asked(v, &often, func, Why::Compare, cheap, dear);
            self.shown = None;
            if !(kind == Kind::Pattern && exact) {
                // Texts that a formula has made: in the real program one such list needed nine times as long as typed texts of the same number, and nobody
                // knows yet why. So the dearest comparison that was measured, the one with a pattern, is its upper border.
                let made = if kind == Kind::Equal { self.made(v) } else { 0.0 };
                self.patterns(v, star.max(made), &often, func, Why::Compare);
            }
        }
        self.shown = None;
        for &(what, v, _) in got.iter().filter(|g| g.0 == b's') {
            debug_assert_eq!(what, b's');
            // SUMIF with two areas of different size is always calculated again.
            if let (Val::Area(x), Some(&(_, Val::Area(c), _))) = (v, got.iter().find(|g| g.0 == b'c')) {
                self.plan.perhaps_volatile |= t.sometimes && self.shape(x) != self.shape(c);
            }
            let most = match v {
                Val::Area(x) => Size { area: x, what: What::Filled, extra: 1.0 },
                Val::Place(m) => m.used,
                _ => continue,
            };
            if !exact {
                self.shown = measured.map(|_| NONE);
                self.work(P::Read as usize, Part::Cell, ZERO, most, &often, if matches!(v, Val::Place(_)) { Why::Place } else { Why::Compare }, func);
                self.shown = None;
            }
            self.reads(ZERO, Size { what: if most.area == NONE { most.what } else { What::Used }, ..most }, &often);
        }
        times.map_or(Val::One, |t| Val::List(t.made()))
    }
    /// The area `x` is used only for its place here.
    fn place_only(&mut self, f: &Formula, x: u32) {
        let a = self.plan.areas[x as usize];
        let uses = f.nodes.iter().filter(|n| matches!(n, Node::Area(b) if Area { a: near(b.a), b: near(b.b), ..*b } == a)).count();
        if uses <= 1 {
            self.plan.values[x as usize] = false;
        }
    }

    /// Can the search word hold `*` or `?`? Then the program may have to compare every cell, index or not: nobody has measured it, and no page says it.
    /// The answer is the part of the formulas of this column for which that is possible, at most.
    fn pattern(&self, f: &Formula, n: N, v: Val) -> f64 {
        if let Val::Area(a) = v {
            let a = &self.plan.areas[a as usize];
            let (b, sheets) = (
                block(a, self.here.1, self.here.2),
                match a.on {
                    Where::Here => self.here.0 as usize..self.here.0 as usize + 1,
                    Where::Sheet(s) => s as usize..s as usize + 1,
                    _ => return 1.0,
                },
            );
            let wild: u64 = sheets.filter_map(|s| self.grid.cells.get(s)).flat_map(|s| s.columns.iter().skip(b.c0 as usize - 1).take((b.c1 - b.c0 + 1) as usize)).map(|c| c.wild as u64).sum();
            if wild == 0 || still(a) || a.shape != Shape::Cell {
                return (wild > 0) as u8 as f64;
            }
            // Every formula has a key cell of its own.
            let mine = self.grid.cells.get(self.here.0 as usize).and_then(|s| s.columns.get(self.here.1 as usize - 1)).map_or(1, |c| c.formulas.max(1));
            return (wild as f64 / mine as f64).min(1.0);
        }
        match f.nodes[n as usize] {
            Node::Num(_) | Node::Bool(_) | Node::Error | Node::Missing => 0.0,
            Node::Text(w) => f.words[w as usize].iter().any(|c| matches!(c, b'*' | b'?')) as u8 as f64,
            Node::Area(a) => {
                let a = Area { a: near(a.a), b: near(a.b), ..a };
                self.plan.areas.iter().position(|x| *x == a).map_or(1.0, |i| self.pattern(f, n, Val::Area(i as u32)))
            }
            Node::Table(..) | Node::Word(..) | Node::Apply(..) | Node::Constant(_) | Node::Range(..) | Node::Union(..) | Node::Meet(..) | Node::Spill(_) => 1.0,
            Node::One(_, x) | Node::Single(x) => self.pattern(f, x, Val::One),
            Node::Two(b'&', x, y) => (self.pattern(f, x, Val::One) + self.pattern(f, y, Val::One)).min(1.0),
            Node::Two(..) => 0.0,
            Node::Call(w, first, count, on) => {
                let known = if on == Where::Here { self.tables.function(&f.words[w as usize]) } else { None };
                // CHAR(42) is a star. OFFSET and INDIRECT can take a text from anywhere.
                match known.map(|k| self.tables.functions[k].name) {
                    None | Some("CHAR" | "UNICHAR" | "OFFSET" | "INDIRECT" | "GETPIVOTDATA" | "WEBSERVICE" | "RTD" | "PY" | "CELL" | "INFO" | "FORMULATEXT" | "BASE64DECODE") => 1.0,
                    Some(_) => Self::args(f, first, count).iter().map(|a| self.pattern(f, *a, Val::One)).sum::<f64>().min(1.0),
                }
            }
        }
    }
    /// The dear case of a pattern: every cell of the list is compared with it. It is added to the upper border only.
    fn patterns(&mut self, v: Val, part: f64, ctx: &Ctx, func: u32, why: Why) {
        if part <= 0.0 {
            return;
        }
        let line = self.tables.kind(func, Kind::Pattern).unwrap_or(P::Pattern as usize);
        let most = match v {
            Val::Area(a) => Size { area: a, what: What::Filled, extra: part },
            Val::List(m) | Val::Place(m) => Size { extra: m.used.extra * part, ..m.used },
            _ => return,
        };
        self.work(line, Part::Cell, ZERO, most, ctx, why, func);
    }

    /// Looks through a list for one question: in the cheap case with one line of the price table, in the dear case with another.
    fn asked(&mut self, v: Val, ctx: &Ctx, func: u32, why: Why, cheap: usize, dear: usize) {
        let Val::Area(a) = v else {
            let (m, why) = match v {
                Val::List(m) => (m, why),
                Val::Place(m) => (Many { least: ZERO, ..m }, Why::Place),
                _ => return,
            };
            self.work(cheap, Part::Cell, m.least, ZERO, ctx, why, func);
            self.work(dear, Part::Cell, ZERO, m.used, ctx, why, func);
            self.empty(Many { blank: ZERO, ..m }, m.beyond, ctx, why, func);
            self.work(cheap, Part::Row, m.least, ZERO, ctx, why, func);
            self.work(dear, Part::Row, ZERO, m.used, ctx, why, func);
            if matches!(v, Val::Place(_)) {
                self.reads(ZERO, m.used, ctx);
            }
            return;
        };
        let s = |what| Size { area: a, what, extra: 1.0 };
        if let Where::Outside(_) = self.plan.areas[a as usize].on {
            self.work(P::Link as usize, Part::Cell, ONE, s(What::All), ctx, Why::Link, func);
            return;
        }
        // A search can end at the first cell; a condition is compared with every cell.
        let index = self.tables.prices[cheap].row.hi > 0.0;
        let least = if why == Why::Compare || cheap >= P::Last as usize { s(What::Filled) } else { s(What::Any) };
        self.work(cheap, Part::Cell, least, ZERO, ctx, why, func);
        self.work(dear, Part::Cell, ZERO, s(What::Filled), ctx, why, func);
        self.work(dear, Part::Blank, ZERO, s(What::UsedBlank), ctx, why, func);
        self.work(cheap, Part::Row, s(What::Filled), ZERO, ctx, why, func);
        self.work(dear, Part::Row, ZERO, s(What::Filled), ctx, why, func);
        self.reads(if index { ZERO } else { least }, s(What::Used), ctx);
    }
    /// An exact search in a list. Gives back the lines of the price table for an area.
    fn search(&mut self, v: Val, ctx: &Ctx, func: u32) -> Option<(usize, usize)> {
        if !matches!(v, Val::Area(_)) {
            // In a list that the formula has just made there is no index.
            let line = self.tables.extra(Extra::SearchInList).unwrap_or(P::Search as usize);
            self.work(line, Part::Call, ONE, ONE, ctx, Why::Search, func);
            self.asked(v, ctx, func, Why::Search, line, line);
        }
        let Val::Area(a) = v else { return None };
        let still = still(&self.plan.areas[a as usize]);
        let line = |s: &Self, k| s.tables.kind(func, k);
        let exact = (!self.texts(a)).then(|| line(self, Kind::ExactNumber)).flatten().or_else(|| line(self, Kind::Exact)).filter(|_| still);
        let plain = P::Search as usize;
        let (cheap, dear) = match (exact, self.search_index) {
            (_, Some(false)) => (plain, plain),
            (Some(l), Some(true)) => (l, l),
            (Some(l), None) => (l, plain),
            (None, v) if still => (P::IndexSearch as usize, if v == Some(true) { P::IndexSearch as usize } else { plain }),
            _ => (plain, plain),
        };
        self.work(cheap, Part::Call, ONE, ZERO, ctx, Why::Search, func);
        self.work(dear, Part::Call, ZERO, ONE, ctx, Why::Search, func);
        self.asked(v, ctx, func, Why::Search, cheap, dear);
        Some((cheap, dear))
    }
    fn nearest(&mut self, v: Val, ctx: &Ctx, func: u32) {
        let n = match v {
            Val::Area(a) => Size { area: a, what: What::Used, extra: 1.0 },
            Val::List(m) | Val::Place(m) => m.used,
            _ => ONE,
        };
        let steps = halvings(self.n(n));
        match self.tables.kind(func, Kind::Sorted) {
            Some(line) => self.work(line, Part::Call, ONE, ONE, ctx, Why::Nearest, func),
            None => self.work(P::Step as usize, Part::Call, ONE, fixed(steps + 1.0), ctx, Why::Nearest, func),
        }
        if self.tables.kind(func, Kind::Sorted).is_none() {
            self.work(P::Function as usize, Part::Call, ONE, ONE, ctx, Why::Small, func);
        }
        self.reads(ONE, fixed(steps + 1.0), ctx);
    }
    /// The first column (or row) of a table.
    fn edge(&mut self, v: Val, column: bool) -> Val {
        let a = match v {
            Val::Area(a) => a,
            Val::Place(m) if column => return Val::Place(Many { cols: 1.0, ..m.scaled(1.0 / m.cols.max(1.0)) }),
            Val::Place(m) => return Val::Place(Many { rows: 1.0, ..m.scaled(1.0 / m.rows.max(1.0)) }),
            _ => return v,
        };
        let mut x = self.plan.areas[a as usize];
        if column {
            (x.b.c, x.b.c_fix) = (x.a.c, x.a.c_fix)
        } else {
            (x.b.r, x.b.r_fix) = (x.a.r, x.a.r_fix)
        }
        if x.shape == Shape::Rows && column || x.shape == Shape::Cols && !column {
            x.shape = Shape::Area;
        }
        if x.a == x.b {
            x.shape = Shape::Cell;
        }
        Val::Area(self.area(x, true))
    }

    // The loops go over the places of the arguments: `arg!`, `lit` and `has` all take the place.
    #[allow(clippy::too_many_arguments, clippy::needless_range_loop)]
    fn special(&mut self, f: &Rc<Formula>, func: u32, name: &'static str, first: u32, count: u32, ctx: &Ctx, list: &mut (u32, u64)) -> Result<Got, ()> {
        let args = Self::args(f, first, count);
        let lit = |i: usize| Self::literal(f, args, i);
        let has = |i: usize| i < args.len() && !matches!(f.nodes[args[i] as usize], Node::Missing);
        let mut hash = 20u64;
        let mut moves = false;
        let (price, own) = (self.tables.functions[func as usize].price, self.tables.functions[func as usize].own);
        macro_rules! arg {
            ($i:expr, $ctx:expr) => {{
                let g = self.node(f, args[$i], $ctx)?;
                hash = mix(hash, g.hash);
                moves |= g.moves;
                g
            }};
        }
        match name {
            "VLOOKUP" | "HLOOKUP" | "MATCH" | "XLOOKUP" | "XMATCH" | "LOOKUP" => {
                if args.len() < 2 {
                    return self.stranger(name.as_bytes(), f, first, count, ctx);
                }
                let inner = Ctx { array: ctx.array || name == "LOOKUP", ..*ctx };
                let key = arg!(0, &inner);
                let keys = if inner.array && self.many(key.val) { Some(self.load(key.val, ctx, func)) } else { None };
                if keys.is_none() {
                    self.single(key.val, ctx);
                }
                let each = keys.map_or(*ctx, |k| self.inside(ctx, k.often()));
                let wide = Ctx { array: true, ..*ctx };
                let table = arg!(1, &wide);
                for i in 2..args.len() {
                    if name == "XLOOKUP" && i == 3 {
                        let g = arg!(3, &Ctx { maybe: true, ..*ctx });
                        self.single(g.val, &Ctx { maybe: true, ..*ctx });
                        continue;
                    }
                    let g = arg!(i, &wide);
                    if !matches!(name, "XLOOKUP" | "LOOKUP") || i > 3 {
                        self.single(g.val, ctx);
                    }
                }
                let column = match name {
                    "VLOOKUP" => self.edge(table.val, true),
                    "HLOOKUP" => self.edge(table.val, false),
                    _ => table.val,
                };
                if let Val::Area(a) = column {
                    *list = (a, key.hash);
                }
                // The formula hangs on the whole table, not only on its first column: a table that holds the formula itself is a circle.
                if let (Val::Area(a), "VLOOKUP" | "HLOOKUP", false) = (table.val, name, ctx.maybe) {
                    self.plan.taken[a as usize] = true;
                }
                // Which way is the list searched? 0 exact, 1 nearest, anything else: known only during the calculation
                let mode = match name {
                    "VLOOKUP" | "HLOOKUP" => {
                        if args.len() < 4 {
                            Some(1.0)
                        } else {
                            lit(3)
                        }
                    }
                    "MATCH" => {
                        if args.len() < 3 {
                            Some(1.0)
                        } else {
                            lit(2)
                        }
                    }
                    "LOOKUP" => Some(1.0),
                    _ => {
                        let at = if name == "XLOOKUP" { 5 } else { 3 };
                        if !has(at) {
                            Some(0.0)
                        } else {
                            lit(at).map(|v| if v.abs() == 2.0 { 1.0 } else { 0.0 })
                        }
                    }
                };
                match (mode, column) {
                    (Some(_), Val::List(m)) if name == "LOOKUP" => {
                        // LOOKUP(2,1/(list=value),list): the halving is quick, but the whole list is handed over first.
                        if own {
                            self.each(price, m, &each, Why::Array, func);
                        } else {
                            self.nearest(column, &each, func);
                            self.work(P::Array as usize, Part::Cell, ZERO, m.used, &each, Why::Array, func);
                        }
                    }
                    (Some(0.0), _) => {
                        let measured = self.tables.kind(func, Kind::Pattern).filter(|_| condition(f, args[0]) == Kind::Pattern);
                        let lines = match (measured, column) {
                            // The word surely is a pattern, and its price was measured. It can fit in the first cell or nowhere.
                            (Some(line), Val::Area(a)) => {
                                let s = |what| Size { area: a, what, extra: 1.0 };
                                self.work(line, Part::Call, ONE, ONE, &each, Why::Search, func);
                                self.work(line, Part::Cell, s(What::Any), s(What::Filled), &each, Why::Search, func);
                                self.work(line, Part::Row, s(What::Filled), s(What::Filled), &each, Why::Search, func);
                                self.reads(s(What::Any), s(What::Used), &each);
                                None
                            }
                            _ => self.search(column, &each, func),
                        };
                        // XLOOKUP and XMATCH only read * and ? as a pattern when their match mode says 2.
                        let mode = match name {
                            "XLOOKUP" => Some(4),
                            "XMATCH" => Some(2),
                            _ => None,
                        };
                        if measured.is_none() && mode.is_none_or(|i| has(i) && !matches!(lit(i), Some(v) if v != 2.0)) {
                            let star = self.pattern(f, args[0], key.val);
                            self.patterns(column, star, &each, func, Why::Search);
                        }
                        // From the first cell on, without patterns, and in one column: then the values say exactly how far it goes.
                        let plain = match name {
                            "XLOOKUP" => (!has(4) || lit(4) == Some(0.0)) && (!has(5) || lit(5) == Some(1.0)),
                            "XMATCH" => (!has(2) || lit(2) == Some(0.0)) && (!has(3) || lit(3) == Some(1.0)),
                            "HLOOKUP" => false,
                            _ => true,
                        };
                        if let (Some((cheap, dear)), Val::Area(a), true) = (lines, column, plain && each.times == ONCE) {
                            if self.shape(a).1 == 1.0 {
                                let key = self.cell(key.val);
                                self.ask(Asked::Search { list: a, key, cheap: cheap as u32, dear: dear as u32, maybe: each.maybe });
                            }
                        }
                    }
                    (Some(_), _) => self.nearest(column, &each, func),
                    (None, _) => {
                        self.search(column, &Ctx { maybe: true, ..each }, func);
                        let star = self.pattern(f, args[0], key.val);
                        self.patterns(column, star, &Ctx { maybe: true, ..each }, func, Why::Search);
                        self.nearest(column, &Ctx { maybe: true, ..each }, func);
                    }
                }
                if !matches!(name, "MATCH" | "XMATCH") {
                    // The answer itself: one cell, or one for each column of the result.
                    self.work(P::Value as usize, Part::Call, ZERO, ONE, &each, Why::Small, func);
                    self.reads(ZERO, ONE, &each);
                }
                let val = keys.map_or(Val::One, |m| Val::List(m.made()));
                Ok(Got { val, moves, hash })
            }
            "INDEX" => {
                let wide = Ctx { array: true, ..*ctx };
                let base = arg!(0, &wide);
                let mut sizes = Vec::new();
                for i in 1..args.len() {
                    let g = arg!(i, ctx);
                    if ctx.array && matches!(g.val, Val::List(..)) {
                        sizes.push(self.load(g.val, ctx, func));
                    } else {
                        self.single(g.val, ctx);
                    }
                }
                self.work(price, Part::Call, ONE, ONE, ctx, Why::Small, func);
                if !sizes.is_empty() {
                    return Ok(Got { val: Val::List(self.together(&sizes).made()), moves, hash });
                }
                let zero = |i: usize| i < args.len() && lit(i) == Some(0.0);
                let val = match base.val {
                    // INDEX(area,0,3): the whole column
                    Val::Area(a) if zero(1) && args.len() > 2 => {
                        let d = self.shape(a);
                        Val::Place(Many::up_to(Size { area: a, what: What::Used, extra: 1.0 / d.1.max(1.0) }, d.0, 1.0))
                    }
                    Val::Area(a) => {
                        // INDEX(F:F,ROW()): the cell is known, it only is written in a strange way.
                        let (area, d) = (self.plan.areas[a as usize], self.shape(a));
                        let (row, col) = match args.len() {
                            2 if d.1 == 1.0 => (self.follows(f, args[1]), Some((0.0, 1.0))),
                            2 if d.0 == 1.0 => (Some((0.0, 1.0)), self.follows(f, args[1])),
                            3 => (self.follows(f, args[1]), self.follows(f, args[2])),
                            _ => (None, None),
                        };
                        self.plan.picked[a as usize] = true;
                        match (row, col) {
                            (Some(r), Some((0.0, c))) if c >= 1.0 && c <= d.1 && matches!(area.on, Where::Here | Where::Sheet(_)) => {
                                let e = Self::moved(area.a, (r.0, r.1 - 1.0)).map(|e| near(End { c: e.c + c as i32 - 1, ..e }));
                                let cell = e.map(|e| Area { on: area.on, a: e, b: e, shape: Shape::Cell });
                                let inside = |x: &Area| {
                                    let (x, y) = (block(x, self.here.1, self.here.2), block(&area, self.here.1, self.here.2));
                                    x.r0 >= y.r0 && x.r0 <= y.r1
                                };
                                match cell.filter(|x| self.inside_sheet(x) && inside(x)) {
                                    Some(x) => {
                                        moves |= !still(&x);
                                        let x = self.area(x, true);
                                        self.plan.taken[a as usize] |= self.plan.areas[x as usize] == area;
                                        Val::Area(x)
                                    }
                                    None => Val::Pick(a),
                                }
                            }
                            _ => Val::Pick(a),
                        }
                    }
                    Val::Place(m) => Val::Place(m),
                    _ => Val::One,
                };
                Ok(Got { val, moves, hash })
            }
            "IF" | "IFS" | "SWITCH" | "CHOOSE" | "IFERROR" | "IFNA" => {
                if args.is_empty() {
                    return Ok(Got { val: Val::One, moves, hash });
                }
                let maybe = Ctx { maybe: true, ..*ctx };
                let head = arg!(0, ctx);
                let many = ctx.array && self.many(head.val);
                let passes = matches!(name, "IFERROR" | "IFNA");
                let mut sizes = Vec::new();
                if many {
                    sizes.push(self.load(head.val, ctx, func));
                } else if !passes {
                    self.single(head.val, ctx);
                }
                let mut best = if passes { head.val } else { Val::One };
                for i in 1..args.len() {
                    // For a whole list every branch is calculated; for one value only the branch that is taken.
                    let condition = match name {
                        "IFS" => i % 2 == 0,
                        "SWITCH" => i % 2 == 1 && i + 1 < args.len(),
                        _ => false,
                    };
                    let c = if many { *ctx } else { maybe };
                    let g = arg!(i, &c);
                    if many {
                        if !passes || self.many(g.val) {
                            let l = self.load(g.val, ctx, func);
                            sizes.push(l);
                        }
                    } else if condition || !self.many(g.val) {
                        self.single(g.val, &c);
                    } else {
                        let size = |s: &Self, v: Val| match v {
                            Val::Area(a) => {
                                let d = s.shape(a);
                                Many::up_to(Size { area: a, what: What::Used, extra: 1.0 }, d.0, d.1)
                            }
                            Val::Place(m) | Val::List(m) => m,
                            _ => Many::SINGLE,
                        };
                        let (new, old) = (size(self, g.val), size(self, best));
                        best = Val::Place(Many { least: ONE, ..if self.n(new.used) >= self.n(old.used) { new } else { old } });
                    }
                }
                if many {
                    let m = self.together(&sizes);
                    let line = if passes { None } else { self.tables.extra(Extra::Branch) };
                    self.each(line.unwrap_or(P::Array as usize), m, ctx, Why::Array, func);
                    return Ok(Got { val: Val::List(m.made()), moves, hash });
                }
                self.work(price, Part::Call, ONE, ONE, ctx, Why::Small, func);
                Ok(Got { val: best, moves, hash })
            }
            "SUBTOTAL" | "AGGREGATE" => {
                let skip = if name == "SUBTOTAL" { 1 } else { 2 };
                let sorts = name == "AGGREGATE" && lit(0).is_none_or(|v| v >= 12.0);
                for i in 0..args.len() {
                    let g = arg!(i, &Ctx { array: ctx.array || sorts, ..*ctx });
                    if i < skip || (sorts && i > 2) {
                        self.single(g.val, ctx);
                    } else {
                        self.read_all(g.val, price, ctx, if sorts { Why::Sort } else { Why::Read }, func);
                        if sorts {
                            let hi = match g.val {
                                Val::Area(a) => Size { area: a, what: What::Filled, extra: 1.0 },
                                Val::List(m) | Val::Place(m) => m.used,
                                _ => ONE,
                            };
                            self.work(P::Sort as usize, Part::Cell, hi, hi, ctx, Why::Sort, func);
                            if let Some(t) = self.plan.terms.last_mut() {
                                t.log = true;
                            }
                        }
                    }
                }
                self.work(price, Part::Call, ONE, ONE, ctx, Why::Small, func);
                Ok(Got { val: Val::One, moves, hash })
            }
            "OFFSET" => {
                if args.len() < 3 {
                    return self.stranger(name.as_bytes(), f, first, count, ctx);
                }
                let base = arg!(0, ctx);
                for i in 1..args.len() {
                    let g = arg!(i, ctx);
                    self.single(g.val, ctx);
                }
                self.work(price, Part::Call, ONE, ONE, ctx, Why::Small, func);
                let Val::Area(a) = base.val else {
                    self.plan.blind = true;
                    return Ok(Got { val: Val::Place(self.anywhere()), moves, hash });
                };
                self.place_only(f, a);
                let (area, d) = (self.plan.areas[a as usize], self.shape(a));
                let line = |s: &Self, i: usize| s.follows(f, args[i]);
                let size = |s: &Self, i: usize, old: f64| if has(i) { line(s, i) } else { Some((0.0, old)) };
                let (down, right, high, wide) = (line(self, 1), line(self, 2), size(self, 3, d.0), size(self, 4, d.1));
                if let (Some(down), Some((0.0, right)), Some(high), Some((0.0, wide))) = (down, right, high, wide) {
                    // Everything stands in the formula: this is a normal reference that is only written in a strange way.
                    // `OFFSET($F$2,0,0,ROW()-1)` grows from row to row like `$F$2:F2`.
                    let top = Self::moved(area.a, down).map(|e| End { c: e.c + right as i32, ..e });
                    let bottom = top.and_then(|t| Self::moved(t, (high.0, high.1 - 1.0))).map(|e| End { c: e.c + wide as i32 - 1, ..e });
                    if let (Some(x), Some(y)) = (top, bottom) {
                        let one = high == (0.0, 1.0) && wide == 1.0;
                        let made = Area { on: area.on, a: near(x), b: near(y), shape: if one { Shape::Cell } else { Shape::Area } };
                        if wide >= 1.0 && high.0 * self.here.2 as f64 + high.1 >= 1.0 && self.inside_sheet(&made) {
                            let p = self.placed(made)?;
                            return Ok(Got { val: p.val, moves: moves || p.moves, hash });
                        }
                    }
                }
                self.plan.blind = true;
                // Only the size may be known. Without it: at most down to the end of the used range.
                let limit = |s: &Self, i: usize, old: f64| if has(i) { s.between(f, args[i]).map(|v| v.0.abs().max(v.1.abs()).max(1.0)) } else { Some(old) };
                let m = match (limit(self, 3, d.0), limit(self, 4, d.1)) {
                    (Some(h), Some(w)) => Many::up_to(fixed(h * w), h, w),
                    (None, Some(w)) => {
                        let s = match area.on {
                            Where::Sheet(s) => s,
                            _ => self.here.0,
                        };
                        let h = self.grid.used.get(s as usize).map_or(1.0, |u| u.1.max(1) as f64);
                        Many::up_to(fixed(h * w), h, w)
                    }
                    _ => self.anywhere(),
                };
                Ok(Got { val: Val::Place(m), moves, hash })
            }
            "INDIRECT" => {
                if args.is_empty() {
                    return Ok(Got { val: Val::One, moves, hash });
                }
                for i in 0..args.len() {
                    let g = arg!(i, ctx);
                    self.single(g.val, ctx);
                }
                self.work(price, Part::Call, ONE, ONE, ctx, Why::Small, func);
                // The text decides. A plain text is a normal reference in quotes; a text with parts from cells can still tell the size.
                let to = if args.len() == 1 { self.pointed(f, args[0]) } else { Pointed::Nothing };
                if let Pointed::Area(a) = to {
                    let p = self.placed(a)?;
                    return Ok(Got { val: p.val, moves, hash });
                }
                self.plan.blind = true;
                let m = if let Pointed::Size(r, c) = to { Many { text: true, ..Many::up_to(fixed(r * c), r, c) } } else { self.anywhere() };
                Ok(Got { val: Val::Place(m), moves, hash })
            }
            "SINGLE" => {
                if !args.is_empty() {
                    let g = self.node(f, args[0], &Ctx { array: false, ..*ctx })?;
                    hash = mix(hash, g.hash);
                    self.single(g.val, ctx);
                }
                Ok(Got { val: Val::One, moves: true, hash })
            }
            "ANCHORARRAY" => {
                if args.is_empty() {
                    return Ok(Got { val: Val::One, moves, hash });
                }
                let g = arg!(0, ctx);
                self.spilled(Got { hash, moves, ..g })
            }
            "LET" => {
                let depth = self.env.len();
                let mut i = 0;
                let mut last = Got { val: Val::One, moves: false, hash: 0 };
                while i < args.len() {
                    if i + 1 == args.len() {
                        last = arg!(i, ctx);
                        break;
                    }
                    let name = match f.nodes[args[i] as usize] {
                        Node::Word(w, _) => String::from_utf8_lossy(&f.words[w as usize]).to_lowercase(),
                        _ => String::new(),
                    };
                    let g = arg!(i + 1, ctx);
                    let name = name.strip_prefix("_xlpm.").unwrap_or(&name).into();
                    self.env.push((name, g.val, g.moves));
                    i += 2;
                }
                self.env.truncate(depth);
                Ok(Got { val: last.val, moves, hash })
            }
            "LAMBDA" => {
                self.fns.push((f.clone(), first, count));
                Ok(Got { val: Val::Fn(self.fns.len() as u32 - 1), moves: false, hash: mix(hash, first as u64) })
            }
            "MAP" | "REDUCE" | "SCAN" | "BYROW" | "BYCOL" | "MAKEARRAY" => {
                let Some(&last) = args.last() else { return Ok(Got { val: Val::One, moves, hash }) };
                let mut sizes = Vec::new();
                let start = matches!(name, "REDUCE" | "SCAN") as usize;
                for i in 0..args.len() - 1 {
                    let g = arg!(i, &Ctx { array: true, ..*ctx });
                    if i < start || name == "MAKEARRAY" {
                        self.single(g.val, ctx);
                    } else {
                        sizes.push(self.load(g.val, ctx, func));
                    }
                }
                let m = if name == "MAKEARRAY" {
                    lit(0).zip(lit(1)).map_or(Many::up_to(fixed(LAST_ROW as f64), LAST_ROW as f64, 1.0), |(a, b)| Many::new((a * b).max(1.0)))
                } else {
                    self.together(&sizes)
                };
                // BYROW calls the function once for each row, with a whole row in its hand.
                let (often, slice) = match name {
                    "BYROW" => (Many { cols: 1.0, ..m.scaled(1.0 / m.cols.max(1.0)) }, m.cols),
                    "BYCOL" => (Many { rows: 1.0, ..m.scaled(1.0 / m.rows.max(1.0)) }, m.rows),
                    _ => (m, 1.0),
                };
                // Also for the empty cells of whole columns the function is called.
                let all = Size { extra: often.rows * often.cols, ..ONE };
                let calls = if often.beyond.extra == 0.0 || self.n(often.beyond) == 0.0 { often.used } else { all };
                let inner = Ctx { array: true, ..self.inside(ctx, (often.least, calls)) };
                self.work(P::Function as usize, Part::Call, often.least, calls, ctx, Why::Array, func);
                let given = if slice > 1.0 { Val::List(Many { cols: slice, rows: 1.0, ..Many::new(slice) }) } else { Val::One };
                let l = self.node(f, last, ctx)?;
                hash = mix(hash, l.hash);
                if let Val::Fn(k) = l.val {
                    let (lf, first, count) = self.fns[k as usize].clone();
                    let depth = self.env.len();
                    let names = Self::args(&lf, first, count);
                    for &p in &names[..names.len().saturating_sub(1)] {
                        if let Node::Word(w, _) = lf.nodes[p as usize] {
                            let key = String::from_utf8_lossy(&lf.words[w as usize]).to_lowercase();
                            let v = if self.env.len() == depth && start == 1 { Val::One } else { given };
                            self.env.push((key.strip_prefix("_xlpm.").unwrap_or(&key).into(), v, true));
                        }
                    }
                    if let Some(&body) = names.last() {
                        let g = self.node(&lf, body, &inner)?;
                        hash = mix(hash, g.hash);
                    }
                    self.env.truncate(depth);
                } else {
                    // A function by its bare name: BYROW(area,SUM)
                    self.work(P::Read as usize, Part::Cell, fixed(slice), fixed(slice), &inner, Why::Array, func);
                }
                let val = if name == "REDUCE" { Val::One } else { Val::List(often.made()) };
                Ok(Got { val, moves, hash })
            }
            "GROUPBY" | "PIVOTBY" => {
                let mut sizes = Vec::new();
                for i in 0..args.len() {
                    let g = arg!(i, &Ctx { array: true, ..*ctx });
                    if matches!(g.val, Val::Fn(_)) || !has(i) {
                        continue;
                    }
                    sizes.push(self.load(g.val, ctx, func));
                }
                let m = self.together(&sizes);
                self.work(P::Sort as usize, Part::Cell, m.least, m.used, ctx, Why::Sort, func);
                if let Some(t) = self.plan.terms.last_mut() {
                    t.log = true;
                }
                self.empty(m, m.beyond, ctx, Why::Sort, func);
                Ok(Got { val: Val::List(Many { least: ONE, blank: ZERO, ..m }), moves, hash })
            }
            _ => self.stranger(name.as_bytes(), f, first, count, ctx),
        }
    }

    /// Builds the text of `INDIRECT` with 1 for every number, and with the sign `UNSEEN` for every part that comes out of a cell and can be anything.
    fn sample(&self, f: &Formula, n: N, out: &mut Vec<u8>) {
        match f.nodes[n as usize] {
            Node::Text(w) => out.extend_from_slice(&f.words[w as usize]),
            Node::Num(_) => out.push(b'1'),
            Node::Two(b'&', a, b) => {
                self.sample(f, a, out);
                self.sample(f, b, out);
            }
            Node::Two(b'+' | b'-' | b'*', a, b) => {
                let mut quiet = Vec::new();
                self.sample(f, a, &mut quiet);
                self.sample(f, b, &mut quiet);
                out.push(if quiet.contains(&UNSEEN) { UNSEEN } else { b'1' });
            }
            Node::Call(w, ..) => {
                let t = self.tables.function(&f.words[w as usize]).map(|k| self.tables.functions[k].name);
                out.push(if matches!(t, Some("ROW" | "COLUMN" | "ROWS" | "COLUMNS" | "INT" | "ROUND" | "MATCH" | "YEAR" | "MONTH" | "DAY" | "MOD")) { b'1' } else { UNSEEN });
            }
            _ => out.push(UNSEEN),
        }
    }
    /// What the text of `INDIRECT` points to, as far as the formula itself tells it.
    fn pointed(&self, f: &Formula, n: N) -> Pointed {
        let mut t = Vec::new();
        self.sample(f, n, &mut t);
        let mut unseen = false;
        if t.contains(&UNSEEN) {
            // `"'"&C2&"'!$A$2:$B$2001"`: only the sheet is not known, the size is.
            let Some(end) = t.iter().rposition(|c| *c == b'!') else { return Pointed::Nothing };
            t.drain(..=end);
            if t.contains(&UNSEEN) {
                return Pointed::Nothing;
            }
            unseen = true;
        }
        let mut g = Formula::default();
        let Ok(root) = parse(&t, 1, 1, self.book, &mut g) else { return Pointed::Nothing };
        match g.nodes[root as usize] {
            Node::Area(a) => {
                let e = |x: End| End { c: if x.c_fix { x.c } else { x.c + 1 }, r: if x.r_fix { x.r } else { x.r + 1 }, c_fix: true, r_fix: true };
                let a = Area { a: e(a.a), b: e(a.b), ..a };
                if matches!(f.nodes[n as usize], Node::Text(_)) {
                    return Pointed::Area(a);
                }
                let b = block(&a, 1, 1);
                // With numbers in the text the size is only certain for one cell, or when they are in the name of the sheet.
                match (a.shape, unseen) {
                    (Shape::Cell, _) => Pointed::Size(1.0, 1.0),
                    (Shape::Area, true) => Pointed::Size((b.r1 - b.r0 + 1) as f64, (b.c1 - b.c0 + 1) as f64),
                    _ => Pointed::Nothing,
                }
            }
            _ => Pointed::Nothing,
        }
    }

    fn apply(&mut self, k: u32, f: &Rc<Formula>, first: u32, count: u32, ctx: &Ctx, hash: u64) -> Result<Got, ()> {
        let (lf, lfirst, lcount) = self.fns[k as usize].clone();
        let mut given = Vec::new();
        let mut h = mix(21, hash);
        let mut moves = false;
        for &a in Self::args(f, first, count) {
            let g = self.node(f, a, ctx)?;
            h = mix(h, g.hash);
            moves |= g.moves;
            given.push((g.val, g.moves));
        }
        let depth = self.env.len();
        let names = Self::args(&lf, lfirst, lcount);
        for (i, &p) in names[..names.len().saturating_sub(1)].iter().enumerate() {
            if let Node::Word(w, _) = lf.nodes[p as usize] {
                let key = String::from_utf8_lossy(&lf.words[w as usize]).to_lowercase();
                let (v, m) = given.get(i).copied().unwrap_or((Val::One, false));
                self.env.push((key.strip_prefix("_xlpm.").unwrap_or(&key).into(), v, m));
            }
        }
        self.deep += 3;
        let r = match names.last() {
            Some(&body) => self.node(&lf, body, ctx),
            None => Ok(Got { val: Val::One, moves: false, hash: 0 }),
        };
        self.deep -= 3;
        self.env.truncate(depth);
        let g = r?;
        Ok(Got { val: g.val, moves: moves || g.moves, hash: mix(h, g.hash) })
    }
}

/// Stands in a text for a part that comes out of a cell. No reference can hold this sign.
const UNSEEN: u8 = 1;
enum Pointed {
    /// The text is complete: this area.
    Area(Area),
    /// Rows and columns, somewhere.
    Size(f64, f64),
    Nothing,
}

/// What a condition of COUNTIF, SUMIFS and so on asks for, as far as the formula itself tells it.
fn condition(f: &Formula, n: N) -> Kind {
    fn texts<'f>(f: &'f Formula, n: N, out: &mut Vec<&'f [u8]>) {
        match f.nodes[n as usize] {
            Node::Text(w) => out.push(&f.words[w as usize]),
            Node::Two(b'&', a, b) => {
                texts(f, a, out);
                texts(f, b, out);
            }
            _ => {}
        }
    }
    let mut all = Vec::new();
    texts(f, n, &mut all);
    if all.iter().any(|t| t.iter().enumerate().any(|(i, c)| matches!(c, b'*' | b'?') && (i == 0 || t[i - 1] != b'~'))) {
        return Kind::Pattern;
    }
    let mut first = n;
    while let Node::Two(b'&', a, _) = f.nodes[first as usize] {
        first = a;
    }
    match f.nodes[first as usize] {
        Node::Text(w) if matches!(f.words[w as usize].first(), Some(b'<' | b'>')) => Kind::Greater,
        _ => Kind::Equal,
    }
}

// ---- what it costs

/// Where the formulas stand that share a plan.
#[derive(Clone, Copy, Debug)]
pub struct At {
    pub sheet: u16,
    pub col: u32,
    pub a: u32,
    pub b: u32,
}

impl Term {
    /// The line of the price table that it uses.
    pub fn line(&self) -> usize {
        self.price as usize
    }
    /// The line on which the time that is shown rests.
    pub fn shown(&self) -> usize {
        if self.shown == NONE {
            self.price as usize
        } else {
            self.shown as usize
        }
    }
}
impl Plan {
    fn many(&self, g: &Grid, s: Size, at: At, r: u32) -> f64 {
        if s.area == NONE || s.extra == 0.0 {
            s.extra
        } else {
            s.extra * g.at(&self.areas[s.area as usize], s.what, at.sheet, at.col, r)
        }
    }
    fn moving(&self, s: Size) -> bool {
        s.area != NONE && s.extra != 0.0 && s.what != What::One && !still(&self.areas[s.area as usize])
    }
    /// The product of up to three sizes for all rows together. Exact when at most one of them changes with the row;
    /// otherwise a border: `up` says on which side.
    fn product(&self, g: &Grid, at: At, parts: [Size; 3], log: bool, up: bool) -> f64 {
        if parts.iter().any(|p| p.extra == 0.0) {
            return 0.0;
        }
        let row = |r: u32| {
            let n: [f64; 3] = [self.many(g, parts[0], at, r), self.many(g, parts[1], at, r), self.many(g, parts[2], at, r)];
            n[0] * n[1] * n[2] * if log { halvings(n[0]) } else { 1.0 }
        };
        let rows = (at.b - at.a + 1) as f64;
        let moving = parts.iter().filter(|p| self.moving(**p)).count();
        if moving == 0 {
            return rows * row(at.b);
        }
        if moving == 1 && !log {
            let mut out = 1.0;
            for p in parts {
                out *= if self.moving(p) { p.extra * g.run(&self.areas[p.area as usize], p.what, at.sheet, at.col, at.a, at.b) } else { self.many(g, p, at, at.b) };
            }
            return out;
        }
        if at.b - at.a < 256 {
            return (at.a..=at.b).map(row).sum();
        }
        // An area that grows gets larger from row to row. So the first and the last row of a piece are its borders.
        let grows_only = parts.iter().all(|p| !self.moving(*p) || grows(&self.areas[p.area as usize]));
        let step = (at.b - at.a + 1).div_ceil(128);
        let mut sum = 0.0;
        let mut a = at.a;
        while a <= at.b {
            let b = (a + step - 1).min(at.b);
            let (x, y) = (row(a), row(b));
            let n = (b - a + 1) as f64;
            sum += n * match (grows_only, up) {
                (true, true) => x.max(y),
                (true, false) => x.min(y),
                (false, true) => {
                    let all = parts.map(|p| if self.moving(p) { p.extra * g.at(&self.areas[p.area as usize], What::All, at.sheet, at.col, b) } else { self.many(g, p, at, b) });
                    all[0] * all[1] * all[2] * if log { halvings(all[0]) } else { 1.0 }
                }
                (false, false) => 0.0,
            };
            a = b + 1;
        }
        sum
    }
    fn price(&self, t: &Term, tables: &Tables) -> Cost {
        tables.prices[t.price as usize].part(t.part)
    }
    /// The cost of one piece of work for all rows together, in nanoseconds on one core of the yardstick. What is done once is counted once.
    pub fn cost(&self, t: &Term, g: &Grid, tables: &Tables, at: At) -> Cost {
        let p = self.price(t, tables);
        let at = if t.once { At { a: at.b, ..at } } else { at };
        let part = |price: f64, s: Size, k: usize| {
            if price == 0.0 || s.extra == 0.0 {
                return 0.0;
            }
            if t.once {
                return price * self.many(g, s, at, at.b);
            }
            let l = &self.loops[t.times as usize];
            let times = |i: usize| if k == 0 { l[i].0 } else { l[i].1 };
            price * self.product(g, at, [s, times(0), times(1)], t.log, k == 1)
        };
        let c = Cost::new(part(p.lo, t.lo, 0), part(p.hi, t.hi, 1));
        if t.shown == t.price {
            return c;
        }
        let s = if t.shown == NONE { Cost::default() } else { tables.prices[t.shown as usize].part(t.part) };
        Cost { above: part(s.lo, t.lo, 0) - c.lo, below: c.hi - part(s.hi, t.hi, 1), ..c }
    }
    /// Several pieces of work together, without those that are done once.
    pub fn costs(&self, range: (u32, u32), g: &Grid, tables: &Tables, at: At) -> Cost {
        let mut c = Cost::default();
        for t in self.terms[range.0 as usize..range.1 as usize].iter().filter(|t| !t.once) {
            c += self.cost(t, g, tables, at);
        }
        c
    }
    /// A number for finding plans that are equal. Two different plans may have the same one: then they are compared.
    pub fn digest(&self) -> u64 {
        let size = |h, s: &Size| mix(mix(h, (s.area as u64) << 8 | s.what as u64), s.extra.to_bits());
        let mut h = mix(self.functions.len() as u64, self.strangers.len() as u64);
        for a in &self.areas {
            for x in [a.a.c, a.a.r, a.b.c, a.b.r] {
                h = mix(h, x as u32 as u64);
            }
        }
        for t in &self.terms {
            h = size(size(mix(h, (t.price as u64) << 32 | t.func as u64), &t.lo), &t.hi);
        }
        self.calls.iter().fold(h, |h, c| mix(h, c.wanted))
    }
    /// The list for which an index is made.
    pub fn list(&self, t: &Term, at: At) -> Option<(u16, crate::count::Block)> {
        let a = self.areas.get(if t.lo.area == NONE { t.hi.area } else { t.lo.area } as usize)?;
        let on = match a.on {
            Where::Here => at.sheet,
            Where::Sheet(s) => s,
            _ => return None,
        };
        still(a).then(|| (on, block(a, at.col, at.b)))
    }
    /// What is done once for the whole column.
    pub fn once(&self, g: &Grid, tables: &Tables, at: At) -> Cost {
        let mut c = Cost::default();
        for t in self.terms.iter().filter(|t| t.once) {
            c += self.cost(t, g, tables, at);
        }
        c
    }
    /// Cells that are read by all rows together, at least and at most.
    pub fn cells(&self, g: &Grid, at: At) -> Cost {
        self.sum(&self.reads, g, at)
    }
    /// Empty cells behind the used range that are gone through too: rows x columns of a whole column in an array formula.
    pub fn voids(&self, g: &Grid, at: At) -> Cost {
        self.sum(&self.empties, g, at)
    }
    fn sum(&self, all: &[Reads], g: &Grid, at: At) -> Cost {
        let mut c = Cost::default();
        for r in all {
            let l = &self.loops[r.times as usize];
            c.lo += self.product(g, at, [r.least, l[0].0, l[1].0], false, false);
            c.hi += self.product(g, at, [r.most, l[0].1, l[1].1], false, true);
        }
        c
    }
    /// Does a single row of this plan always cost the same?
    pub fn flat(&self) -> bool {
        self.terms.iter().all(|t| {
            let l = &self.loops[t.times as usize];
            ![t.lo, t.hi, l[0].0, l[0].1, l[1].0, l[1].1].iter().any(|s| self.moving(*s))
        })
    }
    /// For sorting out: nothing about this formula is unknown.
    pub fn clear(&self) -> bool {
        self.refused.is_none() && self.strangers.is_empty() && !self.asks
    }
}
