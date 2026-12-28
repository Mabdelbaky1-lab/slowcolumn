//! The first sentence and what follows it, the card, the question for the IT team, and the marks in the picture. One row after the other, the first one that
//! fits counts. No other place compares a time with a limit.

use crate::advice::{kind, word_of};
use crate::{Line, Mark, Own, Time, Value, View};
use alloc::{vec, vec::Vec};
use engine_core::answer::{Answer, Basis, Code, ColumnAnswer, Felt, Finding, Part, Sure};
use engine_core::book::{LinkKind, Mode};
use engine_core::plan::{index_known, Why};
use engine_core::report::{of_wall, seconds, ANY};
use engine_core::table::{Tables, P};

/// What is said in one view.
pub struct Said {
    pub not_the_reason: bool,
    pub first: Line,
    pub then: Vec<Line>,
    pub card: Vec<Line>,
    pub ask: Line,
}

/// From this part of everything on it is "almost all of it".
const ALMOST_ALL: f64 = 0.95;
/// The same for what a change repeats.
const ALMOST_ALL_AGAIN: f64 = 0.9;
/// Two columns are "both" only when the second one needs at least this part of the first.
const BOTH: f64 = 0.8;
/// A column that is not named stands out from this part of everything on.
const STANDS_OUT: f64 = 0.05;
const MANY_BYTES: u64 = 10_000_000;
const MANY_BYTES_OPEN: u64 = 100_000_000;

pub fn width(c: &ColumnAnswer) -> u64 {
    (c.to - c.col + 1) as u64
}
fn widths(all: &[&ColumnAnswer]) -> u64 {
    all.iter().map(|c| width(c)).sum()
}
/// Columns as people read them: from left to right, and neighbours joined.
fn columns(all: &[&ColumnAnswer]) -> Value {
    let mut v: Vec<(u16, u32, u32)> = all.iter().map(|c| (c.sheet, c.col, c.to)).collect();
    v.sort_unstable();
    let mut out: Vec<(u16, u32, u32)> = Vec::new();
    for c in v {
        match out.last_mut() {
            Some(l) if l.0 == c.0 && l.2 + 1 == c.1 => l.2 = c.2,
            _ => out.push(c),
        }
    }
    Value::Columns(out)
}
/// The form of a text for one column, for two, or for more. Arabic has a form of its own for two.
fn form(n: u64, all: [&'static str; 3]) -> &'static str {
    all[n.clamp(1, 3) as usize - 1]
}
fn known(x: f64) -> Option<f64> {
    x.is_finite().then_some(x)
}
fn everything(a: &Answer) -> Value {
    whole(a, false)
}
fn whole(a: &Answer, again: bool) -> Value {
    let w = of_wall(if again { a.again_wall } else { a.total_wall }, a);
    Value::Time(Time { least: w.lo, about: a.about_all(again), most: known(w.hi) })
}
pub fn own_time(a: &Answer) -> Own {
    Own { about: a.about_all(false), most: known(of_wall(a.total_wall, a).hi) }
}
fn about(a: &Answer, c: &ColumnAnswer, again: bool) -> f64 {
    if again {
        a.about(c.again.cost, c.par_again)
    } else {
        a.about(c.work, c.par)
    }
}
/// The part of everything, as it stands in the picture.
pub fn share(a: &Answer, c: &ColumnAnswer, again: bool) -> f64 {
    let all = a.about_all(again);
    if all > 0.0 {
        about(a, c, again) / all
    } else {
        0.0
    }
}
pub fn finding<'a>(a: &'a Answer, id: &str) -> Option<&'a Finding> {
    a.findings.iter().filter(|f| f.id == id).max_by_key(|f| f.count)
}
pub fn more(f: &Finding, key: &str) -> u64 {
    f.more.iter().find(|m| m.0 == key).map_or(0, |m| m.1)
}
fn sum_of(cost: impl Iterator<Item = engine_core::table::Cost>, about: f64) -> Value {
    let (lo, hi) = cost.fold((0.0, 0.0), |s, c| (s.0 + c.lo, s.1 + c.hi));
    Value::Time(Time { least: lo, about, most: known(hi) })
}
/// The table that is to blame, else the dearest one. The place in `Answer::beside`.
pub fn what_if(a: &Answer) -> Option<usize> {
    let all = || a.beside.iter().enumerate().filter(|(_, b)| b.kind == "what_if_table");
    all().find(|(_, b)| b.verdict.part == Part::Main).or_else(|| all().max_by(|x, y| x.1.work.middle().total_cmp(&y.1.work.middle()))).map(|x| x.0)
}

/// Lines that stand above the first sentence.
pub fn notes(a: &Answer) -> Vec<Line> {
    let mut v = Vec::new();
    if a.book.calc.mode == Mode::Manual {
        v.push(Line::new("note.manual"));
    }
    if a.not_read > 0 {
        v.push(Line::new("note.partly").with("n", Value::Count("say.formulas", a.not_read)));
    }
    if a.played.is_none() {
        v.push(Line::new("note.many"));
    }
    v
}

/// Things in the file whose time nobody can see in it. Whoever adds a line to "also in this file" that says "this can be slow" adds it here too:
/// "This file is not the reason" may not stand above it.
fn unseen(a: &Answer) -> Vec<&'static str> {
    let mut v = Vec::new();
    if a.book.macros {
        v.push("has.macros");
    }
    if a.book.power_query || a.book.connections > 0 {
        v.push("has.queries");
    }
    if a.size.iter().any(|p| p.kind == "data_model") {
        v.push("has.model");
    }
    const SLOW: [(&str, &str); 8] = [
        ("shared_workbook", "has.shared"),
        ("protected_structure", "has.protected"),
        ("many_hyperlinks", "has.hyperlinks"),
        ("many_lists", "has.lists"),
        ("many_comments", "has.comments"),
        ("many_styles", "has.styles"),
        ("asks_for_new_data_when_it_opens", "has.refresh"),
        ("page_view", "has.pages"),
    ];
    v.extend(SLOW.iter().filter(|x| !(x.1 == "has.refresh" && v.contains(&"has.queries")) && a.findings.iter().any(|f| f.id == x.0)).map(|x| x.1).collect::<Vec<_>>());
    v
}
fn far(a: &Answer) -> u64 {
    a.book.links.iter().filter(|l| matches!(l, LinkKind::Network | LinkKind::Web)).count() as u64
}

pub fn sentences(a: &Answer, t: &Tables, newer: Option<&Answer>) -> (View, Said) {
    let (view, mut said) = match each_change(a, t) {
        Some(s) => (View::AfterEachChange, s),
        None if matches!(a.open_code.felt, Felt::No | Felt::Hardly) || a.open_code.code == Code::NoFormulas => (View::Everything, not_slow(a)),
        None => (View::Everything, slow(a, t, newer)),
    };
    // Opening waits for the network. That is never only "good to know".
    if far(a) > 0 && !said.first.key.starts_with("ans.links") {
        said.then.push(Line::new("but.links").with("n", Value::Number(far(a))));
    }
    (view, said)
}

/// A sheet that is named and that nobody finds, because Excel does not show it.
fn hidden(a: &Answer, named: &[&ColumnAnswer], table: Option<u16>) -> Vec<Line> {
    let mut all: Vec<u16> = named.iter().map(|c| c.sheet).chain(table).collect();
    all.sort_unstable();
    all.dedup();
    let some = |very: bool| all.iter().copied().filter(|s| a.book.sheets.get(*s as usize).is_some_and(|x| x.hidden && x.very_hidden == very)).collect::<Vec<_>>();
    let (quiet, secret) = (some(false), some(true));
    let mut v = Vec::new();
    if !quiet.is_empty() {
        v.push(Line::new(if quiet.len() == 1 { "ans.hidden" } else { "ans.hidden.several" }).with("list", Value::Sheets(quiet)));
    }
    if !secret.is_empty() {
        v.push(Line::new("ans.hidden.very").with("list", Value::Sheets(secret)));
    }
    v
}

fn but(a: &Answer, again: bool, then: &mut Vec<Line>) {
    for w in a.but(again) {
        then.push(match w {
            "columns_with_unknown_time" => {
                let unknown: Vec<&ColumnAnswer> = a.columns.iter().filter(|c| if again { c.again.any() && c.again_verdict.part == Part::Unknown } else { c.verdict.part == Part::Unknown }).collect();
                Line::new("but.unknown").with("n", Value::Count("count.columns", widths(&unknown)))
            }
            "circles_with_rounds" => Line::new("but.circles"),
            _ => Line::new("but.rules"),
        });
    }
}

/// The second line of the card: how much of the time goes to the named columns, when they do the same kind of work.
fn card_share(a: &Answer, t: &Tables, named: &[&ColumnAnswer], again: bool) -> Option<Line> {
    let first = *named.first()?;
    let k = kind(a, t, first);
    if named.iter().any(|c| kind(a, t, c) != k) {
        return None;
    }
    let sure = named.iter().map(|c| if again { c.again_verdict.sure } else { c.verdict.sure }).min().unwrap_or(Sure::Low);
    let percent = named.iter().map(|c| share(a, c, again)).sum::<f64>() * 100.0;
    let key = form(widths(named), ["card.one", "card.one.block.pair", "card.one.block"]);
    Some(Line::new(key).with("share", Value::Share { percent, sure }).with("kind", Value::Text(word_of(k))))
}

/// The view "after each change", when it is the more important one: only when something is surely repeated, and somebody can feel it.
fn each_change(a: &Answer, t: &Tables) -> Option<Said> {
    let (all, again) = (a.open_code, a.again_code);
    let named = a.named(true);
    let surely = match again.code {
        Code::WhatIfTable => true,
        Code::OneColumn | Code::ColumnsTogether | Code::OneOfThese | Code::Spread => a.again.formulas > 0 && named.iter().all(|c| c.again.formulas > 0),
        _ => false,
    };
    if !surely || !(again.felt == Felt::Yes || again.felt == Felt::Perhaps && all.felt != Felt::Yes) {
        return None;
    }
    let sure = again.sure == Sure::High;
    let time = || whole(a, true);
    // "On a slow computer" needs a number for the slow one too. An estimate shows both ends already.
    let both = again.felt != Felt::Yes && a.basis() != Basis::Estimate && a.again_wall.hi.is_finite();
    let takes = |sure: &'static str, maybe: &'static str| if both { Line::new(maybe).with("time", time()).with("most", time()) } else { Line::new(sure).with("time", time()) };
    let mut then = Vec::new();
    let table = what_if(a).filter(|_| again.code == Code::WhatIfTable);
    let one_sheet = named.iter().all(|c| c.sheet == named[0].sheet);
    let first = if let Some(b) = table {
        let b = &a.beside[b];
        then.push(takes("ans.volatile.time.table", "ans.volatile.time.table.maybe").with("n", Value::Count("count.times", b.cells)));
        Line::new(if sure { "ans.volatile.table" } else { "ans.again.table" }).with("sheet", Value::Sheet(b.sheet))
    } else if !named.is_empty() && one_sheet && (named.len() == 1 || again.code == Code::ColumnsTogether || named.len() == 2 && widths(&named) == 2) {
        // Which of two is the slower one may be open. That both are repeated is not.
        let n = widths(&named);
        // Exactly one column starts all of it, and it is known which one.
        let start = match a.starts[..] {
            [(i, _)] if sure && n == 1 && width(&a.columns[i]) == 1 => Some(&a.columns[i]),
            _ => None,
        };
        if let Some(s) = start {
            let others: u64 = a.columns.iter().filter(|c| c.again.formulas > 0).map(width).sum::<u64>() - 1;
            then.push(match others {
                0 => takes("ans.volatile.time.alone", "ans.volatile.time.alone.maybe"),
                n => takes("ans.volatile.time", "ans.volatile.time.maybe").with("n", Value::Count("count.others", n)),
            });
            let alone = (s.sheet, s.col) == (named[0].sheet, named[0].col);
            Line::new(if alone { "ans.volatile.alone" } else { "ans.volatile" }).with("col", columns(&[s])).with("sheet", Value::Sheet(s.sheet))
        } else {
            then.push(takes("ans.again.time", "ans.again.time.maybe"));
            Line::new(form(n, ["ans.again", "ans.again.block.pair", "ans.again.block"])).with("col", columns(&named)).with("sheet", Value::Sheet(named[0].sheet))
        }
    } else {
        then.push(takes("ans.again.time", "ans.again.time.maybe"));
        Line::new("ans.again.many").with("n", Value::Number(a.again.formulas))
    };
    then.extend(hidden(a, &named, table.map(|b| a.beside[b].sheet)));
    if a.again.perhaps > 0 {
        then.push(Line::new("ans.again.perhaps").with("n", Value::Number(a.again.perhaps)));
    }
    but(a, true, &mut then);
    let mut card = vec![Line::new(if again.felt == Felt::Yes { "card.head.each" } else { "card.head.each.maybe" }).with("time", time())];
    match table {
        Some(_) => card.push(Line::new("card.table")),
        None if again.code != Code::Spread => card.extend(card_share(a, t, &named, true)),
        None => {}
    }
    Some(Said { not_the_reason: false, first: first.with("each", Value::Each), then, card, ask: Line::new("ask.start.slow").with("time", everything(a)) })
}

/// The formulas are not the reason, or most probably not. Is it something else in the file?
fn not_slow(a: &Answer) -> Said {
    let said = |first: Line, then: Vec<Line>, card: Line| Said { not_the_reason: false, first, then, card: vec![Line::new("card.head.fast"), card], ask: Line::new("ask.start.heavy") };
    let counted = || vec![Line::new("ans.heavy.text")];
    let open: u64 = a.size.iter().map(|s| s.unpacked).sum();
    let empty: u64 = a.findings.iter().filter(|f| f.id == "empty_cells_at_the_end").map(|f| f.unpacked).sum();
    let other = unseen(a);
    if let Some((f, s)) = finding(a, "copied_colour_rules").and_then(|f| Some((f, f.sheet?))) {
        let n = || Value::Count("heavy.rules", f.count);
        return said(Line::new("ans.heavy").with("sheet", Value::Sheet(s)).with("n", n()), counted(), Line::new("card.heavy").with("n", n()));
    }
    if a.again_code.code == Code::PerhapsColourRules {
        let dear = a.beside.iter().filter(|b| b.kind == "colour_rules").max_by(|x, y| x.work.hi.total_cmp(&y.work.hi));
        return said(Line::new("ans.rules").with("sheet", Value::Sheet(dear.map_or(0, |b| b.sheet))), vec![Line::new("ans.rules.text")], Line::new("card.rules"));
    }
    if let Some(f) = finding(a, "many_drawings") {
        let with = |l: Line| drawings(l, f);
        return said(with(Line::new("ans.heavy.file")), counted(), with(Line::new("card.heavy.file")));
    }
    if let Some(f) = finding(a, "dead_names") {
        return said(Line::new("ans.names").with("n", Value::Number(f.count)), counted(), Line::new("card.names").with("n", Value::Number(f.count)));
    }
    if far(a) > 0 {
        let first = match a.book.links.len() as u64 {
            1 => Line::new("ans.links.one"),
            n => Line::new("ans.links").with("n", Value::Number(n)),
        };
        return said(first, vec![Line::new("also.links.test")], Line::new("card.links"));
    }
    if empty > open / 2 {
        let with = |l: Line| l.with("open", Value::Bytes(open)).with("part", Value::Bytes(empty));
        return said(Line::new("ans.empty"), vec![with(Line::new("ans.empty.text"))], with(Line::new("card.empty")));
    }
    if a.bytes > MANY_BYTES || open > MANY_BYTES_OPEN {
        let size = Line::new("size.text").with("size", Value::Bytes(a.bytes)).with("open", Value::Bytes(open));
        return said(Line::new("ans.big"), vec![size], Line::new("card.big").with("size", Value::Bytes(a.bytes)));
    }
    let list = || Value::Texts(other.clone());
    let also = || (!other.is_empty()).then(|| Line::new("ans.fine.but").with("list", list()));
    if a.not_read > 0 {
        return Said { ask: Line::new("ask.start.unknown"), ..said(Line::new("ans.fine.partly"), also().into_iter().collect(), Line::new("card.partly")) };
    }
    let hardly = a.open_code.felt == Felt::Hardly;
    if hardly || !other.is_empty() {
        let mut then = Vec::new();
        if hardly {
            then.push(Line::new("ans.hardly.text").with("most", everything(a)));
        }
        then.extend(also());
        let rest = if other.is_empty() { Line::new("card.hardly") } else { Line::new("card.rest").with("list", list()) };
        let [first, head, ask] = if hardly { ["ans.hardly", "card.head.hardly", "ask.start.hardly"] } else { ["ans.fine.rest", "card.head.rest", "ask.start.rest"] };
        let ask = if hardly { Line::new(ask) } else { Line::new(ask).with("list", list()) };
        return Said { not_the_reason: false, first: Line::new(first), then, card: vec![Line::new(head), rest], ask };
    }
    let [first, then, card, ask] =
        if a.open_code.code == Code::NoFormulas { ["ans.none", "ans.none.text", "card.none", "ask.start.none"] } else { ["ans.fine", "ans.fine.text", "card.fine", "ask.start"] };
    Said { not_the_reason: true, first: Line::new(first), then: vec![Line::new(then)], card: vec![Line::new("card.head.fine"), Line::new(card)], ask: Line::new(ask) }
}
/// `heavy.drawings` stands inside `{n}` and has two holes of its own.
pub fn drawings(l: Line, f: &Finding) -> Line {
    let l = l.with("a", Value::Number(f.count));
    match more(f, "hidden") {
        0 => l.with("n", Value::Text("heavy.drawings.seen")),
        m => l.with("n", Value::Text("heavy.drawings")).with("m", Value::Number(m)),
    }
}

/// Are the named columns searches or conditions, on one sheet? Only then can a new program be so much quicker that the file is asked a second time.
pub fn searches_named(a: &Answer) -> bool {
    let named = a.named(false);
    matches!(a.open_code.felt, Felt::Yes | Felt::Perhaps)
        && matches!(a.open_code.code, Code::OneColumn | Code::ColumnsTogether)
        && named.iter().all(|c| matches!(c.why, Why::Search | Why::Compare) && c.sheet == named[0].sheet)
}
fn without_index(a: &Answer, t: &Tables) -> bool {
    a.named(false).iter().all(|c| index_known(t, if c.why == Why::Search { P::SinceSearch } else { P::SinceCompare }, a.program) == Some(false))
}

/// Somebody may wait for the formulas.
fn slow(a: &Answer, t: &Tables, newer: Option<&Answer>) -> Said {
    let named = a.named(false);
    let (felt, code, n) = (a.open_code.felt, a.open_code.code, widths(&named));
    let sure = a.open_code.sure == Sure::High;
    let mut then: Vec<Line> = Vec::new();
    let mut card = vec![Line::new(if felt == Felt::Yes { "card.head" } else { "card.head.maybe" }).with("time", everything(a))];
    let mut ask = Line::new("ask.start.slow").with("time", everything(a));
    let on = |l: Line, c: &[&ColumnAnswer]| l.with("col", columns(c)).with("sheet", Value::Sheet(c[0].sheet));
    let one_sheet = named.iter().all(|c| c.sheet == named[0].sheet);
    let clear = matches!(code, Code::OneColumn | Code::ColumnsTogether) && one_sheet && !named.is_empty();

    if let Some(new) = newer.filter(|x| x.open_code.code == Code::NotTheFormulas && clear && searches_named(a) && without_index(a, t)) {
        let keys = if felt == Felt::Yes { ["ans.old", "ans.old.block.pair", "ans.old.block"] } else { ["ans.old.maybe", "ans.old.maybe.block.pair", "ans.old.maybe.block"] };
        then.push(Line::new("ans.old.time").with("time", everything(a)).with("new", everything(new)));
        then.extend(hidden(a, &named, None));
        but(a, false, &mut then);
        card.extend(card_share(a, t, &named, false));
        return Said { not_the_reason: false, first: on(Line::new(form(n, keys)), &named), then, card, ask };
    }

    let mut says_unknown = false;
    let first = match code {
        _ if clear && sure => on(Line::new(form(n, ["ans.one", "ans.block.pair", "ans.block"])), &named).with("wait", Value::Wait),
        _ if clear => on(Line::new(form(n, ["ans.likely", "ans.likely.block.pair", "ans.likely.block"])), &named).with("wait", Value::Wait),
        Code::ColumnsTogether => Line::new("ans.together").with("wait", Value::Wait).with("n", Value::Number(n)),
        Code::OneOfThese if named.len() == 1 => on(Line::new(form(n, ["ans.look", "ans.look.block.pair", "ans.look.block"])), &named),
        // The texts for two speak of two single columns.
        Code::OneOfThese if named.len() == 2 && n == 2 => {
            let (x, y) = (named[0], named[1]);
            let both = named.iter().all(|c| c.verdict.proof == "noticeable_even_in_the_cheap_case") && about(a, y, false) >= BOTH * about(a, x, false);
            if !both {
                then.push(Line::new("ans.either.why"));
            }
            let l = on(Line::new(if both { "ans.two" } else { ["ans.either", "ans.either.same"][one_sheet as usize] }), &[x]).with("wait", Value::Wait).with("col2", columns(&[y]));
            if both || !one_sheet {
                l.with("sheet2", Value::Sheet(y.sheet))
            } else {
                l
            }
        }
        Code::OneOfThese => {
            then.push(Line::new("ans.several.why"));
            Line::new("ans.several").with("wait", Value::Wait).with("n", Value::Number(n))
        }
        Code::NotKnown => {
            says_unknown = true;
            card = vec![Line::new("card.head.unknown")];
            ask = Line::new("ask.start.unknown");
            // Can the columns whose time is known make somebody wait? Then "they are fast" would not be true.
            let rest: f64 = a.columns.iter().filter(|c| c.verdict.part != Part::Unknown).map(|c| seconds(c.work, c.par, a).hi).sum();
            let perhaps = rest * 1e9 >= a.machine.waiting || a.columns.iter().any(|c| c.verdict.part == Part::Candidate);
            Line::new(if perhaps { "ans.unknown.perhaps" } else { "ans.unknown" }).with("n", Value::Count("count.columns", n))
        }
        Code::WhatIfTable => {
            card.push(Line::new("card.table"));
            let sheet = Value::Sheet(what_if(a).map_or(0, |b| a.beside[b].sheet));
            if a.book.calc.mode == Mode::Automatic {
                Line::new("ans.again.table").with("each", Value::Each).with("sheet", sheet)
            } else {
                Line::new("ans.table").with("sheet", sheet)
            }
        }
        _ => {
            if let Some((k, all)) = a.common().first().filter(|k| k.share.lo >= 0.5).and_then(|k| Some((common_kind(a, t, k)?, k.columns))) {
                then.push(Line::new("ans.spread.kind").with("kind", Value::Text(k)).with("n", Value::Count("count.columns", all)));
            }
            Line::new("ans.spread").with("wait", Value::Wait).with("n", Value::Count("count.columns", a.columns.iter().map(width).sum()))
        }
    };
    if code != Code::NotKnown {
        then.push(how_long(a, &named, clear));
        // Has the first sentence spoken of exactly one sheet?
        let one = one_sheet && !named.is_empty() && first.with.iter().any(|w| w.0 == "sheet");
        then.extend(change(a, one.then(|| named[0].sheet)));
        if clear || code == Code::OneOfThese {
            card.extend(card_share(a, t, &named, false));
        }
    }
    then.extend(hidden(a, &named, (code == Code::WhatIfTable).then(|| what_if(a)).flatten().map(|b| a.beside[b].sheet)));
    let from = then.len();
    but(a, false, &mut then);
    if says_unknown {
        // The first sentence has said it already.
        let kept: Vec<Line> = then.drain(from..).filter(|l| l.key != "but.unknown").collect();
        then.extend(kept);
    }
    Said { not_the_reason: false, first, then, card, ask }
}
/// All these columns do the same kind of work. When our words for them differ, nothing is said.
fn common_kind(a: &Answer, t: &Tables, k: &engine_core::answer::Common) -> Option<&'static str> {
    let mut all = a.columns.iter().filter(|c| (c.why, c.func, c.grow) == (k.why, k.func, k.grow)).map(|c| kind(a, t, c));
    let first = all.next()?;
    all.all(|k| k == first).then(|| word_of(first))
}

/// The second sentence.
fn how_long(a: &Answer, named: &[&ColumnAnswer], clear: bool) -> Line {
    let whole = everything(a);
    let unknown = a.columns.iter().any(|c| c.verdict.part == Part::Unknown);
    if a.open_code.felt != Felt::Yes {
        // An estimate shows both ends already, and without an upper border there is no "up to".
        return if a.basis() == Basis::Estimate || a.total_wall.hi.is_infinite() {
            Line::new("ans.time.spread").with("time", whole)
        } else {
            Line::new("ans.time.maybe").with("time", whole.clone()).with("most", whole)
        };
    }
    if !clear {
        return Line::new("ans.time.spread").with("time", whole);
    }
    let n = widths(named);
    if !unknown && named.iter().map(|c| share(a, c, false)).sum::<f64>() >= ALMOST_ALL {
        return Line::new(form(n, ["ans.time.all", "ans.time.all.block.pair", "ans.time.all.block"])).with("time", whole);
    }
    let part = sum_of(named.iter().map(|c| seconds(c.work, c.par, a)), named.iter().map(|c| about(a, c, false)).sum());
    Line::new(form(n, ["ans.time", "ans.time.block.pair", "ans.time.block"])).with("time", whole).with("part", part)
}

/// What one typed number starts, when Excel calculates at once. `named`: the sheet of which the first sentence has spoken.
fn change(a: &Answer, named: Option<u16>) -> Option<Line> {
    if a.book.calc.mode == Mode::Manual {
        return None;
    }
    let best = |x: &engine_core::answer::Typing| x.sums.iter().map(|s| s.1.cost).max_by(|x, y| x.middle().total_cmp(&y.middle())).unwrap_or_default();
    let x = a.typing.iter().max_by(|x, y| best(x).middle().total_cmp(&best(y).middle()))?;
    let (cost, all) = (best(x), a.total.middle());
    let part = if all > 0.0 { cost.middle() / all } else { 0.0 };
    let here = named == Some(x.sheet);
    let line = |keys: [&'static str; 2]| {
        let l = Line::new(keys[!here as usize]).with("col", Value::Columns(vec![(x.sheet, x.col, x.col)]));
        if here {
            l
        } else {
            l.with("sheet", Value::Sheet(x.sheet))
        }
    };
    if part >= ALMOST_ALL_AGAIN {
        return Some(line(["ans.change.most", "ans.change.most.sheet"]));
    }
    // "Up to less than one second" is no sentence, and "up to 3 to 25 seconds" neither.
    let some = part.min(1.0) * a.about_all(false);
    if some < 1.0 || a.basis() == Basis::Estimate {
        return None;
    }
    let s = seconds(cost, ANY, a);
    Some(line(["ans.change", "ans.change.sheet"]).with("time", Value::Time(Time { least: s.lo, about: some, most: known(s.hi) })))
}

/// How each column stands out: when everything is calculated, and after each change.
pub fn marks(a: &Answer, not_the_reason: bool) -> Vec<(Mark, Mark)> {
    // Whoever reads "this file is not the reason" must not find a column that stands out, in neither view.
    if not_the_reason {
        return vec![(Mark::None, Mark::None); a.columns.len()];
    }
    let one = |c: &ColumnAnswer, again: bool| {
        let (said, v) = if again { (a.again_code, &c.again_verdict) } else { (a.open_code, &c.verdict) };
        let any = !again || c.again.any();
        match (said.code, v.part) {
            (Code::NotTheFormulas | Code::NoFormulas | Code::Nothing | Code::OnlyWhenAsked | Code::PerhapsColourRules, _) => Mark::None,
            _ if !any => Mark::None,
            (_, Part::Unknown) => Mark::Unknown,
            (_, Part::Main) | (Code::OneOfThese, Part::Candidate) => Mark::Worst,
            (_, Part::Candidate) if share(a, c, again) >= STANDS_OUT => Mark::Slow,
            _ => Mark::None,
        }
    };
    a.columns.iter().map(|c| (one(c, false), one(c, true))).collect()
}
