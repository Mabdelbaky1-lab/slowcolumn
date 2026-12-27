//! The part "say" of the report. The form of every piece stands in report.schema.json: `say`, `line` and `value`.

use crate::{About, Advice, Line, Mark, Offer, Talk, Value, View};
use alloc::{format, string::String};
use engine_core::answer::Answer;
use engine_core::formula::column_name;
use engine_core::report::Json;

/// `1!C` as everywhere in the report, and `1!C:G` for neighbours that are joined.
fn place(sheet: u16, from: u32, to: u32) -> String {
    let one = format!("{}!{}", sheet + 1, column_name(from));
    if to > from {
        format!("{one}:{}", column_name(to))
    } else {
        one
    }
}
fn id(a: &Answer, column: usize) -> String {
    let c = &a.columns[column];
    place(c.sheet, c.col, c.col)
}

fn value(v: &Value, a: &Answer, j: &mut Json) {
    j.open('{');
    match v {
        Value::Sheet(s) => j.key("sheet").int(*s as u64 + 1),
        Value::Columns(all) => {
            j.key("columns").open('[');
            all.iter().for_each(|c| j.text(&place(c.0, c.1, c.2)));
            j.close(']');
        }
        Value::Cell(s, c, r) => {
            j.key("cell").text(&format!("{}{}", column_name(*c), r));
            j.key("sheet").int(*s as u64 + 1);
        }
        Value::Time(t) => {
            j.key("least").num(t.least);
            j.key("about").num(t.about);
            j.key("most").num(t.most.unwrap_or(f64::INFINITY));
        }
        Value::Share { percent, sure } => {
            j.key("percent").num(*percent);
            j.key("sure").text(sure.word());
        }
        Value::Count(k, n) => {
            j.key("count").text(k);
            j.key("n").int(*n);
        }
        Value::Number(n) => j.key("n").int(*n),
        Value::Bytes(n) => j.key("bytes").int(*n),
        Value::Text(k) => j.key("text").text(k),
        Value::Texts(all) => {
            j.key("texts").open('[');
            all.iter().for_each(|k| j.text(k));
            j.close(']');
        }
        Value::Fixed(s) => j.key("fixed").text(s),
        Value::Functions(all) => j.key("fixed").text(&all.join(", ")),
        Value::Sheets(all) => {
            j.key("sheets").open('[');
            all.iter().for_each(|s| j.int(*s as u64 + 1));
            j.close(']');
        }
        Value::Rows(s, from, to) => {
            j.key("rows").open('[');
            j.int(*from as u64);
            j.int(*to as u64);
            j.close(']');
            j.key("sheet").int(*s as u64 + 1);
        }
        Value::Formula(c) => j.key("formula").text(&id(a, *c as usize)),
        Value::Wait => j.key("wait").yes(true),
        Value::Each => j.key("each").yes(true),
    }
    j.close('}');
}

fn line(l: &Line, a: &Answer, j: &mut Json) {
    j.open('{');
    j.key("key").text(l.key);
    j.key("with").open('{');
    for (hole, v) in &l.with {
        j.key(hole);
        value(v, a, j);
    }
    j.close('}');
    j.close('}');
}
fn lines(name: &str, all: &[Line], a: &Answer, j: &mut Json) {
    j.key(name).open('[');
    all.iter().for_each(|l| line(l, a, j));
    j.close(']');
}
fn one(name: &str, l: &Line, a: &Answer, j: &mut Json) {
    j.key(name);
    line(l, a, j);
}

impl Mark {
    pub fn word(&self) -> &'static str {
        match self {
            Mark::None => "none",
            Mark::Worst => "worst",
            Mark::Slow => "slow",
            Mark::Unknown => "unknown",
        }
    }
}
impl View {
    pub fn word(&self) -> &'static str {
        match self {
            View::Everything => "everything",
            View::AfterEachChange => "after_each_change",
        }
    }
}

fn advice(x: &Advice, a: &Answer, j: &mut Json) {
    j.open('{');
    match x.about {
        About::Column(c) => j.key("column").text(&id(a, c)),
        About::Beside(b) => j.key("sheet").int(a.beside[b].sheet as u64 + 1),
    }
    j.key("kind").text(x.kind);
    one("title", &x.title, a, j);
    lines("why", &x.why, a, j);
    if let Some(l) = &x.warn {
        one("warn", l, a, j);
    }
    let (word, more) = match &x.offer {
        Offer::Formula => ("formula", None),
        Offer::Unproven => ("unproven", None),
        Offer::Broken => ("broken", None),
        Offer::Help(l) => ("help", Some(l)),
        Offer::None(l) => ("none", Some(l)),
    };
    j.key("offer").open('{');
    j.key("is").text(word);
    if let Some(l) = more {
        one("line", l, a, j);
    }
    j.close('}');
    for (name, all) in [("how", &x.how), ("checked", &x.checked), ("broken", &x.broken), ("later", &x.later), ("sure", &x.sure)] {
        lines(name, all, a, j);
    }
    j.close('}');
}

/// Writes `"say": { … }` into the report. `a` is the answer that `talk` was made from: the pointers become `1!C` with it.
pub fn write(t: &Talk, a: &Answer, j: &mut Json) {
    j.key("say").open('{');
    j.key("view").text(t.view.word());
    j.key("not_the_reason").yes(t.not_the_reason);
    lines("notes", &t.notes, a, j);
    one("first", &t.first, a, j);
    lines("then", &t.then, a, j);
    lines("card", &t.card, a, j);
    one("ask", &t.ask, a, j);
    j.key("own").open('{');
    j.key("about").num(t.own.about);
    j.key("most").num(t.own.most.unwrap_or(f64::INFINITY));
    j.close('}');
    // Only the columns that stand out. Every other one is "none" in both views.
    j.key("marks").open('[');
    for (i, (all, again)) in t.marks.iter().enumerate().filter(|(_, m)| **m != (Mark::None, Mark::None)) {
        j.open('{');
        j.key("column").text(&id(a, i));
        j.key("everything").text(all.word());
        j.key("after_each_change").text(again.word());
        j.close('}');
    }
    j.close(']');
    if let Some(l) = &t.times {
        one("times", l, a, j);
    }
    j.key("advice").open('[');
    t.advice.iter().for_each(|x| advice(x, a, j));
    j.close(']');
    j.key("big").open('[');
    for (name, bytes, unpacked, todo) in &t.big {
        j.open('{');
        one("name", name, a, j);
        j.key("bytes").int(*bytes);
        j.key("unpacked").int(*unpacked);
        if let Some(l) = todo {
            one("todo", l, a, j);
        }
        j.close('}');
    }
    j.close(']');
    j.key("also").open('[');
    for (title, text) in &t.also {
        j.open('{');
        one("title", title, a, j);
        one("text", text, a, j);
        j.close('}');
    }
    j.close(']');
    lines("sheets", &t.sheets, a, j);
    j.close('}');
}
