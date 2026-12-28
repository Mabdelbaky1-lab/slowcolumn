//! What to do about each column that stands out: why it is slow, what to write instead, and what was looked up for "the same result".
//! A tick stands only for a condition that the new formula needs and that holds. Where one is missing, the line says which one, and no formula is shown.

use crate::first::{share, what_if};
use crate::{About, Advice, Line, Mark, Offer, Value, View};
use alloc::{string::String, vec, vec::Vec};
use engine_core::answer::{Answer, Basis, Check, Code, ColumnAnswer, Sure};
use engine_core::better::Better;
use engine_core::book::{Mode, Version};
use engine_core::count::{block, Block};
use engine_core::formula::{copied, parse, Area, Formula, Node, Shape, Where, N};
use engine_core::plan::{index_known, Why, NONE};
use engine_core::table::{Tables, P};

/// The names of the kinds are the first words of their texts: `grow.title`, `grow.why`.
pub fn word_of(kind: &str) -> &'static str {
    match kind {
        "grow" | "simple" => "kind.grow",
        "growany" => "kind.growany",
        "rank" => "kind.rank",
        "lookup" => "kind.lookup",
        "product" => "kind.product",
        "offset" => "kind.offset",
        "indirect" => "kind.indirect",
        "today" => "kind.today",
        "random" => "kind.random",
        "count" => "kind.count",
        "helper" => "kind.helper",
        "once" => "kind.once",
        "totals" => "kind.totals",
        "whole" => "kind.whole",
        "datatable" => "kind.datatable",
        "circle" => "kind.circle",
        "twice" => "kind.twice",
        "name" => "kind.name",
        "filter" => "kind.filter",
        "solve" => "kind.solve",
        _ => "kind.other",
    }
}

/// The dearest formula of a column, taken apart again.
struct Read {
    f: Formula,
    at: (u32, u32),
}
fn read(a: &Answer, c: &ColumnAnswer) -> Option<Read> {
    let g = &a.groups.all[c.group as usize];
    // The last row: there a growing area is as long as it gets.
    let at = (c.col, if c.different == 1 { c.last } else { g.row });
    let text = copied(a.groups.text(c.group), (g.col as u32, g.row), at)?;
    let mut f = Formula::default();
    parse(&text, at.0 as i32, at.1 as i32, &a.book, &mut f).ok()?;
    Some(Read { f, at })
}
impl Read {
    fn areas<'a>(&'a self, c: &'a ColumnAnswer) -> impl Iterator<Item = (Area, u16, Block)> + 'a {
        self.f.nodes.iter().filter_map(move |n| match n {
            Node::Area(a) if a.shape != Shape::Cell => match a.on {
                Where::Here => Some((*a, c.sheet, block(a, self.at.0, self.at.1))),
                Where::Sheet(s) => Some((*a, s, block(a, self.at.0, self.at.1))),
                _ => None,
            },
            _ => None,
        })
    }
    fn call(&self, n: N) -> Option<(String, &[N])> {
        match self.f.nodes[n as usize] {
            Node::Call(w, first, count, Where::Here) => {
                let name = String::from_utf8_lossy(&self.f.words[w as usize]).to_uppercase();
                // FILTER and SORT stand in the file as `_xlfn._xlws.FILTER`.
                let name = name.strip_prefix("_XLFN.").unwrap_or(&name);
                Some((name.strip_prefix("_XLWS.").unwrap_or(name).into(), &self.f.list[first as usize..(first + count) as usize]))
            }
            _ => None,
        }
    }
    fn calls(&self, name: &str) -> bool {
        (0..self.f.nodes.len()).any(|n| self.call(n as N).is_some_and(|c| c.0 == name))
    }
    /// `COUNTIF(F2:F60001,">"&F2)`: how many of the list are larger than this one of it.
    fn ranks(&self) -> bool {
        (0..self.f.nodes.len()).any(|n| {
            let Some((name, args)) = self.call(n as N) else { return false };
            if name != "COUNTIF" || args.len() != 2 {
                return false;
            }
            let (Node::Area(list), Node::Two(b'&', sign, key)) = (self.f.nodes[args[0] as usize], self.f.nodes[args[1] as usize]) else { return false };
            let (Node::Text(w), Node::Area(key)) = (self.f.nodes[sign as usize], self.f.nodes[key as usize]) else { return false };
            let (l, k) = (block(&list, self.at.0, self.at.1), block(&key, self.at.0, self.at.1));
            matches!(&self.f.words[w as usize][..], b">" | b"<" | b">=" | b"<=") && key.shape == Shape::Cell && list.on == key.on && l.c0 == k.c0 && l.c1 == k.c0
        })
    }
    /// `SUM(OFFSET(G2,-1,0),F2)` in G2: the quick running total, our own advice. INDEX in its place could read its own column in a circle.
    fn takes_the_cell_above(&self) -> bool {
        (0..self.f.nodes.len()).any(|n| {
            let Some((name, args)) = self.call(n as N) else { return false };
            let [from, rows, _] = args else { return false };
            let one_up = matches!(self.f.nodes[*rows as usize], Node::One(b'-', x) if matches!(self.f.nodes[x as usize], Node::Num(1.0)));
            let own = matches!(self.f.nodes[*from as usize], Node::Area(a) if a.on == Where::Here && a.shape == Shape::Cell && {
                let b = block(&a, self.at.0, self.at.1);
                (b.c0, b.r0) == self.at
            });
            name == "OFFSET" && one_up && own
        })
    }
    /// The work stands behind a name: the function that costs the time is not in the formula itself. The names inside LET and LAMBDA (`_xlpm.x`) hide nothing.
    fn hides(&self, function: &str) -> bool {
        let own = |w: u32| self.f.words[w as usize].get(..6).is_some_and(|p| p.eq_ignore_ascii_case(b"_xlpm."));
        !self.calls(function) && self.f.nodes.iter().any(|n| matches!(n, Node::Word(w, ..) if !own(*w)))
    }
}

const RANKS: [&str; 7] = ["RANK", "RANK.EQ", "RANK.AVG", "PERCENTRANK", "PERCENTRANK.INC", "PERCENTRANK.EXC", "_RANK"];

const DAYS: [&str; 2] = ["TODAY", "NOW"];
const DICE: [&str; 3] = ["RAND", "RANDBETWEEN", "RANDARRAY"];
const TRIES: [&str; 3] = ["IRR", "XIRR", "FORECAST.ETS"];

/// Only names of functions that the engine knows itself are ever given back.
fn name_of(t: &Tables, f: u32) -> Option<&'static str> {
    (f != NONE).then(|| t.functions[f as usize].name)
}

/// Which kind of slowness it is. The first pattern that explains at least half of the work counts.
pub fn kind(a: &Answer, t: &Tables, c: &ColumnAnswer) -> &'static str {
    let has = |id: &str| c.patterns.iter().any(|p| p.id == id && p.cheap.max(p.dear) >= 0.5);
    let r = read(a, c);
    let calls = |all: &[&str]| r.as_ref().is_some_and(|r| all.iter().any(|n| r.calls(n)));
    match c.better.as_ref().map_or("", |b| b.kind) {
        "running_total" => return "grow",
        "running_total_simple" => return "simple",
        "conditional_sum" | "conditional_count" => return "product",
        "asked_twice_na" | "asked_twice_error" => return "twice",
        _ => {}
    }
    match () {
        _ if c.turning > 0 && has("circle_with_rounds") => "circle",
        _ if c.why != Why::Small && name_of(t, c.func).is_some_and(|f| r.as_ref().is_some_and(|r| r.hides(f))) => "name",
        _ if has("growing_range") => "growany",
        _ if has("growing_condition") => "count",
        _ if has("same_search_in_columns") => "helper",
        _ if has("same_in_every_row") => "once",
        _ if has("whole_column_in_array") => "whole",
        _ if r.as_ref().is_some_and(|r| r.ranks()) || calls(&RANKS) => "rank",
        _ if has("exact_search") => "lookup",
        _ if has("many_conditions") && calls(&["SUMIF", "SUMIFS"]) => "totals",
        _ if has("sorting") => "filter",
        _ if has("trial_and_error") || calls(&TRIES) => "solve",
        _ if c.why == Why::Place || c.volatile > 0 => match () {
            _ if calls(&["OFFSET"]) => "offset",
            _ if calls(&["INDIRECT"]) => "indirect",
            _ if calls(&["RAND", "RANDBETWEEN", "RANDARRAY"]) => "random",
            _ if calls(&["TODAY", "NOW"]) => "today",
            _ => "other",
        },
        _ => "other",
    }
}

fn whole_number(x: f64) -> u64 {
    if x.is_finite() && x > 0.0 {
        (x + 0.5) as u64
    } else {
        0
    }
}
fn cells(x: f64) -> Value {
    Value::Count("say.cells", whole_number(x))
}

/// One for each marked column, the slowest first, in the view that is shown first.
pub fn all(a: &Answer, t: &Tables, view: View, marks: &[(Mark, Mark)]) -> Vec<Advice> {
    let again = view == View::AfterEachChange;
    let stands = |m: Mark| matches!(m, Mark::Worst | Mark::Slow);
    let mut order: Vec<usize> = (0..a.columns.len()).filter(|i| stands(marks[*i].0) || stands(marks[*i].1)).collect();
    let key = |i: usize| {
        let m = if again { marks[i].1 } else { marks[i].0 };
        (stands(m), m == Mark::Worst, share(a, &a.columns[i], again))
    };
    order.sort_by(|x, y| {
        let (x, y) = (key(*x), key(*y));
        (y.0, y.1).cmp(&(x.0, x.1)).then(y.2.total_cmp(&x.2))
    });
    let mut out: Vec<Advice> = Vec::new();
    let said = if again { a.again_code } else { a.open_code };
    if said.code == Code::WhatIfTable {
        out.extend(what_if(a).map(|b| data_table(a, b)));
    }
    out.extend(order.into_iter().map(|i| {
        let c = &a.columns[i];
        let m = if again { marks[i].1 } else { marks[i].0 };
        // A column that stands out only in the other view is judged there.
        let v = if again == stands(m) { &c.again_verdict } else { &c.verdict };
        column(a, t, i, v.sure)
    }));
    out
}

/// The dear case is at most so many times the cheap one: measured prices lie three times apart, and small steps add a little.
const CLEAR: f64 = 10.0;
fn how_sure(a: &Answer, t: &Tables, c: Option<&ColumnAnswer>, sure: Sure) -> Vec<Line> {
    let index = |p: P| index_known(t, p, a.program);
    // A condition is shown with the time of the Mac, which has no index for it. Has this Excel one, then it is quicker.
    let less = c.is_some_and(|c| c.why == Why::Compare && !c.grow && index(P::SinceCompare) != Some(false)) && index_known(t, P::SinceCompare, Version::Mac) == Some(false);
    let open = c.is_some_and(|c| match c.why {
        Why::Search => index(P::SinceSearch).is_none(),
        Why::Compare => index(P::SinceCompare).is_none(),
        _ => false,
    });
    // Its own borders are near to each other: the doubt comes from another column.
    let clear = c.is_some_and(|c| c.work.hi <= CLEAR * c.work.lo);
    let keys = match sure {
        Sure::High if a.basis() == Basis::Estimate => ["sure.high", "sure.high.estimate"],
        Sure::High if a.basis() == Basis::Partly => ["sure.high", "sure.high.partly"],
        Sure::High => ["sure.high", "sure.high.text"],
        Sure::Mid => ["sure.mid", "sure.mid.text"],
        Sure::Low if less => ["sure.low", "sure.low.index.less"],
        Sure::Low if open => ["sure.low", "sure.low.index"],
        Sure::Low if clear => ["sure.low", "sure.low.other"],
        Sure::Low => ["sure.low", "sure.low.text"],
    };
    keys.into_iter().map(Line::new).collect()
}

fn data_table(a: &Answer, at: usize) -> Advice {
    let b = &a.beside[at];
    let each = b.formulas.checked_div(b.cells).unwrap_or(0);
    let automatic = a.book.calc.mode == Mode::Automatic;
    let mut why = vec![Line::new("datatable.why").with("n", Value::Count("say.cells", b.cells)).with("m", Value::Count("say.formulas", each))];
    if b.formulas > 0 {
        why.push(Line::new("datatable.work").with("n", Value::Number(b.formulas)));
    }
    Advice {
        about: About::Beside(at),
        kind: "datatable",
        title: Line::new("datatable.title"),
        why,
        warn: None,
        offer: Offer::Help(Line::new(if automatic { "datatable.helps" } else { "datatable.waits" })),
        how: vec![],
        checked: vec![],
        broken: vec![],
        later: vec![],
        sure: vec![Line::new("sure.mid"), Line::new("sure.mid.text")],
    }
}

fn column(a: &Answer, t: &Tables, i: usize, sure: Sure) -> Advice {
    let c = &a.columns[i];
    let k = kind(a, t, c);
    let n = c.formulas;
    let per = c.cells.hi / n.max(1) as f64;
    // Whole columns: the empty cells below the list are gone through too.
    let empty = c.voids.hi / n.max(1) as f64;
    // Several columns side by side with the same formula: 900 rows of twelve months are 10,800 cells.
    let each = |rows: &'static str, block: &'static str| {
        if crate::first::width(c) == 1 {
            Line::new(rows).with("rows", Value::Count("count.rows", n))
        } else {
            Line::new(block).with("cells", Value::Count("say.cells", n))
        }
    };
    let total = || cells(c.cells.hi);
    let line = Line::new;
    let none = || Offer::None(line("other.none"));
    let reads = || line("other.why").with("n", Value::Count("say.formulas", n)).with("total", total());
    let function = |all: &[&'static str]| all.iter().copied().find(|x| c.functions.iter().any(|f| name_of(t, *f) == Some(*x)));
    let name = |all: &[&'static str]| Value::Fixed(function(all).or(name_of(t, c.func)).unwrap_or(all[0]));
    // Formulas that are calculated again because of this column, with its own.
    let after = || Value::Count("say.formulas", a.starts.iter().find(|s| s.0 == i).map_or(c.again.formulas, |s| s.1.formulas));
    // Set to "by hand", nothing happens after a change: Excel calculates only with F9.
    let asked = a.book.calc.mode == Mode::Manual;
    let when = |auto: &'static str, by_hand: &'static str| line(if asked { by_hand } else { auto });
    let always_title = || when("offset.title", "offset.title.asked");
    let cannot_know = |f| when("offset.why", "offset.why.asked").with("name", Value::Fixed(f));
    let day = || {
        let l = when("today.why", "today.why.asked").with("name", name(&DAYS));
        if asked {
            l
        } else {
            l.with("n", after())
        }
    };
    let dice = || {
        let l = when("random.why", "random.why.asked").with("name", name(&DICE));
        if asked {
            l
        } else {
            l.with("n", after())
        }
    };
    let dearest = |id: &str| c.patterns.iter().filter(|p| p.id == id).max_by(|x, y| x.dear.total_cmp(&y.dear)).and_then(|p| name_of(t, p.func));

    let (title, mut why, offer) = match k {
        "grow" | "simple" => {
            let last = (c.last - c.first + 1) as f64;
            (line("grow.title"), vec![line("grow.why").with("n", cells(last)).with("total", total())], none())
        }
        "growany" => (line("growany.title"), vec![line("growany.why").with("total", total())], none()),
        "product" => (line("product.title"), vec![line("product.why").with("n", Value::Count("say.cells", n)).with("total", cells(per + empty))], none()),
        "twice" => (line("twice.title"), vec![line("twice.why")], none()),
        "count" => (line("count.title"), vec![line("growany.why").with("total", total())], Offer::None(line("count.none"))),
        "helper" => {
            let team: u64 = if c.team.is_empty() { crate::first::width(c) } else { c.team.iter().map(|x| crate::first::width(&a.columns[*x])).sum() };
            (line("helper.title"), vec![line("helper.why").with("n", Value::Count("count.columns", team))], Offer::Help(line("helper.how")))
        }
        "once" => {
            let why = match dearest("same_in_every_row") {
                Some(f) => line("once.why.name").with("name", Value::Fixed(f)).with("n", Value::Count("count.times", n)),
                None => reads(),
            };
            (line("once.title"), vec![why], Offer::Help(line("once.how")))
        }
        "whole" => {
            // The longest sheet that is read as a whole.
            let r = read(a, c);
            let used = r.iter().flat_map(|r| r.areas(c)).filter(|x| x.0.shape == Shape::Cols).filter_map(|x| a.cells.get(x.1 as usize)).map(|s| s.used().1).max();
            let why = match (used, dearest("whole_column_in_array")) {
                (Some(n), Some(f)) => line("whole.why").with("name", Value::Fixed(f)).with("all", Value::Number(1 << 20)).with("n", Value::Number(n as u64)),
                _ => reads(),
            };
            (line("whole.title"), vec![why], Offer::Help(line("whole.helps")))
        }
        "rank" => (line("rank.title"), vec![each("rank.why", "rank.why.cells").with("n", cells(per))], Offer::None(line("rank.none"))),
        "lookup" => {
            let r = read(a, c);
            let filled = |x: (Area, u16, Block)| a.cells.get(x.1 as usize)?.columns.get(x.2.c0 as usize - 1).map(|k| k.filled.between(x.2.r0 as i64, x.2.r1 as i64));
            let longest = r.iter().flat_map(|r| r.areas(c)).filter_map(filled).max().unwrap_or(0);
            let why = if longest > 0 { each("lookup.why", "lookup.why.cells").with("n", Value::Count("say.cells", longest)) } else { reads() };
            let offer = match index_known(t, P::SinceSearch, a.program) {
                Some(true) => none(),
                Some(false) if a.program == a.book.version() => Offer::None(line("lookup.none")),
                _ => Offer::None(line("lookup.none.unknown")),
            };
            (line("lookup.title"), vec![why], offer)
        }
        "totals" => (line("totals.title"), vec![each("totals.why.rows", "totals.why.cells").with("n", cells(per))], Offer::Help(line("totals.helps.if"))),
        "filter" => (line("filter.title"), vec![line("growany.why").with("total", total())], none()),
        "solve" => (line("solve.title"), vec![line("solve.why").with("name", name(&TRIES))], Offer::None(line("solve.none"))),
        "circle" => (line("circle.title"), vec![line("circle.why").with("n", Value::Number(a.book.calc.iterations.max(1) as u64))], Offer::Help(line("circle.helps"))),
        "offset" if read(a, c).is_some_and(|r| r.takes_the_cell_above()) => (always_title(), vec![cannot_know("OFFSET")], Offer::None(line("offset.own"))),
        "offset" => (always_title(), vec![cannot_know("OFFSET")], Offer::Help(line("offset.helps"))),
        "indirect" => (always_title(), vec![cannot_know("INDIRECT")], Offer::Help(line("indirect.helps"))),
        "today" => (always_title(), vec![day()], Offer::Help(line("today.helps"))),
        "random" => (always_title(), vec![dice()], Offer::Help(line("random.helps"))),
        "name" => {
            let offer = match function(&["OFFSET"]) {
                Some(f) => Offer::Help(line("name.helps").with("old", Value::Fixed(f))),
                None => none(),
            };
            (line("name.title.some"), vec![line("name.why").with("n", Value::Count("say.formulas", n))], offer)
        }
        _ => (line("other.title"), vec![reads()], none()),
    };
    // One single formula: there is no "every row" and no "together".
    let (mut title, offer) = (title, offer);
    if n == 1 && matches!(k, "growany" | "product" | "count" | "helper" | "once" | "rank" | "lookup" | "totals" | "filter" | "twice" | "other") {
        title = line("other.title.one");
        if k != "twice" {
            why = vec![line("other.why.one").with("total", total())];
        }
    }
    // Followed cell by cell, and not even two cores can help: every cell waits for the one before. One formula alone is no chain.
    if a.played.is_some() && n > 1 && c.par.1 < 1.5 && !c.one_core && k != "circle" {
        why.push(line("chain.text"));
    }
    // The work is one thing, that it is done again after every change another. Without this line nobody would know what to look for.
    if c.again.formulas > 0 && !asked && !matches!(k, "offset" | "indirect" | "today" | "random") {
        let mine = |all: &[&'static str]| function(all).is_some();
        match () {
            _ if c.volatile == 0 => {
                let start: Vec<(u16, u32, u32)> = c.hangs_on.iter().filter(|x| **x != i).map(|x| (a.columns[*x].sheet, a.columns[*x].col, a.columns[*x].to)).collect();
                if !start.is_empty() && start.len() <= 3 {
                    // Which functions of these columns are always calculated? Only that makes the place findable.
                    let mut names: Vec<&'static str> = Vec::new();
                    for f in c.hangs_on.iter().filter(|x| **x != i).flat_map(|x| &a.columns[*x].functions) {
                        if let Some(n) = name_of(t, *f).filter(|n| t.functions[*f as usize].volatile && !names.contains(n)) {
                            names.push(n);
                        }
                    }
                    let days = !names.is_empty() && names.iter().all(|n| DAYS.contains(n));
                    why.push(match names.is_empty() {
                        true => line("again.why").with("list", Value::Columns(start)),
                        false => line("again.why.name").with("list", Value::Columns(start)).with("name", Value::Functions(names)),
                    });
                    if days {
                        why.push(line("today.helps"));
                    }
                }
            }
            _ if mine(&DAYS) => why.push(day()),
            _ if mine(&DICE) => why.push(dice()),
            _ if mine(&["OFFSET"]) => why.push(cannot_know("OFFSET")),
            _ if mine(&["INDIRECT"]) => why.push(cannot_know("INDIRECT")),
            _ => {}
        }
    }
    let mut x = Advice { about: About::Column(i), kind: k, title, why, warn: None, offer, how: vec![], checked: vec![], broken: vec![], later: vec![], sure: how_sure(a, t, Some(c), sure) };
    if let Some(b) = &c.better {
        instead(&mut x, a, c, b);
    }
    x
}

/// The engine knows another formula: may it be shown, and what has to stand beside it?
fn instead(x: &mut Advice, a: &Answer, c: &ColumnAnswer, b: &Better) {
    if b.formula.is_empty() {
        x.offer = Offer::Broken;
        x.broken = broken(c, b);
        return;
    }
    if !b.proven && !a.unproven {
        x.offer = Offer::Unproven;
        return;
    }
    x.offer = Offer::Formula;
    let line = Line::new;
    let needs = |all: &[&str]| all.iter().any(|k| b.needs.contains(k));
    let check = |id: &str| c.checks.iter().find(|k| k.id == id);
    let of = |id: &str| check(id).map_or(&[][..], |k| &k.of[..]);
    let rows = || line("grow.check.rows").with("n", Value::Number(c.formulas));
    let column = |key, at: &(u16, u32)| line(key).with("col", Value::Columns(vec![(at.0, at.1, at.1)])).with("sheet", Value::Sheet(at.0));
    match b.kind {
        "running_total" | "running_total_simple" => {
            x.checked = vec![rows(), line("grow.check.start").with("cell", Value::Cell(c.sheet, c.col, c.first - 1)), line("grow.check.table")];
            // Each row reads the cell above and one more.
            let total = || cells(2.0 * c.formulas as f64);
            if b.kind == "running_total" {
                x.how = vec![line("grow.how").with("total", total()), line("grow.offset").with("part", Value::Fixed("OFFSET(…,-1,0)")), line("grow.rounding")];
                x.later = vec![line("grow.later")];
            } else {
                x.how = vec![line("grow.how.simple").with("total", total())];
                if check("K20").is_some_and(|k| k.holds == Some(false)) {
                    x.how.push(line("grow.simple.why"));
                }
                x.how.push(line("grow.rounding"));
                // This one stands above the formula: whoever copies it has to know it before.
                x.warn = Some(line("grow.later.simple").with("cell", Value::Cell(c.sheet, c.col, c.first)));
            }
        }
        "asked_twice_na" | "asked_twice_error" => {
            let na = b.kind == "asked_twice_na";
            x.how = vec![line("twice.how").with("name", Value::Fixed(if na { "IFNA" } else { "IFERROR" }))];
            x.checked = vec![rows(), if na { line("twice.check.na").with("error", Value::Fixed("#N/A")) } else { line("twice.check.error") }];
        }
        _ => {
            let sum = b.kind == "conditional_sum";
            x.how = vec![line(if sum { "product.how" } else { "product.how.count" })];
            if c.whole {
                let per = |v: f64| cells(v / c.formulas.max(1) as f64);
                x.how.push(line("product.whole").with("n", per(c.cells.hi)).with("total", per(c.cells.hi + c.voids.hi)));
            }
            if c.volatile > 0 && a.book.calc.mode != Mode::Manual {
                x.how.push(line("product.again"));
            }
            if needs(&["K1", "K7", "K18"]) {
                x.checked.extend(of("K1").iter().map(|at| column("product.check.numbers", at)));
            }
            if needs(&["K3", "K4"]) {
                x.checked.push(line("product.check.words").with("any", Value::Fixed("* ? ~")).with("first", Value::Fixed("< > =")));
            }
            for (all, key) in [(["K2", "K5"], "product.check.empty"), (["K15", "K19"], "product.check.exact"), (["K6", "K6"], "product.check.errors"), (["K14", "K16"], "product.check.plain")] {
                if needs(&all) {
                    x.checked.push(line(key));
                }
            }
            if needs(&["K17"]) {
                // The cells that are searched. The keys are looked at for the same condition, and they stand in K5.
                let lists: Vec<&(u16, u32)> = of("K17").iter().filter(|at| !of("K5").contains(at)).collect();
                x.checked.extend(if lists.is_empty() { of("K17").iter().collect() } else { lists }.into_iter().map(|at| column("product.check.compare", at)));
            }
            x.later = vec![line(match (sum, needs(&["K1"])) {
                (false, _) => "product.later.count",
                (_, true) => "product.later",
                _ => "product.later.error",
            })];
            if b.formula.contains("\"<\"&") || b.formula.contains("\"<=\"&") {
                x.later.push(line("product.later.compare"));
            }
        }
    }
}

/// The conditions that stand in the way, each with the first cell that breaks it.
fn broken(c: &ColumnAnswer, b: &Better) -> Vec<Line> {
    let mut v: Vec<Line> = Vec::new();
    for k in &b.needs {
        let one = |x: Option<&Check>| match x {
            Some(Check { holds: Some(true), .. }) => None,
            Some(Check { holds: Some(false), first, .. }) => Some(first_cell(k, *first)),
            _ if *k == "K10" => (c.different != 1 || c.formulas != (c.last - c.first + 1) as u64 * (c.to - c.col + 1) as u64).then(|| Line::new("break.K10")),
            _ => Some(Line::new("break.unseen")),
        };
        if let Some(l) = one(c.checks.iter().find(|x| x.id == *k)).filter(|l| !v.contains(l)) {
            v.push(l);
        }
    }
    if v.is_empty() {
        v.push(Line::new("break.some"));
    }
    v
}
fn first_cell(id: &str, first: Option<(u16, u32, u32)>) -> Line {
    let key = match id {
        "K1" | "K7" => "break.K1",
        "K2" | "K18" => "break.K2",
        "K3" => "break.K3",
        "K4" => "break.K4",
        "K5" => "break.K5",
        "K6" => "break.K6",
        "K10" => return Line::new("break.K10"),
        "K11" => "break.K11",
        "K12" => return Line::new("break.K12"),
        "K13" => return Line::new("break.K13"),
        "K14" => "break.K14",
        "K15" => "break.K15",
        "K16" => "break.K16",
        "K17" => "break.K17",
        "K19" => "break.K19",
        "K21" => "break.K21",
        _ => return Line::new("break.some"),
    };
    let Some((s, c, r)) = first else { return Line::new("break.some") };
    let l = Line::new(key).with("cell", Value::Cell(s, c, r));
    match id {
        "K3" => l.with("any", Value::Fixed("* ? ~")),
        "K4" => l.with("first", Value::Fixed("< > =")),
        _ => l,
    }
}

/// Why nobody can know the time of a column. The hole `{name}` is a word out of the file, so it is not filled here: it stands in
/// `ColumnAnswer::strangers`, and in the report in `unknown_function_names`.
pub fn unknown(a: &Answer, t: &Tables, c: &ColumnAnswer) -> &'static str {
    let has = |id: &str| c.patterns.iter().any(|p| p.id == id);
    let python = c.functions.iter().any(|f| name_of(t, *f) == Some("PY"));
    match () {
        _ if c.not_read > 0 => "unknown.read",
        _ if c.strangers.first().is_some_and(|s| s.to_ascii_lowercase().starts_with(b"_xll.")) => "unknown.addin",
        _ if !c.strangers.is_empty() && a.book.macros => "unknown.macro",
        _ if !c.strangers.is_empty() => "unknown.own",
        _ if python => "unknown.python",
        _ if c.asks => "unknown.web",
        _ if has("other_workbook") => "unknown.link",
        _ if has("pivot_table") => "unknown.pivot",
        _ => "unknown.place",
    }
}
