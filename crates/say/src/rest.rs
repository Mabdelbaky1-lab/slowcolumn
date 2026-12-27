//! What makes the file big, which formulas read which sheet, and what else is in the file.

use crate::first::{drawings, finding, more};
use crate::{Line, Value};
use alloc::{collections::BTreeSet, vec::Vec};
use engine_core::answer::{Answer, SizePart};
use engine_core::table::Tables;

/// Functions that Excel 2016 and 2019 do not know.
const NEWER: &str = include_str!("../newer.tsv");

fn unknown_to_old(name: &str) -> bool {
    NEWER.lines().filter(|l| !l.starts_with('#')).any(|l| l.split('\t').next() == Some(name))
}

type Row = (Line, u64, u64, Option<Line>);

/// The largest first, "everything else" last. Parts under two percent go into it.
pub fn big(a: &Answer) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    let mut rest = (0, 0);
    let put = |rows: &mut Vec<Row>, name: Line, bytes: u64, open: u64, todo: Option<Line>| match rows.iter_mut().find(|r| r.0 == name) {
        Some(r) => {
            r.1 += bytes;
            r.2 += open;
        }
        None => rows.push((name, bytes, open, todo)),
    };
    let twice = finding(a, "same_pivot_data_twice").is_some();
    for p in &a.size {
        let SizePart { sheet, packed, unpacked, .. } = *p;
        let line = Line::new;
        match (p.kind, sheet) {
            ("cells", Some(s)) => {
                let tail = a.findings.iter().find(|f| f.id == "empty_cells_at_the_end" && f.sheet == Some(s));
                let (tp, tu) = tail.map_or((0, 0), |f| (f.packed.min(packed), f.unpacked.min(unpacked)));
                put(&mut rows, line("size.data").with("sheet", Value::Sheet(s)), packed - tp, unpacked - tu, Some(line("size.data.do")));
                if let Some(f) = tail {
                    let todo = line("size.empty.do.all").with("rows", Value::Rows(s, more(f, "last_real_row") as u32 + 1, more(f, "last_used_row") as u32)).with("error", Value::Fixed("#REF!"));
                    put(&mut rows, line("size.empty").with("sheet", Value::Sheet(s)), tp, tu, Some(todo));
                }
            }
            (kind, _) => {
                let (key, todo) = match kind {
                    "texts" => ("size.texts", None),
                    "formats" => ("size.formats", None),
                    "pictures" => ("size.picture.all", Some("size.picture.do")),
                    "drawings" | "controls" => ("size.drawings.all", finding(a, "many_drawings").filter(|f| more(f, "hidden") > 0).map(|_| "heavy.drawings.do")),
                    "charts" => ("size.charts", None),
                    "comments" => ("size.comments.all", None),
                    "links" => ("size.links", None),
                    "data_model" => ("size.model", None),
                    "queries" => ("size.queries", None),
                    "embedded_files" => ("size.embedded", None),
                    "macros" => ("size.macros", None),
                    "printer_settings" => ("size.printer", None),
                    "shared_history" => ("size.history", None),
                    "names_and_settings" => ("size.names", None),
                    "pivot_data" if twice => ("size.pivot", Some("size.pivot.do")),
                    "pivot_data" => ("size.pivot.data", None),
                    _ => {
                        rest = (rest.0 + packed, rest.1 + unpacked);
                        continue;
                    }
                };
                put(&mut rows, line(key), packed, unpacked, todo.map(line));
            }
        }
    }
    rows.retain(|r| {
        let small = r.1 * 50 < a.bytes;
        if small {
            rest = (rest.0 + r.1, rest.1 + r.2);
        }
        !small
    });
    rows.sort_by(|x, y| y.1.cmp(&x.1).then(y.2.cmp(&x.2)));
    if rest.1 > 0 {
        rows.push((Line::new("size.rest"), rest.0, rest.1, None));
    }
    rows
}

/// One line for each sheet, in the order of the tabs, then what this list does not see.
pub fn sheets(a: &Answer) -> Vec<Line> {
    let mut v: Vec<Line> = a
        .read_by
        .iter()
        .map(|by| {
            if by.is_empty() {
                Line::new("who.none")
            } else {
                Line::new("who.by").with("n", Value::Count("say.formulas", by.values().sum())).with("list", Value::Sheets(by.keys().copied().collect()))
            }
        })
        .collect();
    let blind = a.book.macros || a.columns.iter().any(|c| c.blind);
    v.push(Line::new(if blind { "who.unsure" } else { "who.note" }));
    v
}

/// "Not the reason, but good to know". `first`: what the first sentence has said already does not come again.
pub fn also(a: &Answer, t: &Tables, first: &str) -> Vec<(Line, Line)> {
    let mut v: Vec<(Line, Line)> = Vec::new();
    let line = Line::new;
    let n = |key: &'static str, n: u64| Line::new(key).with("n", Value::Number(n));
    for f in &a.findings {
        let on = |l: Line| l.with("sheet", Value::Sheet(f.sheet.unwrap_or(0)));
        v.push(match f.id {
            // With the first sentence `ans.heavy` one sheet was named. Others can have the same.
            "copied_colour_rules" if first != "ans.heavy" || finding(a, f.id).is_some_and(|x| x.sheet != f.sheet) => {
                (on(line("heavy.rules.for")).with("n", Value::Count("heavy.rules", f.count)).with("m", Value::Number(more(f, "different"))), line("heavy.rules.why"))
            }
            "many_drawings" if first != "ans.heavy.file" => {
                let key = if more(f, "hidden") > 0 { "heavy.drawings" } else { "heavy.drawings.seen" };
                let l = drawings(line(key), f);
                let own = Line { key, with: l.with.into_iter().filter(|w| w.0 != "n").collect() };
                (own, line(if key == "heavy.drawings" { "heavy.drawings.do" } else { "ans.heavy.text" }))
            }
            "dead_names" if first != "ans.names" => (n("also.names", f.count), names_help(f)),
            "page_view" => (on(line("also.view")), line("out.view.do")),
            "many_hyperlinks" => (on(n("also.hyperlinks", f.count)), line("also.hyperlinks.do")),
            "many_lists" => (on(n("also.lists", f.count)), line("also.lists.do")),
            "same_picture_twice" => (line("size.same.picture").with("n", Value::Count("count.times", f.count)), line("size.same.do")),
            "same_file_twice" => (line("size.same.file").with("n", Value::Count("count.times", f.count)), line("size.same.do")),
            "many_styles" if more(f, "named") >= 1000 => (n("also.styles", more(f, "named")), line("also.styles.do")),
            "many_styles" => (n("also.formats", more(f, "cell_formats")), line("also.formats.do")),
            "many_comments" => (n("also.comments", f.count), line("also.comments.do")),
            "protected_structure" => (line("also.protected"), line("also.protected.do")),
            "shared_workbook" => (line("also.shared"), line("also.shared.do")),
            "calculates_everything_at_every_change" => (line("also.every"), line("also.every.do").with("rule", Value::Fixed("ThisWorkbook.ForceFullCalculation = False"))),
            "one_core_only" => (line("also.onecore"), line("also.onecore.do")),
            "rounds_like_displayed" => (line("also.rounds"), line("also.rounds.do")),
            "circles_are_allowed" => (line("also.circles"), line("also.circles.do")),
            "other_workbooks" if !first.starts_with("ans.links") => (n("also.links", f.count), line("also.links.do")),
            "asks_for_new_data_when_it_opens" => (line("also.refresh"), line("also.refresh.do")),
            _ => continue,
        });
    }
    let secret: Vec<u16> = (0..a.book.sheets.len() as u16).filter(|s| a.book.sheets[*s as usize].very_hidden).collect();
    if !secret.is_empty() {
        v.push((line("also.sheets").with("list", Value::Sheets(secret)), line("also.sheets.do")));
    }
    let formulas: u64 = a.cells.iter().map(|c| c.formulas).sum();
    if formulas > 0 && a.cells.iter().map(|c| c.no_result).sum::<u64>() == formulas {
        v.push((line("also.noresults"), line("also.noresults.do")));
    }
    if formulas > 0 && a.book.calc.full_on_load {
        v.push((line("also.full"), line("also.full.do")));
    }
    let newer: BTreeSet<&'static str> = a.columns.iter().flat_map(|c| &c.functions).map(|f| t.functions[*f as usize].name).filter(|n| unknown_to_old(n)).collect();
    if !newer.is_empty() {
        v.push((line("also.newer").with("list", Value::Functions(newer.into_iter().collect())), line("also.newer.do")));
    }
    v
}
/// The list of names in Excel does not show the hidden ones.
pub fn names_help(f: &engine_core::answer::Finding) -> Line {
    if more(f, "hidden") > 0 {
        Line::new("also.names.hidden").with("line", Value::Fixed("For Each n In ActiveWorkbook.Names: n.Visible = True: Next"))
    } else {
        Line::new("also.names.do")
    }
}
