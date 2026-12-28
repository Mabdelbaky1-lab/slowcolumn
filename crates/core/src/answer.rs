//! From counting to an answer: which column costs what, how sure that is, and what else the file tells.

use crate::book::{self, Book, LinkKind, Mode, SheetKind, Version, Writer};
use crate::count::{block, still, Block, Grid};
use crate::formula::Where;
use crate::groups::Groups;
use crate::inflate::Meter;
use crate::look::{self, Wishes};
use crate::plan::{Asked, At, Maker, Plan, Why, NONE, NUMBER, TAGGED_WORD, WORD};
use crate::recalc::{play, Flow, Played, Sample, Stretch, Sum, MOST_FORMULAS, ROOTS, SAMPLES};
use crate::rules;
use crate::sheet::{self, Cells, Head};
use crate::source::{Problem, Source};
use crate::table::{root, Cost, Tables, P};
use crate::zip::Zip;
use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec,
    vec::Vec,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    /// This column is the reason.
    Main,
    /// It can be the reason. Another one can be it as well.
    Candidate,
    /// It cannot be the reason.
    Fine,
    /// Its time cannot be known from the file.
    Unknown,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Sure {
    Low,
    Mid,
    High,
}

/// What the ranking has to know about the computer.
#[derive(Clone, Copy, Debug)]
pub struct Machine {
    pub factor: Cost,
    /// Cores that can help, on the smallest computer (two, or one when the file allows only one) and on this one.
    pub cores: Cost,
    /// Nanoseconds that people notice, and from which on they wait.
    pub noticed: f64,
    pub waiting: f64,
}

/// What the engine says about one column, how sure it is, and what the certainty rests on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Verdict {
    pub part: Part,
    pub sure: Sure,
    pub proof: &'static str,
    /// Its part of all the work: the borders hold for every mixture of prices inside their borders.
    pub share: Cost,
}
pub const HARMLESS: Verdict = Verdict { part: Part::Fine, sure: Sure::High, proof: "nothing_to_calculate", share: Cost::new(0.0, 0.0) };

impl Machine {
    /// Waiting time instead of work, when `n` cores can help. `par`: how many of them this work can use, at least and at most.
    /// Work that cannot be shared must never be compared with work that can: a chain of 9,000 steps waits longer than three times as much independent work.
    pub fn wall(&self, c: Cost, par: (f64, f64)) -> Cost {
        Cost::new(c.lo / self.cores.hi.min(par.1), c.hi / self.cores.lo.min(par.0))
    }
}

/// A part of a column: sheet, column, first and last row.
type Piece = (u16, u32, u32, u32);
/// An area on a sheet.
type Place = (u16, Block);

/// The rule for blaming. "Sure" always means: true for every mixture of prices inside the borders, and with few cores as well as with many.
/// "Fairly sure": true when all prices are cheap, when all are dear, and also in the way of working that was measured.
pub fn judge(costs: &[Cost], par: &[(f64, f64)], m: &Machine) -> Vec<Verdict> {
    let wait = |c: &Cost, p: &(f64, f64), n: f64| Cost { lo: c.lo / n.min(p.1), hi: c.hi / n.min(p.0), above: c.above / n.min(p.1), below: c.below / n.min(p.0) };
    let at = |n: f64| judge_at(&costs.iter().zip(par).map(|(c, p)| wait(c, p, n)).collect::<Vec<_>>(), m);
    let (few, many) = (at(m.cores.lo), at(m.cores.hi));
    few.into_iter()
        .zip(many)
        .map(|(a, b)| {
            let share = Cost::new(a.share.lo.min(b.share.lo), a.share.hi.max(b.share.hi));
            if a.part == b.part {
                return Verdict { share, ..if a.sure <= b.sure { a } else { b } };
            }
            Verdict { part: Part::Candidate, sure: Sure::Low, proof: "it_depends_on_the_number_of_cores", share }
        })
        .collect()
}
/// The same for a fixed number of cores. The costs are waiting times.
fn judge_at(costs: &[Cost], m: &Machine) -> Vec<Verdict> {
    let known = |c: &Cost| c.hi.is_finite();
    let total = costs.iter().filter(|c| known(c)).fold(Cost::default(), |mut a, c| {
        a += *c;
        a
    });
    let top = |f: &dyn Fn(&Cost) -> f64| {
        let mut best = (0.0f64, usize::MAX, 0.0f64);
        for (i, c) in costs.iter().enumerate().filter(|(_, c)| known(c)) {
            let v = f(c);
            if v > best.0 {
                best = (v, i, best.0);
            } else if v > best.2 {
                best.2 = v;
            }
        }
        best
    };
    let (cheap, dear, seen) = (top(&|c| c.lo), top(&|c| c.hi), top(&|c| c.middle()));
    let strangers = costs.iter().any(|c| !known(c));
    let part = |x: f64, rest: f64| if x > 0.0 { x / (x + rest.max(0.0)) } else { 0.0 };
    costs
        .iter()
        .enumerate()
        .map(|(i, c)| {
            if !known(c) {
                return Verdict { part: Part::Unknown, sure: Sure::Low, proof: "time_not_in_the_file", share: Cost::new(part(c.lo, total.hi), 1.0) };
            }
            let share = Cost::new(if strangers { 0.0 } else { part(c.lo, total.hi - c.hi) }, part(c.hi, total.lo - c.lo));
            let say = |part, sure, proof| Verdict { part, sure, proof, share };
            if c.hi * m.factor.hi < m.noticed {
                return say(Part::Fine, Sure::High, "too_small_even_in_the_dear_case");
            }
            if share.hi < SMALL {
                return say(Part::Fine, Sure::High, "small_share_for_every_mixture_of_prices");
            }
            let least = c.lo * m.factor.lo;
            let others = if dear.1 == i { dear.2 } else { dear.0 };
            // Next to a column whose time nobody knows, this one is only named when it alone surely makes people wait. The unknown one could still be worse.
            if least >= if strangers { m.waiting } else { m.noticed } && c.lo > others && (share.lo >= LARGE || strangers) {
                return if strangers { say(Part::Main, Sure::Mid, "above_all_others_that_are_known") } else { say(Part::Main, Sure::High, "above_all_others_for_every_mixture_of_prices") };
            }
            let all = [c.lo / total.lo.max(1e-9), c.hi / total.hi.max(1e-9), c.middle() / total.middle().max(1e-9)];
            // Two columns that cost nearly the same are both a reason. The first one is only blamed when it is clearly ahead.
            let ahead = [cheap, dear, seen].iter().all(|t| t.1 == i && t.0 >= AHEAD * t.2);
            if ahead && all.iter().all(|s| *s >= LARGE) && c.hi * m.factor.hi >= m.waiting {
                return if strangers { say(Part::Candidate, Sure::Low, "worst_of_those_that_are_known") } else { say(Part::Main, Sure::Mid, "worst_with_cheap_and_with_dear_prices") };
            }
            if least >= m.noticed {
                return say(Part::Candidate, Sure::High, "noticeable_even_in_the_cheap_case");
            }
            // A column that could still do half of the work is never called harmless.
            if all.iter().all(|s| *s < SMALL) && share.hi < HALF {
                return say(Part::Fine, Sure::Mid, "small_share_with_cheap_and_with_dear_prices");
            }
            say(Part::Candidate, Sure::Low, "noticeable_only_in_the_dear_case")
        })
        .collect()
}
/// A column is only "the reason" with at least this part of the work, and only "small" below the other one.
const LARGE: f64 = 0.3;
const SMALL: f64 = 0.1;
const HALF: f64 = 0.5;
const AHEAD: f64 = 1.5;

#[derive(Clone, Debug)]
pub struct Pattern {
    pub id: &'static str,
    /// Which part of the work of the column it explains, with cheap and with dear prices.
    pub cheap: f64,
    pub dear: f64,
    pub func: u32,
}

/// One column, or several next to each other that hold the same formulas in the same rows: for people that is one thing.
pub struct ColumnAnswer {
    pub sheet: u16,
    pub col: u32,
    /// The last column of the block.
    pub to: u32,
    pub first: u32,
    pub last: u32,
    pub formulas: u64,
    pub different: u32,
    pub cells: Cost,
    /// Empty cells behind the used range that are gone through too.
    pub voids: Cost,
    pub work: Cost,
    pub again: Sum,
    pub volatile: u64,
    /// Formulas that are always calculated only in some versions or with some arguments.
    pub perhaps_volatile: u64,
    /// Formulas that stand in a circle or behind one, when the workbook allows circles.
    pub turning: u64,
    /// The columns that start it when this one is calculated after every change, as indexes. Empty: not followed cell by cell.
    pub hangs_on: Vec<usize>,
    pub verdict: Verdict,
    pub again_verdict: Verdict,
    pub why: Why,
    pub func: u32,
    pub grow: bool,
    /// The area also grows from column to column.
    pub across: bool,
    pub whole: bool,
    pub patterns: Vec<Pattern>,
    pub functions: Vec<u32>,
    pub strangers: Vec<Vec<u8>>,
    pub not_read: u64,
    /// Something in it runs only on the main thread.
    pub one_core: bool,
    pub flow: Flow,
    /// So many cores this column can use, at least and at most: when everything is calculated, and after a change.
    pub par: (f64, f64),
    pub par_again: (f64, f64),
    /// Some cells that it reads are only known during the calculation.
    pub blind: bool,
    /// Asks another program, an add-in or the internet.
    pub asks: bool,
    /// Its dearest formula, as an index into the groups.
    pub group: u32,
    /// Exact searches: so many cells are read by a program without an index until everything is found.
    pub until: Option<Cost>,
    /// Conditions of a better formula, looked up in the values.
    pub checks: Vec<Check>,
    /// What to write instead, when there is a form that the engine knows.
    pub better: Option<crate::better::Better>,
    /// Other columns that make the same search. The verdict is about all of them together.
    pub team: Vec<usize>,
    /// Their part of all the work together.
    pub team_share: Cost,
}

/// One condition. `holds`: `None` when it could not be looked up.
#[derive(Clone, Debug)]
pub struct Check {
    pub id: &'static str,
    pub holds: Option<bool>,
    /// The columns whose values were looked at for it.
    pub of: Vec<(u16, u32)>,
    /// The first cell that breaks it.
    pub first: Option<(u16, u32, u32)>,
}

/// Work that does not stand in a column.
pub struct Beside {
    /// `what_if_table`: the program calculates everything behind its input cells again, once for each of its cells.
    /// `colour_rules`: only while their sheet is visible, for each screen that is drawn.
    pub kind: &'static str,
    pub sheet: u16,
    /// Where a what-if table stands.
    pub area: Option<sheet::Rect>,
    pub count: u64,
    pub cells: u64,
    /// What-if tables: so many formulas are calculated each time. The model is calculated once for each cell of the table.
    pub formulas: u64,
    pub work: Cost,
    pub verdict: Verdict,
}
/// So many cells can be seen at the same time on a large screen, about.
const VISIBLE: f64 = 5000.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Code {
    OneColumn,
    OneOfThese,
    Spread,
    /// Nothing in the formulas can be felt.
    NotTheFormulas,
    /// What could be slow cannot be known from the file.
    NotKnown,
    NoFormulas,
    WhatIfTable,
    /// The formulas are harmless, but the rules for colours may not be.
    PerhapsColourRules,
    /// Several columns that are one thing: neighbours with the same formula, or columns that make the same search.
    ColumnsTogether,
    /// After a change: no formula hangs on something that is always calculated.
    Nothing,
    /// After a change: the workbook is set to "by hand".
    OnlyWhenAsked,
}
impl Code {
    pub fn word(&self) -> &'static str {
        match self {
            Code::OneColumn => "one_column",
            Code::OneOfThese => "one_of_these",
            Code::Spread => "spread",
            Code::NotTheFormulas => "not_the_formulas",
            Code::NotKnown => "not_known",
            Code::NoFormulas => "no_formulas",
            Code::WhatIfTable => "what_if_table",
            Code::PerhapsColourRules => "perhaps_the_colour_rules",
            Code::ColumnsTogether => "columns_together",
            Code::Nothing => "nothing",
            Code::OnlyWhenAsked => "only_when_asked",
        }
    }
}

/// Can a person feel it? The file does not know the computer, so the honest answer is often "perhaps".
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Felt {
    /// Not even in the dear case, on the slowest computer.
    No,
    /// Below a fifth of what people feel on the computer of the measurement. Only a very old computer could make it felt.
    Hardly,
    Perhaps,
    /// Also in the cheap case, on the fastest computer.
    Yes,
}
impl Felt {
    pub fn word(&self) -> &'static str {
        match self {
            Felt::No => "no",
            Felt::Hardly => "hardly",
            Felt::Perhaps => "perhaps",
            Felt::Yes => "yes",
        }
    }
}
/// One of the two main answers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Said {
    pub code: Code,
    pub sure: Sure,
    pub felt: Felt,
}

/// Columns with the same kind of work, on all sheets together. For a workbook in which no single column is the reason.
pub struct Common {
    pub why: Why,
    pub func: u32,
    pub grow: bool,
    pub columns: u64,
    pub sheets: u64,
    pub formulas: u64,
    pub work: Cost,
    /// Their part of all the work, for every mixture of prices inside the borders.
    pub share: Cost,
}

pub struct Typing {
    pub sheet: u16,
    pub col: u32,
    /// For the first, the middle and the last cell of the column.
    pub sums: Vec<(u32, Sum)>,
    pub dearest: (u16, u32),
}

pub struct SizePart {
    pub kind: &'static str,
    pub sheet: Option<u16>,
    pub parts: u64,
    pub packed: u64,
    pub unpacked: u64,
}
pub struct Finding {
    pub id: &'static str,
    pub sheet: Option<u16>,
    pub count: u64,
    pub packed: u64,
    pub unpacked: u64,
    /// More numbers with their names, for example how many of the copied rules are different.
    pub more: Vec<(&'static str, u64)>,
}

pub struct Answer {
    pub bytes: u64,
    pub book: Book,
    pub cells: Vec<Cells>,
    pub groups: Groups,
    pub columns: Vec<ColumnAnswer>,
    pub total: Cost,
    pub again: Sum,
    /// The waiting time of all of it in nanoseconds of the yardstick, shared between the cores.
    pub total_wall: Cost,
    pub again_wall: Cost,
    pub open_code: Said,
    pub again_code: Said,
    pub typing: Vec<Typing>,
    pub played: Option<Played>,
    /// Columns that are always calculated, and everything that is calculated again because of each of them. The dearest first.
    pub starts: Vec<(usize, Sum)>,
    pub size: Vec<SizePart>,
    pub findings: Vec<Finding>,
    pub beside: Vec<Beside>,
    /// For each sheet: the sheets whose formulas read it, and how many formulas of each.
    pub read_by: Vec<BTreeMap<u16, u64>>,
    /// The lines of the price table on which this answer rests.
    pub used_prices: Vec<usize>,
    pub not_read: u64,
    pub headings: BTreeMap<(u16, u32), String>,
    pub machine: Machine,
    /// The program for which the work was counted.
    pub program: Version,
    /// Which part of the work rests on measured prices, with the cheap and with the dear prices: the smaller one of the two.
    pub measured_share: f64,
    /// How many times faster the computer of the measurement is with all cores.
    pub cores_used: f64,
    pub unproven: bool,
}

/// Where the times come from. The page has other words for each.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Basis {
    /// At least 95 percent of the work rests on measured prices.
    Measured,
    /// At least half of it.
    Partly,
    Estimate,
    /// Nothing is calculated, so there is no time and no price.
    Nothing,
}
impl Basis {
    pub fn word(&self) -> &'static str {
        match self {
            Basis::Measured => "measured",
            Basis::Partly => "partly",
            Basis::Estimate => "estimate",
            Basis::Nothing => "none",
        }
    }
}

pub struct Options {
    /// Processor cores of the computer.
    pub cores: u32,
    /// Fetch the headings of the columns.
    pub headings: bool,
    /// The program that the person uses. `None`: the one that saved the file last.
    pub program: Option<Version>,
    /// Only for proofs: also gives better formulas that the real program has not confirmed yet. The page has no way to ask for it.
    pub unproven: bool,
}

/// Below this part of the time that people feel the formulas are "most probably not the reason". To be looked at again after the measurement.
const HARDLY: f64 = 0.2;
/// And only when the dear case stays below so many times the same border. With measured prices it always does; with an open question (index or not) it does not.
const HARDLY_MOST: f64 = 6.0;

/// All together, as waiting time. At least: the dearest one alone, and all work shared between all cores. At most: one after the other.
fn wall(costs: &[Cost], par: &[(f64, f64)], m: &Machine) -> Cost {
    let known = || costs.iter().zip(par).filter(|(c, _)| c.hi.is_finite());
    let shared = known().map(|(c, _)| c.lo).sum::<f64>() / m.cores.hi;
    Cost::new(known().map(|(c, p)| m.wall(*c, *p).lo).fold(shared, f64::max), known().map(|(c, p)| m.wall(*c, *p).hi).sum())
}

/// `about`: nanoseconds on the computer of the measurement, `None` when the prices are estimates: then nobody can say "hardly".
fn code(all: &[Verdict], costs: &[Cost], par: &[(f64, f64)], m: &Machine, about: Option<f64>) -> Said {
    if all.is_empty() {
        return Said { code: Code::NoFormulas, sure: Sure::High, felt: Felt::No };
    }
    let time = wall(costs, par, m);
    let costs: Vec<Cost> = costs.iter().zip(par).map(|(c, p)| m.wall(*c, *p)).collect();
    let known = costs.iter().filter(|c| c.hi.is_finite()).fold(Cost::default(), |mut a, c| {
        a += *c;
        a
    });
    // Two times are compared with what people feel: the cheap case on the fastest computer and the dear case on the slowest one.
    // Never the middle of the two: that would be a guess.
    let felt = match () {
        _ if time.lo * m.factor.lo >= m.waiting => Felt::Yes,
        _ if time.hi * m.factor.hi < m.waiting => Felt::No,
        _ => Felt::Perhaps,
    };
    let say = |code, sure| Said { code, sure, felt };
    let strangers = all.iter().any(|v| v.part == Part::Unknown);
    if felt == Felt::Perhaps
        && !strangers
        && about.is_some_and(|t| t * m.factor.lo.max(1.0) < HARDLY * m.waiting)
        && time.lo * m.factor.lo < HARDLY * m.waiting
        && time.hi * m.factor.hi < HARDLY_MOST * m.waiting
    {
        // Nobody is blamed for a fiftieth of a second. That it could be felt on a very old computer is said, but no column is named.
        return Said { code: Code::NotTheFormulas, sure: Sure::Mid, felt: Felt::Hardly };
    }
    if let Some(v) = all.iter().find(|v| v.part == Part::Main) {
        return say(Code::OneColumn, v.sure);
    }
    if strangers {
        // "It is one of these" would be a promise that the unknown ones can break.
        return Said { felt: if felt == Felt::Yes { felt } else { Felt::Perhaps }, ..say(Code::NotKnown, Sure::Low) };
    }
    if felt == Felt::No {
        return say(Code::NotTheFormulas, Sure::High);
    }
    let some = || all.iter().zip(&costs).filter(|(v, _)| v.part == Part::Candidate);
    let few = some().count();
    let certain = some().any(|(v, _)| v.sure == Sure::High);
    // "It is one of these" is only true when these columns do at least half of the work, with cheap or with dear prices.
    let theirs = some().fold(Cost::default(), |mut a, (_, c)| {
        a += *c;
        a
    });
    let most = theirs.lo >= HALF * known.lo || theirs.hi >= HALF * known.hi;
    say(if (1..=6).contains(&few) && most { Code::OneOfThese } else { Code::Spread }, if certain { Sure::Mid } else { Sure::Low })
}

pub fn analyse(src: &mut dyn Source, tables: &Tables, options: &Options) -> Result<Answer, Problem> {
    let bytes = src.size();
    let zip = Zip::open(src)?;
    let all_xml = zip.parts.iter().map(|p| if p.key.ends_with(".xml") { p.packed } else { 0 }).sum::<u64>();
    // The texts are read twice: once for the headings, and before that for the signs * and ? in them.
    let texts = zip.parts.iter().filter(|p| p.key.starts_with("xl/sharedstrings")).map(|p| p.packed).sum::<u64>();
    let mut meter = Meter::stage(0.0, 0.65, all_xml + texts);
    let mut book = book::read(src, &zip, &mut meter)?;
    let patterns = look::patterns(src, &zip, &book, &mut meter)?;
    let mut groups = Groups::default();
    let mut cells: Vec<Cells> = Vec::new();
    for (i, s) in book.sheets.iter().enumerate() {
        cells.push(match (s.part, s.kind) {
            (Some(p), SheetKind::Cells) => {
                let place = zip.place(src, p)?;
                sheet::read(src, place, &mut meter, i as u16, &book.dynamic, &patterns, &mut groups)?
            }
            _ => Cells::default(),
        });
    }
    groups.close();
    // Google writes a function of its own around every formula that only exists there.
    if (0..groups.all.len()).any(|g| groups.text(g as u32).windows(20).any(|w| w == b"__xludf.DUMMYFUNCTIO")) {
        book.writer = Writer::GoogleSheets;
    }
    let headings = if options.headings { headings(src, &zip, &book, &cells, &mut meter)? } else { BTreeMap::new() };
    let (size, findings) = sizes(&zip, &book, &cells);
    let grid = Grid::new(&cells);
    let program = options.program.unwrap_or_else(|| book.version());
    let mut maker = Maker::new(&book, &grid, tables, program);
    let limits =
        |p: P| Machine { factor: tables.price(P::Machine).call, cores: Cost::new(1.0, options.cores.max(1) as f64), noticed: tables.price(p).call.lo * 1e6, waiting: tables.price(p).call.hi * 1e6 };
    // More cores than have ever helped do not help: a chain of steps, the memory and the program itself hold them back.
    let used = tables.price(P::CoresUsed).call;
    let cores = match &book.calc {
        c if c.one_thread => 1,
        // On a small computer the computer of the measurement still counts as one that people may have. Without it "at least" would be more than "about".
        c => c.threads.filter(|n| *n > 0).unwrap_or(u32::MAX).min(options.cores.max(used.middle() as u32)),
    };
    // And hardly any computer on which this program runs has less than two.
    let limits = |p: P| Machine { cores: Cost::new((cores.max(1) as f64).min(2.0), (cores.max(1) as f64).min(used.hi).max((cores.max(1) as f64).min(2.0))), ..limits(p) };
    let (machine, each_time) = (limits(P::Noticed), limits(P::NoticedTyping));

    // One plan for each different formula in each column.
    let mut plans: Vec<Plan> = Vec::new();
    let mut stretches: Vec<Stretch> = Vec::new();
    let mut columns: Vec<ColumnAnswer> = Vec::new();
    let mut first = 0u32;
    let mut turn = 0u32;
    // Above this number nothing is played through, so the largest single formula has to be found here.
    let too_many = cells.iter().map(|c| c.formulas).sum::<u64>() > MOST_FORMULAS as u64;
    meter = Meter::stage(0.65, 0.75, cells.iter().map(|c| c.formulas).sum());
    let mut asked_for: Vec<(u16, Block, u64, u32)> = Vec::new();
    let mut tidy = 0;
    let mut indexes: Vec<((Why, Place), u32, Cost)> = Vec::new();
    let mut used_prices: Vec<bool> = vec![false; tables.prices.len()];
    let (mut all_work, mut measured_work) = (Cost::default(), Cost::default());
    let mut pool: BTreeMap<u64, Vec<u32>> = BTreeMap::new();
    for (si, sheet) in cells.iter().enumerate() {
        for (ci, column) in sheet.columns.iter().enumerate() {
            if column.runs.is_empty() {
                continue;
            }
            let mut c = ColumnAnswer {
                sheet: si as u16,
                col: ci as u32 + 1,
                to: ci as u32 + 1,
                first: column.runs[0].a,
                last: column.runs.last().map_or(0, |r| r.b),
                formulas: column.formulas as u64,
                different: 0,
                cells: Cost::default(),
                voids: Cost::default(),
                work: Cost::default(),
                again: Sum::default(),
                volatile: 0,
                perhaps_volatile: 0,
                turning: 0,
                hangs_on: vec![],
                verdict: HARMLESS,
                again_verdict: HARMLESS,
                why: Why::Small,
                func: NONE,
                grow: false,
                across: false,
                whole: false,
                patterns: vec![],
                functions: vec![],
                strangers: vec![],
                not_read: column.lost as u64,
                one_core: false,
                flow: Flow::default(),
                par: (1.0, f64::INFINITY),
                par_again: (1.0, f64::INFINITY),
                blind: false,
                asks: false,
                group: 0,
                until: None,
                checks: vec![],
                better: None,
                team: vec![],
                team_share: Cost::default(),
            };
            // The stretches of each formula together: a plan is made once, with its last row.
            let mut mine: BTreeMap<u32, (u32, u32)> = BTreeMap::new();
            for r in &column.runs {
                let e = mine.entry(r.group).or_insert((NONE, 0));
                e.1 = e.1.max(r.b);
            }
            c.different = mine.len() as u32;
            let mut made: BTreeSet<(Why, usize, bool, bool, Place)> = BTreeSet::new();
            let mut reasons: BTreeMap<(Why, u32, bool, bool, bool), Cost> = BTreeMap::new();
            let mut dear = -1.0;
            let mut patterns: BTreeMap<(&'static str, u32), Cost> = BTreeMap::new();
            for r in &column.runs {
                let at = At { sheet: si as u16, col: ci as u32 + 1, a: r.a, b: r.b };
                let known = &mut mine.get_mut(&r.group).ok_or(Problem::Damaged("formulas"))?;
                let new = known.0 == NONE;
                if new {
                    let g = &groups.all[r.group as usize];
                    let text = groups.text(r.group);
                    // The same formula in another column sees other columns: the plan is made for this one.
                    let own = g.clone_at(at.col);
                    let plan = maker.make(&own, text, known.1, g.col);
                    let alike = pool.entry(plan.digest()).or_default();
                    known.0 = match alike.iter().find(|n| plans[**n as usize] == plan) {
                        Some(n) => *n,
                        None => {
                            alike.push(plans.len() as u32);
                            plans.push(plan);
                            plans.len() as u32 - 1
                        }
                    };
                }
                let plan = &plans[known.0 as usize];
                let rows = (r.b - r.a + 1) as u64;
                let mut work = Cost::default();
                let mut once = 0.0;
                for t in &plan.terms {
                    let mut x = plan.cost(t, &grid, tables, at);
                    if t.once {
                        // An index is made once for all formulas of the column that search the same list. Whether other columns make it again is not known: see below.
                        // The cheap and the dear case can stand in two pieces of work. Each of them counts once.
                        let list = plan.list(t, at);
                        let first_time = match list {
                            Some(l) => made.insert((t.why, t.line(), x.lo > 0.0, x.hi > 0.0, l)),
                            None => new,
                        };
                        x = if first_time { x } else { Cost::default() };
                        once += x.middle();
                        if let (Some(list), true) = (list, x.lo > 0.0) {
                            indexes.push(((t.why, list), columns.len() as u32, x));
                        }
                    }
                    used_prices[t.line()] |= x.hi > 0.0;
                    if x.hi.is_finite() {
                        // Asked is where the time that is shown comes from: the way that was measured, not the other one that nobody has seen.
                        all_work += x.seen();
                        if tables.prices[t.shown()].measured {
                            measured_work += x.seen();
                        }
                    }
                    work += x;
                    *reasons.entry((t.why, t.func, t.grow, t.whole, t.across)).or_default() += x;
                }
                c.work += work;
                c.flow.once += once;
                if too_many {
                    let one = At { a: r.b, ..at };
                    let (one, all) = (plan.costs((0, plan.terms.len() as u32), &grid, tables, one).middle(), plan.costs((0, plan.terms.len() as u32), &grid, tables, at).middle());
                    let main = if plan.one_core || !plan.strangers.is_empty() { all } else { 0.0 };
                    c.flow = Flow { formulas: c.flow.formulas + rows, work: c.flow.work + all, main: c.flow.main + main, chain: c.flow.chain.max(one), ..c.flow };
                }
                c.cells += plan.cells(&grid, at);
                c.voids += plan.voids(&grid, at);
                c.volatile += plan.volatile as u64 * rows;
                c.perhaps_volatile += (plan.perhaps_volatile && !plan.volatile) as u64 * rows;
                c.not_read += plan.refused.is_some() as u64 * rows;
                c.one_core |= plan.one_core || !plan.strangers.is_empty();
                c.blind |= plan.blind;
                c.asks |= plan.asks;
                for f in &plan.functions {
                    if !c.functions.contains(f) {
                        c.functions.push(*f);
                    }
                }
                for s in &plan.strangers {
                    if !c.strangers.contains(s) {
                        c.strangers.push(s.clone());
                    }
                }
                if work.middle() > dear {
                    dear = work.middle();
                    c.group = r.group;
                }
                let mut seen: Vec<u64> = Vec::new();
                for x in &plan.calls {
                    let cost = plan.costs(x.terms, &grid, tables, at);
                    if !x.moves && !x.inside_same && rows > 1 && !plan.volatile && x.why != Why::Unknown {
                        let k = (rows - 1) as f64 / rows as f64;
                        *patterns.entry(("same_in_every_row", x.func)).or_default() += Cost::new(cost.lo * k, cost.hi * k);
                    }
                    if seen.contains(&x.hash) {
                        *patterns.entry(("same_work_twice", x.func)).or_default() += cost;
                    }
                    seen.push(x.hash);
                    if x.list != NONE && x.why == Why::Search && still(&plan.areas[x.list as usize]) {
                        let list = &plan.areas[x.list as usize];
                        let on = match list.on {
                            Where::Here => si as u16,
                            Where::Sheet(s) => s,
                            _ => continue,
                        };
                        asked_for.push((on, block(list, at.col, at.a), x.wanted, columns.len() as u32));
                    }
                }
                stretches.push(Stretch { at, plan: known.0, first });
                first += rows as u32;
                turn += 1;
                meter.done = first as u64;
                if turn & 0x3FF == 0 && !src.go_on(meter.part()) {
                    return Err(Problem::Stopped);
                }
            }
            if let Some((k, _)) = reasons.iter().max_by(|a, b| a.1.middle().total_cmp(&b.1.middle())) {
                (c.why, c.func, c.grow, c.whole, c.across) = *k;
            }
            for (k, v) in &reasons {
                let id = match k {
                    (Why::Read, _, true, ..) => "growing_range",
                    (Why::Compare | Why::Search, _, true, ..) => "growing_condition",
                    (Why::Compare, ..) => "many_conditions",
                    (Why::Search, ..) => "exact_search",
                    (Why::Array, _, _, true, _) => "whole_column_in_array",
                    (Why::Array, ..) => "array",
                    (Why::Sort, ..) => "sorting",
                    (Why::Place, ..) => "place_unknown",
                    (Why::Unknown, ..) => "unknown_function",
                    (Why::Outside, ..) => "outside",
                    (Why::Link, ..) => "other_workbook",
                    (Why::Pivot, ..) => "pivot_table",
                    (Why::Solve, ..) => "trial_and_error",
                    _ => continue,
                };
                *patterns.entry((id, k.1)).or_default() += *v;
            }
            if c.not_read > 0 {
                // A formula that was not understood can need any time. So this column has no upper border, and nobody else is surely the worst.
                c.work.hi = f64::INFINITY;
            }
            let part = |x: f64, all: f64| {
                if x.is_infinite() {
                    1.0
                } else if all.is_infinite() || x == 0.0 {
                    0.0
                } else {
                    (x / all).min(1.0)
                }
            };
            c.patterns = patterns
                .into_iter()
                .map(|((id, func), v)| Pattern { id, func, cheap: part(v.lo, c.work.lo), dear: part(v.hi, c.work.hi) })
                .filter(|p| p.cheap.max(p.dear) >= SMALL || p.id == "unknown_function")
                .collect();
            c.patterns.sort_by(|a, b| (b.cheap + b.dear).total_cmp(&(a.cheap + a.dear)));
            columns.push(c);
            // A column that looks through the same list in a thousand stretches is one user of it.
            if asked_for.len() > 2 * tidy + 100_000 {
                asked_for.sort_unstable();
                asked_for.dedup();
                tidy = asked_for.len();
            }
        }
    }
    asked_for.sort_unstable();
    asked_for.dedup();
    // The same key looked for in the same list by several columns.
    let searches: Vec<Vec<usize>> = asked_for.chunk_by(|a, b| (a.0, a.1, a.2) == (b.0, b.1, b.2)).filter(|w| w.len() > 1).map(|w| w.iter().map(|x| x.3 as usize).collect()).collect();
    drop(asked_for);
    let mut beside = colour_rules(&grid, &mut maker, &groups, tables, &machine);
    drop(maker);
    // Several columns that search the same list can share one index. Then each of them carries only its part of making it.
    indexes.sort_unstable_by_key(|x| (x.0, x.1));
    for who in indexes.chunk_by(|a, b| a.0 == b.0).filter(|w| w.len() > 1) {
        for (_, i, one) in who {
            let (work, k) = (&mut columns[*i as usize].work, (who.len() - 1) as f64 / who.len() as f64);
            work.lo -= one.lo * k;
            work.above -= one.above * k;
        }
    }
    drop(indexes);
    for who in &searches {
        for &i in who {
            if !columns[i].patterns.iter().any(|p| p.id == "same_search_in_columns") && columns[i].why == Why::Search {
                let func = columns[i].func;
                let k = (who.len() - 1) as f64 / who.len() as f64;
                columns[i].patterns.push(Pattern { id: "same_search_in_columns", cheap: k, dear: k, func });
            }
        }
    }

    let mut read_by: Vec<BTreeMap<u16, u64>> = vec![BTreeMap::new(); cells.len()];
    for s in &stretches {
        let mut seen: Vec<u16> = Vec::new();
        for a in &plans[s.plan as usize].areas {
            let (x, y) = match a.on {
                Where::Sheet(x) => (x, x),
                Where::Sheets(x, y) => (x, y),
                _ => continue,
            };
            for on in (x..=y).filter(|on| *on != s.at.sheet) {
                if !seen.contains(&on) {
                    seen.push(on);
                    *read_by[on as usize].entry(s.at.sheet).or_default() += (s.at.b - s.at.a + 1) as u64;
                }
            }
        }
    }

    // What hangs on what.
    let mut fills: Vec<(u16, Block, u32)> = Vec::new();
    for (s, sheet) in cells.iter().enumerate() {
        for f in &sheet.fills {
            // The formula stands in the first cell of the area.
            let at = stretches.partition_point(|x| (x.at.sheet, x.at.col, x.at.b) < (s as u16, f.area.c0, f.area.r0));
            if let Some(x) = stretches.get(at).filter(|x| x.at.sheet == s as u16 && x.at.col == f.area.c0 && x.at.a <= f.area.r0) {
                fills.push((s as u16, Block { c0: f.area.c0, r0: f.area.r0, c1: f.area.c1, r1: f.area.r1 }, x.first + f.area.r0 - x.at.a));
            }
        }
    }
    // The input cells of what-if tables are played through like cells into which somebody types.
    let mut inputs: Vec<(usize, Sample)> = Vec::new();
    for (i, c) in cells.iter().enumerate() {
        for w in &c.what_ifs {
            let cell = |(col, row)| Sample { sheet: i as u16, col, row };
            beside.push(Beside { kind: "what_if_table", sheet: i as u16, area: Some(w.area), count: 1, cells: w.area.cells(), formulas: 0, work: Cost::default(), verdict: HARMLESS });
            inputs.extend(w.inputs.iter().flatten().map(|x| (beside.len() - 1, cell(*x))));
        }
    }
    inputs.truncate(SAMPLES / 3);
    let mut all_samples: Vec<Sample> = inputs.iter().map(|x| x.1).collect();
    all_samples.extend(samples(&grid, &plans, &stretches, &columns, (SAMPLES - inputs.len()) / 3));
    let samples = all_samples;
    let mut typing: Vec<Typing> = Vec::new();
    let mut played = None;
    let mut roots: Vec<usize> = Vec::new();
    if (first as usize) <= MOST_FORMULAS {
        // The columns that are always calculated, the ones with the most formulas first: who starts the work of whom?
        roots = (0..columns.len()).filter(|i| columns[*i].volatile > 0).collect();
        roots.sort_by(|a, b| columns[*b].volatile.cmp(&columns[*a].volatile).then(a.cmp(b)));
        if roots.len() > ROOTS {
            roots.truncate(ROOTS - 1); // the last place then stands for several columns, and that is no name
        }
        let rounds = if book.calc.iterate { book.calc.iterations.max(1) as f64 } else { 1.0 };
        let p =
            play(&grid, &plans, &stretches, &fills, &samples, inputs.len(), &roots.iter().map(|i| (columns[*i].sheet, columns[*i].col)).collect::<Vec<_>>(), rounds, tables, &mut || src.go_on(0.75))?;
        for (c, (_, _, s)) in columns.iter_mut().zip(&p.again) {
            c.again = *s;
        }
        for (c, f) in columns.iter_mut().zip(&p.flows) {
            c.flow = Flow { once: c.flow.once, work: f.work + c.flow.once, ..*f };
        }
        for (c, bits) in columns.iter_mut().zip(&p.hangs) {
            c.hangs_on = (0..roots.len()).filter(|r| bits >> r & 1 == 1).map(|r| roots[r]).collect();
        }
        // How many rounds a circle needs stands in no file: at least one, at most all that are allowed.
        for (c, x) in columns.iter_mut().zip(&p.rounds).filter(|x| x.1.formulas > 0 && rounds > 1.0) {
            let more = x.cost.hi * (rounds - 1.0);
            c.turning = x.formulas;
            if !(c.work.hi + more).is_finite() {
                c.work.hi = f64::INFINITY;
                continue;
            }
            for p in &mut c.patterns {
                p.dear *= c.work.hi / (c.work.hi + more);
            }
            c.work.hi += more;
            c.patterns.push(Pattern { id: "circle_with_rounds", func: NONE, cheap: 0.0, dear: more / c.work.hi });
        }
        for (i, (_, sum, _)) in inputs.iter().zip(&p.typing) {
            // With two inputs both change: together at least as much as one of them, at most as much as both.
            let (b, one) = (&mut beside[i.0], sum.cost);
            let n = b.cells as f64;
            b.work = Cost { lo: b.work.lo.max(one.lo * n), hi: b.work.hi + one.hi * n, above: b.work.above.max(one.above * n), below: b.work.below + one.below * n };
            b.formulas = b.formulas.max(sum.formulas * b.cells);
        }
        for (x, sum, dearest) in &p.typing[inputs.len()..] {
            match typing.last_mut() {
                Some(t) if t.sheet == x.sheet && t.col == x.col => {
                    if sum.cost.middle() > t.sums.iter().map(|s| s.1.cost.middle()).fold(0.0, f64::max) {
                        t.dearest = *dearest;
                    }
                    t.sums.push((x.row, *sum));
                }
                _ => typing.push(Typing { sheet: x.sheet, col: x.col, sums: vec![(x.row, *sum)], dearest: *dearest }),
            }
        }
        played = Some(p);
    } else {
        whole_columns(&grid, &plans, &stretches, &mut columns);
    }

    let raw: Vec<Cost> = columns.iter().map(|c| c.work).collect();
    for c in &mut columns {
        c.par = c.flow.cores();
    }
    let first_view = judge(&raw, &columns.iter().map(|c| c.par).collect::<Vec<_>>(), &machine);
    let mut order: Vec<usize> = (0..columns.len()).filter(|i| matches!(first_view[*i].part, Part::Main | Part::Candidate)).collect();
    order.sort_by(|a, b| raw[*b].middle().total_cmp(&raw[*a].middle()));
    if order.is_empty() && raw.iter().map(|c| c.hi).filter(|h| h.is_finite()).sum::<f64>() * machine.factor.hi >= machine.waiting {
        // The work is spread over many columns that are small alone. The same illness on forty sheets deserves the same advice.
        order = (0..columns.len()).filter(|i| columns[*i].why != Why::Small).collect();
        order.sort_by(|a, b| raw[*b].middle().total_cmp(&raw[*a].middle()));
        order.truncate(200);
    }
    second_look(src, &zip, &book, &grid, &plans, &stretches, &mut columns, &order, tables, &mut meter)?;

    let (mut columns, place_of) = blocks(columns, &cells);
    let mut starts: Vec<(usize, Sum)> = Vec::new();
    for (r, s) in roots.iter().zip(played.iter().flat_map(|p: &Played| &p.starts)) {
        match starts.iter_mut().find(|x| x.0 == place_of[*r]) {
            // Two columns of one block: together at least as much as one of them, at most as much as both.
            Some(x) => {
                x.1 = Sum {
                    formulas: x.1.formulas.max(s.formulas),
                    perhaps: 0,
                    cost: Cost { lo: x.1.cost.lo.max(s.cost.lo), above: x.1.cost.above.max(s.cost.above), hi: x.1.cost.hi + s.cost.hi, below: x.1.cost.below + s.cost.below },
                }
            }
            None => starts.push((place_of[*r], *s)),
        }
    }
    starts.sort_by(|a, b| b.1.cost.middle().total_cmp(&a.1.cost.middle()).then(b.1.formulas.cmp(&a.1.formulas)));
    for c in &mut columns {
        c.hangs_on = c.hangs_on.iter().map(|i| place_of[*i]).collect();
        c.hangs_on.sort_unstable();
        c.hangs_on.dedup();
    }
    teams(&mut columns, &place_of, &searches);
    quiet_afterwards(&grid, &plans, &stretches, &fills, &mut columns, tables, &each_time, book.calc.force_full);
    if book.calc.force_full {
        for c in &mut columns {
            c.again = Sum { formulas: c.formulas, perhaps: 0, cost: c.work };
        }
    }
    let by_hand = book.calc.mode == Mode::Manual;
    if by_hand {
        // Then nothing at all is calculated after a change, whatever the formulas are.
        for c in &mut columns {
            c.again = Sum::default();
            c.hangs_on.clear();
        }
        starts.clear();
    }
    for c in &mut columns {
        c.par = c.flow.cores();
        c.par_again = c.flow.part(c.again.formulas + c.again.perhaps, c.again.cost.middle());
        if c.not_read > 0 && c.again.any() {
            c.again.cost.hi = f64::INFINITY; // nobody has seen what it does
        }
    }
    // What-if tables stand in the same contest as the columns. They are calculated again with every change, on one core.
    let tables_again = book.calc.mode == Mode::Automatic;
    let what_ifs: Vec<Cost> = beside.iter().filter(|b| b.kind == "what_if_table").map(|b| b.work).collect();
    let costs: Vec<Cost> = columns.iter().map(|c| c.work).chain(what_ifs.iter().copied()).collect();
    let par: Vec<(f64, f64)> = columns.iter().map(|c| c.par).chain(what_ifs.iter().map(|_| ALONE)).collect();
    let par_again: Vec<(f64, f64)> = columns.iter().map(|c| c.par_again).chain(what_ifs.iter().map(|_| ALONE)).collect();
    let again: Vec<Cost> = columns.iter().map(|c| c.again.cost).chain(what_ifs.iter().map(|c| if tables_again { *c } else { Cost::default() })).collect();
    let (mut verdicts, shares) = judge_together(&costs, &par, &columns, &machine);
    let (again_verdicts, _) = judge_together(&again, &par_again, &columns, &each_time);
    for (c, s) in columns.iter_mut().zip(shares) {
        c.team_share = s;
    }
    for (i, c) in columns.iter_mut().enumerate() {
        if c.not_read > 0 && verdicts[i].part != Part::Main {
            // A formula that was not understood has no price. The column is then never called harmless.
            verdicts[i] = Verdict { part: Part::Unknown, sure: Sure::Low, proof: "formulas_not_understood", share: Cost::new(verdicts[i].share.lo, 1.0) };
        }
        c.verdict = verdicts[i];
        c.again_verdict = if c.again.any() { again_verdicts[i] } else { HARMLESS };
    }
    for (b, v) in beside.iter_mut().filter(|b| b.kind == "what_if_table").zip(&verdicts[columns.len()..]) {
        b.verdict = *v;
    }
    let mut total = Cost::default();
    costs.iter().for_each(|c| total += *c);
    let mut sum = Sum::default();
    for c in &columns {
        sum += c.again;
    }
    for c in &again[columns.len()..] {
        sum.cost += *c;
    }
    let busy: Vec<usize> = (0..again.len()).filter(|i| columns.get(*i).map_or(again[*i].hi > 0.0, |c| c.again.any())).collect();
    let part = |x: f64, all: f64| if all > 0.0 { x / all } else { 1.0 };
    let measured_share = part(measured_work.lo, all_work.lo).min(part(measured_work.hi, all_work.hi));
    let allowed = if book.calc.one_thread { 1.0 } else { book.calc.threads.filter(|n| *n > 0).map_or(f64::INFINITY, |n| n as f64) };
    let cores_used = used.middle().max(1.0).min(allowed);
    let about = |costs: &[Cost], par: &[(f64, f64)]| (measured_share >= 0.5).then(|| costs.iter().zip(par).map(|(c, p)| c.middle() / on_average(cores_used, *p)).sum::<f64>());
    let pick = |v: &[Cost], p: &[(f64, f64)]| (busy.iter().map(|i| v[*i]).collect::<Vec<_>>(), busy.iter().map(|i| p[*i]).collect::<Vec<_>>());
    let (again_costs, again_par) = pick(&again, &par_again);
    let again_code = code(&busy.iter().map(|i| again_verdicts[*i]).collect::<Vec<_>>(), &again_costs, &again_par, &each_time, about(&again_costs, &again_par));
    let not_read = columns.iter().map(|c| c.not_read).sum();
    let mut open_code = code(&verdicts, &costs, &par, &machine, about(&costs, &par));
    let (total_wall, again_wall) = (wall(&costs, &par, &machine), wall(&again_costs, &again_par, &each_time));
    let endless = |w: Cost, c: &[Cost]| if c.iter().any(|c| c.hi.is_infinite()) { Cost { hi: f64::INFINITY, ..w } } else { w };
    let (total_wall, again_wall) = (endless(total_wall, &costs), endless(again_wall, &again_costs));
    let mut again_code = again_code;
    if again_code.code == Code::NoFormulas {
        again_code.code = if by_hand { Code::OnlyWhenAsked } else { Code::Nothing };
    }
    if open_code.felt != Felt::Hardly && verdicts[columns.len()..].iter().any(|v| v.part == Part::Main) {
        open_code.code = Code::WhatIfTable;
    }
    if again_code.felt != Felt::Hardly && again_verdicts[columns.len()..].iter().any(|v| v.part == Part::Main) {
        again_code.code = Code::WhatIfTable;
    }
    // "It is not the formulas" would be too much when colour rules could be slow.
    if matches!(again_code.code, Code::NotTheFormulas | Code::Nothing | Code::OnlyWhenAsked) && beside.iter().any(|b| b.kind == "colour_rules" && b.work.hi * machine.factor.hi >= each_time.waiting) {
        again_code = Said { code: Code::PerhapsColourRules, sure: Sure::Low, felt: Felt::Perhaps };
    }
    for (said, again) in [(&mut open_code, false), (&mut again_code, true)] {
        if said.code == Code::OneColumn {
            let part = |c: &ColumnAnswer| if again { c.again_verdict.part } else { c.verdict.part };
            let main: Vec<&ColumnAnswer> = columns.iter().filter(|c| part(c) == Part::Main).collect();
            if main.len() > 1 || main.iter().any(|c| c.to > c.col) {
                said.code = Code::ColumnsTogether;
            }
        }
    }
    let mut findings = findings;
    more_findings(&mut findings, &book, &cells, played.as_ref());
    let used_prices = used_prices.iter().enumerate().filter(|u| *u.1).map(|u| u.0).collect();
    drop(grid);
    let mut a = Answer {
        bytes,
        book,
        cells,
        groups,
        columns,
        total,
        again: sum,
        total_wall,
        again_wall,
        open_code,
        again_code,
        typing,
        played,
        starts,
        size,
        findings,
        beside,
        read_by,
        used_prices,
        not_read,
        headings,
        machine,
        program,
        measured_share,
        cores_used,
        unproven: options.unproven,
    };
    for i in 0..a.columns.len() {
        let spread = a.open_code.code == Code::Spread && a.columns[i].why != Why::Small;
        if spread || a.columns[i].verdict.part != Part::Fine || a.columns[i].again.any() && a.columns[i].again_verdict.part != Part::Fine {
            a.columns[i].better = crate::better::find(&a.columns[i], &a.book, &a.groups);
        }
    }
    // Next to something that could be as bad nobody is surely the reason.
    if !a.but(false).is_empty() {
        a.open_code.sure = a.open_code.sure.min(Sure::Mid);
    }
    if !a.but(true).is_empty() {
        a.again_code.sure = a.again_code.sure.min(Sure::Mid);
    }
    Ok(a)
}

/// K20: would the running total with OFFSET stay unnoticed? It is calculated after every change, and with it everything that reads the column, directly or
/// through others. The limit is the one of the verdict, so that the engine never blames the formula that it has offered itself.
#[allow(clippy::too_many_arguments)]
fn quiet_afterwards(grid: &Grid, plans: &[Plan], stretches: &[Stretch], fills: &[(u16, Block, u32)], columns: &mut [ColumnAnswer], tables: &Tables, m: &Machine, everything_anyway: bool) {
    let running: Vec<usize> = (0..columns.len()).filter(|i| columns[*i].checks.iter().any(|c| c.id == "K11")).collect();
    if running.is_empty() {
        return;
    }
    let mut place: BTreeMap<(u16, u32), Vec<usize>> = BTreeMap::new();
    for (i, c) in columns.iter().enumerate() {
        (c.col..=c.to).for_each(|x| place.entry((c.sheet, x)).or_default().push(i));
    }
    // Cells that a formula elsewhere fills belong to that formula.
    for (sheet, area, formula) in fills {
        let s = &stretches[stretches.partition_point(|s| s.first <= *formula) - 1];
        if let Some(i) = place.get(&(s.at.sheet, s.at.col)).and_then(|v| v.first().copied()) {
            (area.c0..=area.c1).for_each(|x| place.entry((*sheet, x)).or_default().push(i));
        }
    }
    let mut readers: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); columns.len()];
    for s in stretches {
        let Some(me) = place.get(&(s.at.sheet, s.at.col)).and_then(|v| v.first().copied()) else { continue };
        for a in &plans[s.plan as usize].areas {
            let (from, to) = match a.on {
                Where::Here => (s.at.sheet, s.at.sheet),
                Where::Sheet(x) => (x, x),
                Where::Sheets(x, y) => (x, y),
                _ => continue,
            };
            let b = block(a, s.at.col, s.at.b);
            for on in from..=to {
                for (_, v) in place.range((on, b.c0)..=(on, b.c1)) {
                    v.iter().filter(|i| **i != me).for_each(|i| {
                        readers[*i].insert(me);
                    });
                }
            }
        }
    }
    let _ = grid;
    let now: f64 = columns.iter().map(|c| c.again.cost.hi).sum();
    let call = |name: &[u8]| tables.function(name).map_or(tables.price(P::Function), |f| &tables.prices[tables.functions[f].price]);
    let (offset, sum) = (call(b"OFFSET"), call(b"SUM"));
    let one = tables.price(P::Formula).call.hi + tables.price(P::Value).call.hi + offset.call.hi + sum.call.hi + 2.0 * sum.cell.hi;
    for i in running {
        let (mut all, mut open) = (BTreeSet::new(), vec![i]);
        while let Some(x) = open.pop() {
            open.extend(readers[x].iter().filter(|r| **r != i && all.insert(**r)));
        }
        let more = columns[i].formulas as f64 * one + all.iter().map(|r| (columns[*r].work.hi - columns[*r].again.cost.hi).max(0.0)).sum::<f64>();
        let quiet = everything_anyway || (now + more) * m.factor.hi < m.waiting;
        put(&mut columns[i].checks, "K20", Some(quiet), None);
    }
}

/// Work for the main thread.
const ALONE: (f64, f64) = (1.0, 1.0);
/// Cores that help on the computer of the measurement. When only the borders are known: between them.
fn on_average(cores: f64, par: (f64, f64)) -> f64 {
    root(cores.min(par.0) * cores.min(par.1)).max(1.0)
}

/// What the rules for colours cost each time when their sheet is drawn.
fn colour_rules(grid: &Grid, maker: &mut Maker, groups: &Groups, tables: &Tables, m: &Machine) -> Vec<Beside> {
    let mut out = Vec::new();
    maker.without_index();
    for (i, c) in grid.cells.iter().enumerate().filter(|(_, c)| !c.rules.is_empty()) {
        let mut b = Beside { kind: "colour_rules", sheet: i as u16, area: None, count: c.rules.len() as u64, cells: 0, formulas: 0, work: Cost::default(), verdict: HARMLESS };
        // The same formula in many copied rules: one plan is enough.
        let mut plans: BTreeMap<u32, Plan> = BTreeMap::new();
        for r in &c.rules {
            let all: u64 = r.areas.iter().map(|a| a.cells()).sum();
            b.cells += all;
            let seen = VISIBLE.min(all as f64);
            if matches!(r.kind, "duplicateValues" | "uniqueValues") {
                let used: f64 = r.areas.iter().map(|a| grid.used_part(i, a)).sum();
                b.work.hi += seen.min(used) * used * tables.price(P::Compare).cell.hi;
            }
            let Some(a) = r.areas.first() else { continue };
            for &g in &r.formulas {
                if plans.len() >= 2000 {
                    break;
                }
                let group = &groups.all[g as usize];
                let last = a.r1.min(grid.used[i].1.max(a.r0));
                let p = plans.entry(g).or_insert_with(|| maker.make(group, groups.text(g), last, group.col));
                let at = At { sheet: i as u16, col: group.col as u32, a: last, b: last };
                b.work.hi += seen * p.costs((0, p.terms.len() as u32), grid, tables, at).hi;
            }
        }
        let small = b.work.hi * m.factor.hi < m.noticed;
        b.verdict = Verdict {
            part: if small { Part::Fine } else { Part::Candidate },
            sure: if small { Sure::High } else { Sure::Low },
            proof: if small { "too_small_even_in_the_dear_case" } else { "only_while_the_sheet_is_visible" },
            share: Cost::default(),
        };
        out.push(b);
    }
    out
}

/// Settings of the workbook and other things that slow it down without a column to blame.
fn more_findings(f: &mut Vec<Finding>, book: &Book, cells: &[Cells], played: Option<&Played>) {
    let mut add = |yes: bool, id, count: u64| {
        if yes {
            f.push(Finding { id, sheet: None, count, packed: 0, unpacked: 0, more: vec![] });
        }
    };
    let c = &book.calc;
    add(c.mode == Mode::Manual, "calculation_is_manual", 1);
    add(c.force_full, "calculates_everything_at_every_change", 1);
    add(c.one_thread, "one_core_only", 1);
    add(c.rounded, "rounds_like_displayed", 1);
    add(c.iterate, "circles_are_allowed", c.iterations as u64);
    if let Some(p) = played {
        add(p.circular > 0, "circles", p.circular);
        add(p.longest >= 1000 && p.chain_cost >= HALF * p.all_cost, "long_chain", p.longest as u64);
        add(p.one_core_cost >= LARGE * p.all_cost && p.all_cost > 0.0, "work_for_one_core", 1);
    }
    add(!book.links.is_empty(), "other_workbooks", book.links.len() as u64);
    let far = book.links.iter().filter(|l| matches!(l, LinkKind::Network | LinkKind::Web)).count() as u64;
    add(far > 0, "other_workbooks_far_away", far);
    add(book.refresh_on_open > 0, "asks_for_new_data_when_it_opens", book.refresh_on_open);
    let _ = cells;
}

/// Puts neighbours with the same formulas together. Each alone could look harmless although the block is the reason.
fn blocks(columns: Vec<ColumnAnswer>, cells: &[Cells]) -> (Vec<ColumnAnswer>, Vec<usize>) {
    let mut place_of = Vec::with_capacity(columns.len());
    let runs = |s: u16, c: u32| &cells[s as usize].columns[c as usize - 1].runs;
    let mut out: Vec<ColumnAnswer> = Vec::new();
    // The work of the dearest column of the last block: its reason and its formula stand for all.
    let mut dearest = 0.0;
    let mut missing: Vec<&'static str> = Vec::new();
    for c in columns {
        let same = |p: &ColumnAnswer| {
            let (a, b) = (runs(p.sheet, p.to), runs(c.sheet, c.col));
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a.a, a.b, a.group) == (b.a, b.b, b.group) && a.group != u32::MAX)
        };
        match out.last_mut() {
            Some(p) if p.sheet == c.sheet && p.to + 1 == c.col && same(p) => {
                let mean = |x: f64, w: f64, y: f64, v: f64| if w + v > 0.0 && (w + v).is_finite() { (x * w + y * v) / (w + v) } else { x };
                for y in &c.patterns {
                    if !p.patterns.iter().any(|x| (x.id, x.func) == (y.id, y.func)) {
                        p.patterns.push(Pattern { id: y.id, func: y.func, cheap: 0.0, dear: 0.0 });
                    }
                }
                for x in &mut p.patterns {
                    let other = c.patterns.iter().find(|y| (y.id, y.func) == (x.id, x.func)).map_or((0.0, 0.0), |y| (y.cheap, y.dear));
                    x.cheap = mean(x.cheap, p.work.lo, other.0, c.work.lo);
                    x.dear = mean(x.dear, p.work.hi, other.1, c.work.hi);
                }
                if c.work.middle() > dearest {
                    dearest = c.work.middle();
                    (p.why, p.func, p.grow, p.whole, p.across, p.group) = (c.why, c.func, c.grow, c.whole, c.across, c.group);
                }
                p.to = c.col;
                p.formulas += c.formulas;
                p.cells += c.cells;
                p.voids += c.voids;
                p.work += c.work;
                p.again += c.again;
                p.hangs_on.extend(&c.hangs_on);
                p.volatile += c.volatile;
                p.perhaps_volatile += c.perhaps_volatile;
                p.turning += c.turning;
                p.not_read += c.not_read;
                p.one_core |= c.one_core;
                p.flow.add(&c.flow);
                p.blind |= c.blind;
                if let (Some(a), Some(b)) = (&mut p.until, c.until) {
                    *a += b;
                }
                // What was not looked up for one of the columns is not known for the block.
                for x in &p.checks {
                    if !c.checks.iter().any(|y| y.id == x.id) {
                        missing.push(x.id);
                    }
                }
                for x in &c.checks {
                    if !p.checks.iter().any(|y| y.id == x.id) {
                        missing.push(x.id);
                    }
                }
                for x in c.checks {
                    put_of(&mut p.checks, x.id, x.holds, x.first, &x.of);
                }
                for id in missing.drain(..) {
                    put(&mut p.checks, id, None, None);
                }
            }
            _ => {
                dearest = c.work.middle();
                out.push(c);
            }
        }
        place_of.push(out.len() - 1);
    }
    for p in out.iter_mut().filter(|p| p.to > p.col) {
        p.patterns.retain(|x| x.cheap.max(x.dear) >= SMALL || x.id == "unknown_function");
        p.patterns.sort_by(|a, b| (b.cheap + b.dear).total_cmp(&(a.cheap + a.dear)));
    }
    (out, place_of)
}

/// Columns that look for the same key in the same list belong together: one better formula helps all of them.
fn teams(columns: &mut [ColumnAnswer], place_of: &[usize], searches: &[Vec<usize>]) {
    for who in searches {
        let mut team: Vec<usize> = who.iter().map(|i| place_of[*i]).filter(|i| columns[*i].why == Why::Search && columns[*i].team.is_empty()).collect();
        team.dedup();
        // A column that does next to nothing of this search is not accused together with the others.
        let most = team.iter().fold(Cost::default(), |m, i| Cost::new(m.lo.max(columns[*i].work.lo), m.hi.max(columns[*i].work.hi)));
        team.retain(|i| columns[*i].work.lo >= SMALL * most.lo && columns[*i].work.hi >= SMALL * most.hi);
        if team.len() > 1 {
            for &i in &team {
                columns[i].team = team.clone();
            }
        }
    }
}
/// The contest of the columns, where a team counts as one. The share of each column alone stays its own.
fn judge_together(costs: &[Cost], par: &[(f64, f64)], columns: &[ColumnAnswer], m: &Machine) -> (Vec<Verdict>, Vec<Cost>) {
    let alone = judge(costs, par, m);
    if columns.iter().all(|c| c.team.is_empty()) {
        let shares = alone.iter().map(|v| v.share).collect();
        return (alone, shares);
    }
    let head = |i: usize| columns.get(i).and_then(|c| c.team.first()).copied().unwrap_or(i);
    let mut sums = vec![Cost::default(); costs.len()];
    let mut flows = vec![Flow::default(); costs.len()];
    let mut cores = par.to_vec();
    for i in 0..costs.len() {
        sums[head(i)] += costs[i];
        if let Some(c) = columns.get(i).filter(|c| !c.team.is_empty()) {
            flows[head(i)].add(&c.flow);
            cores[head(i)] = flows[head(i)].cores();
        }
    }
    let together = judge(&sums, &cores, m);
    let shares = (0..costs.len()).map(|i| together[head(i)].share).collect();
    ((0..costs.len()).map(|i| Verdict { share: alone[i].share, ..together[head(i)] }).collect(), shares)
}

/// At most so many cells are fetched for the second look, the dearest columns first: 9 bytes for each.
const MOST_VALUES: u64 = 6_000_000;
/// So many places of values are kept, 16 bytes for each.
const MOST_KEPT: u64 = 2_000_000;
/// So many cells of lists are sorted at most: about a second in a browser.
const MOST_EFFORT: u64 = 30_000_000;

/// What a check is about, and where the values stand.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum About {
    /// The amounts of a running total.
    Sum,
    /// The column that is compared, and how: b'=', b'<' (also <=), or b'>' for everything else.
    List(u8),
    /// The value it is compared with.
    Key(bool),
    /// The amounts that are added; `true`: something is calculated with them before.
    Amount(bool),
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Target {
    Unknown,
    /// A number in the formula itself.
    Number,
    Area(u16, u32),
}

fn put(checks: &mut Vec<Check>, id: &'static str, holds: Option<bool>, first: Option<(u16, u32, u32)>) {
    put_of(checks, id, holds, first, &[]);
}
fn put_of(checks: &mut Vec<Check>, id: &'static str, holds: Option<bool>, first: Option<(u16, u32, u32)>, of: &[(u16, u32)]) {
    match checks.iter_mut().find(|c| c.id == id) {
        None => checks.push(Check { id, holds, of: of.to_vec(), first }),
        Some(c) => {
            for x in of {
                if !c.of.contains(x) {
                    c.of.push(*x);
                }
            }
            if holds == Some(false) && c.holds != Some(false) {
                (c.holds, c.first) = (holds, first);
            } else if holds.is_none() && c.holds == Some(true) {
                c.holds = None;
            }
        }
    }
}

/// Reads the values behind the dearest formulas: how far a search goes, and whether the conditions of a better formula hold.
#[allow(clippy::too_many_arguments)]
fn second_look(
    src: &mut dyn Source,
    zip: &Zip,
    book: &Book,
    grid: &Grid,
    plans: &[Plan],
    stretches: &[Stretch],
    columns: &mut [ColumnAnswer],
    order: &[usize],
    tables: &Tables,
    meter: &mut Meter,
) -> Result<(), Problem> {
    let on = |p: &Plan, a: u32, at: At| match p.areas.get(a as usize)?.on {
        Where::Here => Some(at.sheet),
        Where::Sheet(s) => Some(s),
        _ => None,
    };
    // The part of an area that all rows of a stretch see together, cut at the end of the used range.
    let span = |p: &Plan, a: u32, at: At| -> Option<Piece> {
        let s = on(p, a, at)?;
        let (x, y) = (block(&p.areas[a as usize], at.col, at.a), block(&p.areas[a as usize], at.col, at.b));
        let last = grid.used.get(s as usize)?.1;
        let (r0, r1) = (x.r0.min(y.r0), x.r1.max(y.r1).min(last));
        (x.c0 == x.c1 && r0 <= r1).then_some((s, x.c0, r0, r1))
    };
    let stretches_of = |c: &ColumnAnswer| {
        let from = stretches.partition_point(|s| (s.at.sheet, s.at.col) < (c.sheet, c.col));
        let to = stretches.partition_point(|s| (s.at.sheet, s.at.col) <= (c.sheet, c.col));
        &stretches[from..to]
    };
    let areas = |a: &Asked| match *a {
        Asked::Search { list, key, .. } | Asked::Compare { list, key, .. } => [list, if matches!(key, NUMBER | WORD | TAGGED_WORD) { NONE } else { key }],
        Asked::Grow { area, .. } | Asked::Amount { area, .. } => [area, NONE],
    };
    let mut wishes = Wishes::default();
    let mut chosen: Vec<usize> = Vec::new();
    for &i in order {
        let c = &columns[i];
        let mut more = Wishes(wishes.0.clone());
        let mut any = false;
        for s in stretches_of(c) {
            let p = &plans[s.plan as usize];
            for a in p.asked.iter().flat_map(&areas).filter(|a| *a != NONE) {
                if let Some((s, c, r0, r1)) = span(p, a, s.at) {
                    more.add(s, c, r0, r1);
                    any = true;
                }
            }
        }
        if any && c.first > 1 {
            more.add(c.sheet, c.col, c.first - 1, c.first - 1);
        }
        if any && more.cells() <= MOST_VALUES {
            wishes = more;
            chosen.push(i);
        }
    }
    if chosen.is_empty() {
        return Ok(());
    }
    let values = look::read(src, zip, book, &wishes, meter)?;
    let mut lists: BTreeMap<Piece, Vec<(u64, u32)>> = BTreeMap::new();
    let mut kept = 0;
    // A workbook can have a million formulas with a million different lists. Then not every list is sorted: the borders stay as wide as they were.
    let mut effort = MOST_EFFORT;
    for i in chosen {
        let c = &mut columns[i];
        let mut checks: Vec<Check> = Vec::new();
        let mut until: Option<Cost> = None;
        // What has to be looked up, each area once for all rows of the column together.
        let mut about: BTreeMap<(About, Target), (u32, u32)> = BTreeMap::new();
        let mut keys: BTreeSet<Piece> = BTreeSet::new();
        let mut enough = true;
        // Which list is compared with which key, and a text of the formula that has more than one spelling.
        type Pair = ((u16, u32), Target, (u64, u64));
        let mut pairs: BTreeMap<Pair, (Piece, Option<Piece>, bool)> = BTreeMap::new();
        let mut lost_pair = false;
        for s in stretches_of(c) {
            let p = &plans[s.plan as usize];
            let mut ask = |what: About, x: Option<Piece>, number: bool| {
                let target = if number { Target::Number } else { x.map_or(Target::Unknown, |x| Target::Area(x.0, x.1)) };
                let e = about.entry((what, target)).or_insert((u32::MAX, 0));
                if let Some(x) = x {
                    *e = (e.0.min(x.2), e.1.max(x.3));
                }
            };
            for a in &p.asked {
                match *a {
                    Asked::Search { list, key, cheap, dear, maybe } => {
                        let Some(l) = span(p, list, s.at).filter(|_| still(&p.areas[list as usize])) else { continue };
                        let cells = (l.3 - l.2 + 1) as u64;
                        if !lists.contains_key(&l) {
                            if effort < cells {
                                enough = false;
                                continue;
                            }
                            effort -= cells;
                            let Some(x) = values.places(l.0, l.1, l.2, l.3) else { continue };
                            // Lists are kept, because other columns often search the same one. But only so many.
                            kept += x.len() as u64;
                            if kept > MOST_KEPT {
                                lists.clear();
                                kept = x.len() as u64;
                            }
                            lists.insert(l, x);
                        }
                        let places = &lists[&l];
                        let all = grid.at(&p.areas[list as usize], crate::count::What::Filled, s.at.sheet, s.at.col, s.at.a);
                        let mut sum = Cost::default();
                        let ks = on(p, key, s.at);
                        for r in s.at.a..=s.at.b {
                            let cell = ks.and_then(|ks| {
                                let b = block(&p.areas[key as usize], s.at.col, r);
                                values.get(ks, b.c0, b.r0)
                            });
                            let (lo, hi) = look::until(places, l.2, all, cell);
                            sum += Cost::new(if maybe { 0.0 } else { lo }, hi);
                        }
                        // The borders of the plan were: one cell, and the whole list.
                        let rows = (s.at.b - s.at.a + 1) as f64;
                        let (lo, hi) = (tables.prices[cheap as usize].cell.lo, tables.prices[dear as usize].cell.hi);
                        let known = cheap == P::Search as u32;
                        if known && !maybe {
                            c.work.lo += lo * (sum.lo - rows).max(0.0);
                            c.cells.lo += (sum.lo - rows).max(0.0);
                        }
                        c.work.hi -= hi * (rows * all - sum.hi).max(0.0);
                        if known {
                            c.cells.hi -= (rows * all - sum.hi).max(0.0);
                        }
                        *until.get_or_insert(Cost::default()) += sum;
                        keys.insert(l);
                    }
                    Asked::Grow { area, func } if tables.functions[func as usize].name == "SUM" => {
                        let x = span(p, area, s.at);
                        if x.is_some() {
                            ask(About::Sum, x, false);
                        }
                    }
                    Asked::Compare { list, key, op, word } => {
                        let fixed = matches!(key, NUMBER | WORD | TAGGED_WORD);
                        let (l, k) = (span(p, list, s.at), if key == NONE || fixed { None } else { span(p, key, s.at) });
                        match (l, k) {
                            (Some(l), k) if fixed || k.is_some() => {
                                let e =
                                    pairs.entry(((l.0, l.1), k.map_or(Target::Number, |k| Target::Area(k.0, k.1)), if key == NUMBER { (1, 1) } else { word })).or_insert((l, k, key == TAGGED_WORD));
                                e.0 = (l.0, l.1, e.0 .2.min(l.2), e.0 .3.max(l.3));
                                if let (Some(a), Some(b)) = (&mut e.1, k) {
                                    *a = (b.0, b.1, a.2.min(b.2), a.3.max(b.3));
                                }
                                e.2 |= key == TAGGED_WORD;
                            }
                            _ => lost_pair = true,
                        }
                        ask(
                            About::List(match op {
                                b'=' => b'=',
                                b'<' | b'l' => b'<',
                                _ => b'>',
                            }),
                            span(p, list, s.at),
                            false,
                        );
                        // A number that stands in the formula itself breaks none of the conditions.
                        let fixed = key == NUMBER || matches!(key, WORD | TAGGED_WORD) && op == b'=';
                        ask(About::Key(op != b'='), k, fixed);
                    }
                    Asked::Amount { area, product } => ask(About::Amount(product), span(p, area, s.at), false),
                    _ => {}
                }
            }
        }
        if !enough {
            until = None; // only a part of the searches was followed, so the sum says nothing
        }
        for l in keys {
            if effort < (l.3 - l.2 + 1) as u64 {
                put(&mut checks, "K8", None, None);
                put(&mut checks, "K9", None, None);
                continue;
            }
            effort -= (l.3 - l.2 + 1) as u64;
            let f = values.facts(l.0, l.1, l.2, l.3, true).unwrap_or_default();
            // With values that nobody has seen a fault can be proven, but never its absence.
            let clean = f.kinds[look::UNSEEN as usize].0 == 0;
            put_of(&mut checks, "K8", if f.double.is_some() { Some(false) } else { clean.then_some(true) }, f.double.map(|r| (l.0, l.1, r)), &[(l.0, l.1)]);
            put_of(&mut checks, "K9", clean.then_some(f.falls.is_none()), f.falls.filter(|_| clean).map(|r| (l.0, l.1, r)), &[(l.0, l.1)]);
        }
        for ((what, target), (r0, r1)) in about {
            let (f, at) = match target {
                Target::Area(s, c) => (values.facts(s, c, r0, r1, false), Some((s, c))),
                Target::Number => (Some(look::Facts::default()), None),
                Target::Unknown => (None, None),
            };
            let mut say = |id, bad: &dyn Fn(&look::Facts) -> (u32, u32)| {
                let b = f.as_ref().map(bad);
                let unseen = f.as_ref().is_some_and(|f| f.kinds[look::UNSEEN as usize].0 > 0);
                put_of(&mut checks, id, b.map(|b| b.0 == 0).filter(|good| !(*good && unseen)), b.filter(|b| b.0 > 0).and_then(|b| at.map(|x| (x.0, x.1, b.1))), at.as_slice());
            };
            let first_of = |f: &look::Facts, kinds: &[usize]| kinds.iter().map(|k| f.kinds[*k]).filter(|x| x.0 > 0).min_by_key(|x| x.1).unwrap_or((0, 0));
            match what {
                About::Sum => {
                    say("K1", &|f| first_of(f, &[2, 3, 4, 6]));
                    let above = if c.first > 1 { values.get(c.sheet, c.col, c.first - 1).map(|x| x.0 & 7) } else { Some(look::EMPTY) };
                    put(
                        &mut checks,
                        "K11",
                        above.filter(|k| *k != look::UNSEEN).map(|k| matches!(k, look::EMPTY | look::TEXT | look::VOID)),
                        (!matches!(above, Some(look::EMPTY | look::TEXT | look::VOID | look::UNSEEN))).then_some((c.sheet, c.col, c.first.max(2) - 1)),
                    );
                }
                About::List(_) | About::Key(_) => {
                    say("K2", &|f| f.signs[0]);
                    say("K6", &|f| f.kinds[4]);
                    say("K16", &|f| f.signs[3]);
                    if let About::Key(_) = what {
                        say("K3", &|f| f.signs[1]);
                        say("K4", &|f| f.signs[2]);
                        say("K5", &|f| first_of(f, &[0, 6]));
                        say("K14", &|f| f.signs[4]);
                        say("K15", &|f| f.part);
                        // An empty cell of the list is equal to 0 and to FALSE in `A=x`, but not in a condition.
                        say("K19", &|f| [f.zero, f.kinds[3]].into_iter().filter(|x| x.0 > 0).min_by_key(|x| x.1).unwrap_or((0, 0)));
                    }
                    // In `D<limit` a text counts as larger, so it is left out by both formulas, for example a heading. An empty cell counts as 0 and so as smaller.
                    match what {
                        About::List(b'=') | About::Key(false) => {}
                        About::List(b'<') => say("K17", &|f| first_of(f, &[0, 6])),
                        _ => say("K17", &|f| first_of(f, &[0, 2, 3, 6])),
                    }
                }
                About::Amount(false) => say("K6", &|f| f.kinds[4]),
                // K1: a text is an error in a product, and a conditional sum leaves it out without a word. K18: "5" as a text counts in a product.
                // A text without a letter counts too: it looks like an empty cell, but `(A=x)*""` is #VALUE!.
                About::Amount(true) => {
                    say("K1", &|f| first_of(f, &[2, 3, 4, 6]));
                    say("K6", &|f| f.kinds[4]);
                    say("K7", &|f| f.kinds[3]);
                    say("K18", &|f| f.signs[0]);
                }
            }
        }
        for (list, key, word, tagged) in pairs.iter().map(|(k, v)| (v.0, v.1, k.2, v.2)) {
            let facts = |x: Piece| values.facts(x.0, x.1, x.2, x.3, false);
            let (a, b) = (facts(list), key.and_then(facts));
            // "Shop 07" is a number on a computer whose sign of money is "Shop". Nobody has that, but some sign is always missing in our list.
            // So next to real numbers it is a doubt, and without numbers it cannot do harm.
            let numbers = word == (1, 1) || [&a, &b].iter().any(|f| f.as_ref().is_some_and(|f| f.kinds[look::NUMBER as usize].0 > 0));
            let odd = [(&a, Some(list)), (&b, key)].into_iter().find_map(|(f, x)| f.as_ref().filter(|f| f.signs[5].0 > 0).and_then(|f| x.map(|x| (x.0, x.1, f.signs[5].1))));
            if numbers && (tagged || odd.is_some()) {
                put_of(&mut checks, "K2", Some(false), odd, &[(list.0, list.1)]);
            }
            let unseen = [&a, &b].iter().any(|f| f.as_ref().is_some_and(|f| f.kinds[look::UNSEEN as usize].0 > 0));
            let twin = if word == (1, 1) { None } else { values.twin(list, key, word) };
            put_of(&mut checks, "K21", if twin.is_some() { Some(false) } else { (!unseen && a.is_some()).then_some(true) }, twin.map(|r| (list.0, list.1, r)), &[(list.0, list.1)]);
        }
        if lost_pair {
            put(&mut checks, "K21", None, None);
        }
        if !checks.is_empty() {
            let gap = c.formulas != (c.last - c.first + 1) as u64;
            put(&mut checks, "K10", Some(c.different == 1 && !gap), None);
            let table = book.tables.values().any(|t| t.sheet == c.sheet && t.area.c0 <= c.col && c.col <= t.area.c1 && t.area.r0 <= c.last && c.first <= t.area.r1);
            put(&mut checks, "K12", Some(!table), None);
            put(&mut checks, "K13", Some(!book.calc.rounded), None);
            checks.sort_by_key(|c| c.id[1..].parse::<u32>().unwrap_or(0));
        }
        (c.checks, c.until) = (checks, until);
    }
    Ok(())
}

/// Cells with values that formulas read: the ones into which people type. The dearest columns, each at three places.
fn samples(grid: &Grid, plans: &[Plan], stretches: &[Stretch], columns: &[ColumnAnswer], room: usize) -> Vec<Sample> {
    // For each column that is read: how much work reads it, and which rows are read.
    let mut read: BTreeMap<(u16, u32), (f64, u32, u32)> = BTreeMap::new();
    let mut i = 0;
    for s in stretches {
        while (columns[i].sheet, columns[i].col) != (s.at.sheet, s.at.col) {
            i += 1;
        }
        let p = &plans[s.plan as usize];
        for (a, value) in p.areas.iter().zip(&p.values) {
            if !value {
                continue;
            }
            let (x, y) = (block(a, s.at.col, s.at.a), block(a, s.at.col, s.at.b));
            let on = match a.on {
                Where::Here => s.at.sheet,
                Where::Sheet(x) => x,
                _ => continue,
            };
            let Some(sheet) = grid.cells.get(on as usize) else { continue };
            for c in x.c0..=x.c1.min(sheet.columns.len() as u32).min(x.c0 + 63) {
                let column = &sheet.columns[c as usize - 1];
                if column.filled.count() > column.formulas as u64 {
                    let e = read.entry((on, c)).or_insert((0.0, u32::MAX, 0));
                    e.0 += columns[i].work.middle();
                    e.1 = e.1.min(x.r0.min(y.r0));
                    e.2 = e.2.max(x.r1.max(y.r1));
                }
            }
        }
    }
    let mut order: Vec<_> = read.into_iter().collect();
    order.sort_by(|a, b| b.1 .0.total_cmp(&a.1 .0));
    order.truncate(room);
    order.sort_by_key(|x| x.0);
    let mut out = Vec::new();
    for ((sheet, col), (_, top, bottom)) in order {
        let c = &grid.cells[sheet as usize].columns[col as usize - 1];
        // A cell that holds a value and no formula, as near as possible to the wanted row
        let free = |row: u32| c.filled.between(row as i64, row as i64) == 1 && !c.runs.iter().any(|r| r.a <= row && row <= r.b);
        let mut first = top.max(c.filled.first());
        if top == 1 && c.first_text.0 == 1 && c.filled.count() > 1 {
            first = 2; // a whole column was named: its first row is a heading
        }
        let last = bottom.min(c.filled.last());
        let mut rows: Vec<u32> = Vec::new();
        for want in [first, first + last.saturating_sub(first) / 2, last] {
            if let Some(r) = (0..200).flat_map(|d| [want.saturating_sub(d), want + d]).find(|r| *r >= top.max(1) && *r <= bottom && free(*r)) {
                if !rows.contains(&r) {
                    rows.push(r);
                }
            }
        }
        rows.sort_unstable();
        out.extend(rows.into_iter().map(|row| Sample { sheet, col, row }));
    }
    out
}

/// For very large workbooks: if one cell of a column hangs on a volatile cell, the whole column may. More than the truth, never less, so it is only "perhaps".
fn whole_columns(grid: &Grid, plans: &[Plan], stretches: &[Stretch], columns: &mut [ColumnAnswer]) {
    let place: BTreeMap<(u16, u32), usize> = columns.iter().enumerate().map(|(i, c)| ((c.sheet, c.col), i)).collect();
    let mut needs: Vec<Vec<usize>> = vec![Vec::new(); columns.len()];
    for s in stretches {
        let me = place[&(s.at.sheet, s.at.col)];
        for a in &plans[s.plan as usize].areas {
            let b = block(a, s.at.col, s.at.b);
            let (from, to) = match a.on {
                Where::Here => (s.at.sheet, s.at.sheet),
                Where::Sheet(x) => (x, x),
                Where::Sheets(x, y) => (x, y),
                _ => continue,
            };
            for on in from..=to {
                let last = b.c1.min(grid.cells[on as usize].columns.len() as u32);
                if b.c0 <= last {
                    for (_, &i) in place.range((on, b.c0)..=(on, last)) {
                        if !needs[me].contains(&i) {
                            needs[me].push(i);
                        }
                    }
                }
            }
        }
    }
    // Can the cells of a column wait for each other? Surely not when the column stands in no circle of columns and behind none: take away, again and again, every
    // column that needs nobody any more. For the ones that are left one long chain is possible, so the number of useful cores is anything from one on.
    let mut left: Vec<bool> = vec![true; columns.len()];
    loop {
        let free: Vec<usize> = (0..left.len()).filter(|i| left[*i] && !needs[*i].iter().any(|k| left[*k])).collect();
        if free.is_empty() {
            break;
        }
        free.into_iter().for_each(|i| left[i] = false);
    }
    for (c, left) in columns.iter_mut().zip(left) {
        if left {
            c.flow.to = c.flow.work;
        }
    }
    let mut hot: Vec<bool> = columns.iter().map(|c| c.volatile + c.perhaps_volatile > 0).collect();
    loop {
        let mut more = false;
        for i in 0..hot.len() {
            if !hot[i] && needs[i].iter().any(|&k| hot[k]) {
                hot[i] = true;
                more = true;
            }
        }
        if !more {
            break;
        }
    }
    for (c, hot) in columns.iter_mut().zip(hot) {
        if hot {
            c.again = Sum { formulas: 0, perhaps: c.formulas, cost: Cost::new(0.0, c.work.hi) };
        }
    }
}

fn headings(src: &mut dyn Source, zip: &Zip, book: &Book, cells: &[Cells], meter: &mut Meter) -> Result<BTreeMap<(u16, u32), String>, Problem> {
    let mut heads: Vec<((u16, u32), Head)> = Vec::new();
    for (s, sheet) in cells.iter().enumerate() {
        for (c, column) in sheet.columns.iter().enumerate() {
            let first = column.runs.first().map_or(0, |r| r.a);
            // The text directly above the first formula, else the first text of the column.
            let (at, h) = if first > 1 && column.above.0 + 1 == first { (column.above.0, &column.above.1) } else { (column.first_text.0, &column.first_text.1) };
            // A text with nothing below it is no heading but the content of a cell.
            if *h != Head::None && column.filled.last() > at {
                heads.push(((s as u16, c as u32 + 1), h.clone()));
            }
        }
    }
    let mut wanted: Vec<u32> = heads.iter().filter_map(|h| if let Head::Shared(n) = h.1 { Some(n) } else { None }).collect();
    wanted.sort_unstable();
    wanted.dedup();
    let texts = match book.texts {
        Some(p) => book::texts(src, zip, p, &wanted, meter)?,
        None => BTreeMap::new(),
    };
    Ok(heads
        .into_iter()
        .filter_map(|(k, h)| {
            Some((
                k,
                match h {
                    Head::Shared(n) => texts.get(&n)?.clone(),
                    Head::Own(s) => s,
                    Head::None => return None,
                },
            ))
        })
        .collect())
}

/// What the parts of the container are.
fn kind_of(key: &str) -> &'static str {
    let starts = |p: &str| key.starts_with(p);
    match () {
        _ if starts("xl/worksheets/_rels") => "rest",
        _ if starts("xl/worksheets/") => "cells",
        _ if starts("xl/sharedstrings") => "texts",
        _ if starts("xl/styles") => "formats",
        _ if starts("xl/media/") => "pictures",
        _ if starts("xl/pivotcache/") || starts("xl/pivottables/") => "pivot_data",
        _ if starts("xl/drawings/") => "drawings",
        _ if starts("xl/charts") || starts("xl/chartsheets") => "charts",
        _ if starts("xl/comments") || starts("xl/threadedcomments") => "comments",
        _ if starts("xl/externallinks/") => "links",
        _ if starts("xl/model/") => "data_model",
        _ if starts("customxml/") || starts("xl/connections") || starts("xl/querytables/") => "queries",
        _ if starts("xl/embeddings/") => "embedded_files",
        _ if starts("xl/vbaproject") || starts("xl/macrosheets") => "macros",
        _ if starts("xl/printersettings/") => "printer_settings",
        _ if starts("xl/calcchain") => "calculation_order",
        _ if starts("xl/revisions/") => "shared_history",
        _ if starts("xl/activex/") || starts("xl/ctrlprops/") => "controls",
        _ if key == "xl/workbook.xml" => "names_and_settings",
        _ => "rest",
    }
}

fn sizes(zip: &Zip, book: &Book, cells: &[Cells]) -> (Vec<SizePart>, Vec<Finding>) {
    let mut by: BTreeMap<(&'static str, Option<u16>), (u64, u64, u64)> = BTreeMap::new();
    let mut same: BTreeMap<(&'static str, u32, u64, u64), u64> = BTreeMap::new();
    for (i, p) in zip.parts.iter().enumerate() {
        let sheet = book.sheets.iter().position(|s| s.part == Some(i)).map(|x| x as u16);
        let kind = kind_of(&p.key);
        let e = by.entry((kind, sheet)).or_default();
        e.0 += 1;
        e.1 += p.packed;
        e.2 += p.size;
        if p.size > 10_000 && (kind == "pictures" || p.key.contains("pivotcacherecords") || kind == "embedded_files") {
            *same.entry((kind, p.crc, p.size, p.packed)).or_default() += 1;
        }
    }
    let mut size: Vec<SizePart> = by.into_iter().map(|((kind, sheet), (parts, packed, unpacked))| SizePart { kind, sheet, parts, packed, unpacked }).collect();
    size.sort_by_key(|a| core::cmp::Reverse(a.packed));
    let mut f: Vec<Finding> = Vec::new();
    let mut add = |id, sheet, count, packed, unpacked, more: &[(&'static str, u64)]| f.push(Finding { id, sheet, count, packed, unpacked, more: more.to_vec() });
    for (i, c) in cells.iter().enumerate() {
        let i = Some(i as u16);
        let (uc, ur) = c.used();
        let (lc, lr) = c.last();
        if c.tail_bytes > 100_000 {
            let below: u64 = c.columns.iter().map(|x| x.ghost.between(lr as i64 + 1, 1 << 20)).sum();
            add("empty_cells_at_the_end", i, below, c.tail_packed, c.tail_bytes, &[("all_empty_cells", c.ghosts), ("last_real_row", lr as u64), ("last_used_row", ur as u64)]);
        }
        if (ur > lr + 1000 || uc > lc + 100) && c.cells > 0 {
            add("used_range_too_large", i, ur as u64 - lr as u64, 0, 0, &[]);
        }
        let kinds = if c.rules.len() > 100 { rules::different(&c.rules).len() } else { 0 };
        if c.rules.len() > 100 && kinds * 4 < c.rules.len() {
            add("copied_colour_rules", i, c.rules.len() as u64, 0, 0, &[("different", kinds as u64)]);
        }
        if c.page_view {
            add("page_view", i, 1, 0, 0, &[]);
        }
        if c.links > 5000 {
            add("many_hyperlinks", i, c.links, 0, 0, &[]);
        }
        if c.validations > 1000 {
            add("many_lists", i, c.validations, 0, 0, &[]);
        }
    }
    for ((kind, _, size, packed), n) in same.into_iter().filter(|x| x.1 > 1) {
        add(
            if kind == "pictures" {
                "same_picture_twice"
            } else if kind == "pivot_data" {
                "same_pivot_data_twice"
            } else {
                "same_file_twice"
            },
            None,
            n,
            packed * (n - 1),
            size * (n - 1),
            &[],
        );
    }
    if book.names_dead >= 1000 {
        add("dead_names", None, book.names_dead, 0, 0, &[("hidden", book.names_dead_hidden), ("all_names", book.names_all)]);
    }
    if book.styles.named >= 1000 || book.styles.cell_formats >= 30_000 {
        add("many_styles", None, book.styles.named.max(book.styles.cell_formats), 0, 0, &[("named", book.styles.named), ("cell_formats", book.styles.cell_formats)]);
    }
    if book.drawings >= 1000 {
        add("many_drawings", None, book.drawings, 0, 0, &[("hidden", book.drawings_hidden)]);
    }
    if book.comments >= 5000 {
        add("many_comments", None, book.comments, 0, 0, &[]);
    }
    if book.locked {
        add("protected_structure", None, 1, 0, 0, &[]);
    }
    if book.shared_editing {
        add("shared_workbook", None, 1, 0, 0, &[]);
    }
    (size, f)
}

impl Answer {
    /// The columns that the word of a main answer means, the dearest first. No other place decides this: the page, the command line and the JSON all ask here.
    pub fn named(&self, again: bool) -> Vec<&ColumnAnswer> {
        let said = if again { self.again_code } else { self.open_code };
        let part = match said.code {
            Code::OneColumn | Code::ColumnsTogether => Part::Main,
            Code::OneOfThese | Code::Spread => Part::Candidate,
            Code::NotKnown => Part::Unknown,
            _ => return Vec::new(),
        };
        let cost = |c: &ColumnAnswer| if again { c.again.cost.middle() } else { c.work.middle() };
        let mut v: Vec<&ColumnAnswer> = self.columns.iter().filter(|c| if again { c.again.any() && c.again_verdict.part == part } else { c.verdict.part == part }).collect();
        v.sort_by(|x, y| cost(y).total_cmp(&cost(x)));
        v
    }
    /// What stands beside the main answer and could be as bad. A sentence that names a reason must name these too.
    pub fn but(&self, again: bool) -> Vec<&'static str> {
        let mut v = Vec::new();
        if matches!(self.open_code.code, Code::NoFormulas) || again && matches!(self.again_code.code, Code::Nothing | Code::OnlyWhenAsked) {
            return v;
        }
        let on = |c: &&ColumnAnswer| !again || c.again.any();
        if self.columns.iter().filter(on).any(|c| if again { c.again_verdict.part } else { c.verdict.part } == Part::Unknown) {
            v.push("columns_with_unknown_time");
        }
        if self.columns.iter().filter(on).any(|c| c.turning > 0) {
            v.push("circles_with_rounds");
        }
        if again && self.beside.iter().any(|b| b.kind == "colour_rules" && b.verdict.part != Part::Fine) {
            v.push("colour_rules");
        }
        v
    }
    /// The same kind of work in several columns together, the largest first. At most three, and only what does at least a tenth.
    pub fn common(&self) -> Vec<Common> {
        let mut kinds: BTreeMap<(Why, u32, bool), Common> = BTreeMap::new();
        for c in self.columns.iter().filter(|c| c.why != Why::Small) {
            let k =
                kinds.entry((c.why, c.func, c.grow)).or_insert(Common { why: c.why, func: c.func, grow: c.grow, columns: 0, sheets: 0, formulas: 0, work: Cost::default(), share: Cost::default() });
            k.columns += (c.to - c.col + 1) as u64;
            k.formulas += c.formulas;
            k.work += c.work;
        }
        for (key, k) in &mut kinds {
            let mut sheets: Vec<u16> = self.columns.iter().filter(|c| (c.why, c.func, c.grow) == *key).map(|c| c.sheet).collect();
            sheets.dedup();
            k.sheets = sheets.len() as u64;
            // The borders hold for every mixture of prices: this work cheap and all other dear, and the other way round.
            let part = |x: f64, rest: f64| {
                if x > 0.0 {
                    if x.is_infinite() {
                        1.0
                    } else {
                        x / (x + rest.max(0.0))
                    }
                } else {
                    0.0
                }
            };
            let rest = Cost::new(self.total.lo - k.work.lo, if k.work.hi.is_infinite() { f64::INFINITY } else { self.total.hi - k.work.hi });
            k.share = Cost::new(part(k.work.lo, rest.hi), part(k.work.hi, rest.lo));
        }
        let mut v: Vec<Common> = kinds.into_values().filter(|k| k.share.hi >= SMALL).collect();
        v.sort_by(|a, b| b.work.middle().total_cmp(&a.work.middle()));
        v.truncate(3);
        v
    }
    /// What the program calculates when it opens the file, and why.
    pub fn opening(&self) -> (&'static str, Vec<&'static str>) {
        let c = &self.book.calc;
        let formulas: u64 = self.cells.iter().map(|c| c.formulas).sum();
        let missing: u64 = self.cells.iter().map(|c| c.no_result).sum();
        let mut why = Vec::new();
        if formulas == 0 {
            return ("nothing", why);
        }
        if c.full_on_load {
            why.push("the_file_asks_for_it");
        }
        if missing > 0 {
            why.push("results_are_missing");
        }
        if c.engine == 0 {
            why.push("saved_by_another_program");
        }
        if !why.is_empty() {
            return (if c.mode == crate::book::Mode::Manual && !c.full_on_load { "depends" } else { "everything" }, why);
        }
        // A program that is newer than the one that saved the file calculates everything once.
        why.push("newer_versions_calculate_everything");
        if self.columns.iter().any(|c| c.volatile > 0) {
            why.push("some_formulas_always_calculate");
        }
        ("depends", why)
    }
    /// Do the times rest on measured prices? Asked is how much of the work, not how many lines of the table: in nearly every workbook some small step
    /// was not measured, and it does not matter there.
    /// When the file was saved last, for example `2026-12-27T10:00:00Z`. Only in this form: other texts at that place are not handed on.
    pub fn saved(&self) -> Option<&str> {
        Some(self.book.saved.as_str()).filter(|s| !s.is_empty())
    }
    pub fn basis(&self) -> Basis {
        match self.measured_share {
            _ if self.total.hi == 0.0 => Basis::Nothing,
            x if x >= 0.95 => Basis::Measured,
            x if x >= 0.5 => Basis::Partly,
            _ => Basis::Estimate,
        }
    }
    /// The time on the computer of the measurement, in seconds. Only for showing, never for blaming.
    pub fn about(&self, c: Cost, par: (f64, f64)) -> f64 {
        c.middle() / on_average(self.cores_used, par) / 1e9
    }
    /// The same for everything together: the sum of what is shown for each column. Columns whose time nobody knows count with their least.
    pub fn about_all(&self, again: bool) -> f64 {
        let columns: f64 = self.columns.iter().map(|c| if again { self.about(c.again.cost, c.par_again) } else { self.about(c.work, c.par) }).sum();
        let tables = !again || self.book.calc.mode == Mode::Automatic;
        columns + self.beside.iter().filter(|b| tables && b.kind == "what_if_table").map(|b| self.about(b.work, ALONE)).sum::<f64>()
    }
    /// What the engine could not know from this file. Fixed words, for the page to explain.
    pub fn not_known(&self, t: &Tables) -> Vec<&'static str> {
        let mut v = Vec::new();
        let mut add = |yes: bool, word| {
            if yes {
                v.push(word)
            }
        };
        let any = |f: &dyn Fn(&ColumnAnswer) -> bool| self.columns.iter().any(f);
        let _ = t;
        add(self.basis() == Basis::Estimate, "prices_are_not_measured");
        add(self.basis() == Basis::Partly, "some_prices_are_not_measured");
        add(any(&|c| !c.strangers.is_empty()), "unknown_functions");
        add(any(&|c| c.asks), "functions_that_ask_outside");
        add(any(&|c| c.not_read > 0), "formulas_not_understood");
        add(any(&|c| c.blind), "cells_known_only_when_calculating");
        add(!self.book.links.is_empty(), "other_workbooks");
        add(self.played.is_none(), "too_many_formulas_for_cell_by_cell");
        add(self.played.as_ref().is_some_and(|p| p.circular > 0), "circles");
        add(self.book.macros, "macros_are_not_read");
        add(self.cells.iter().any(|c| !c.what_ifs.is_empty()), "what_if_tables");
        add(self.cells.iter().any(|c| !c.rules.is_empty()), "time_of_colour_rules");
        add(any(&|c| c.perhaps_volatile > 0), "functions_that_are_sometimes_always_calculated");
        add(any(&|c| c.turning > 0), "rounds_of_circles");
        add(true, "computer_and_program");
        v
    }
}
