//! Which sentence is true? This crate looks at one answer of the engine and chooses: the first sentence, the second one, the lines of the card,
//! the question for the IT team, the marks in the picture and the advice for each column. The page and the command line both take what stands here,
//! so they cannot say different things.
//!
//! It never holds a word of a person. Everything out of the file is a pointer: sheet 2, columns C to G, the cell F812.
#![cfg_attr(not(any(test, feature = "words")), no_std)]
#![forbid(unsafe_code)]
extern crate alloc;

use alloc::vec::Vec;
use engine_core::answer::{Answer, Basis, Sure};
use engine_core::book::Version;
use engine_core::table::Tables;

mod advice;
mod first;
mod rest;
mod write;
pub use advice::unknown;
pub use rest::names_help;
pub use write::write;
#[cfg(any(test, feature = "words"))]
pub mod words;

/// How a column stands out in the picture.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mark {
    None,
    Worst,
    Slow,
    Unknown,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    Everything,
    AfterEachChange,
}

/// What goes into a hole of a text. The JSON form stands behind each one; `value` in report.schema.json describes the same.
#[derive(Clone, PartialEq, Debug)]
pub enum Value {
    /// `{"sheet":2}`. The first sheet is 0 here and 1 in the report.
    Sheet(u16),
    /// `{"columns":["1!C","1!E:G"]}`. Sheet, from, to; neighbours are joined.
    Columns(Vec<(u16, u32, u32)>),
    /// `{"cell":"F812","sheet":1}`. Sheet, column, row.
    Cell(u16, u32, u32),
    /// `{"least":0.1,"about":0.4,"most":10}`
    Time(Time),
    /// `{"percent":62.1,"sure":"sure"}`
    Share { percent: f64, sure: Sure },
    /// `{"count":"count.columns","n":2}`: a text with the forms .one .two .few .many .other
    Count(&'static str, u64),
    /// `{"n":20400}`
    Number(u64),
    /// `{"bytes":5600000}`
    Bytes(u64),
    /// `{"text":"kind.grow"}`: another key of texts.csv. When that text has holes too, their values stand in the same line, under other names.
    Text(&'static str),
    /// `{"texts":["has.macros","has.queries"]}`
    Texts(Vec<&'static str>),
    /// `{"fixed":"* ? ~"}`: signs, and names of built-in functions
    Fixed(&'static str),
    /// `{"fixed":"FILTER, XLOOKUP"}`: several names of built-in functions
    Functions(Vec<&'static str>),
    /// `{"sheets":[1,3]}`
    Sheets(Vec<u16>),
    /// `{"rows":[402,30001],"sheet":6}`: whole rows. Sheet, from, to.
    Rows(u16, u32, u32),
    /// `{"formula":"1!C"}`: the page takes it from `columns[]`. The number is the place in `Answer::columns`.
    Formula(u32),
    /// `{"wait":true}`: the words follow `felt` and the time that the person has typed
    Wait,
    /// `{"each":true}`: the same after every change
    Each,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Time {
    pub least: f64,
    pub about: f64,
    /// `None`: nobody can know it.
    pub most: Option<f64>,
}
/// One sentence: a key of texts.csv, and a value for each hole in it.
#[derive(Clone, PartialEq, Debug)]
pub struct Line {
    pub key: &'static str,
    pub with: Vec<(&'static str, Value)>,
}
impl Line {
    pub fn new(key: &'static str) -> Line {
        Line { key, with: Vec::new() }
    }
    pub fn with(mut self, hole: &'static str, value: Value) -> Line {
        self.with.push((hole, value));
        self
    }
}

pub enum Offer {
    /// Another formula stands in `better.write` of the column.
    Formula,
    /// It is known, but the real program has not confirmed it yet.
    Unproven,
    /// A condition does not hold: `broken` says which.
    Broken,
    /// No formula, but help in words.
    Help(Line),
    /// Nothing, and the reason.
    None(Line),
}
/// What an advice speaks about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum About {
    /// The place in `Answer::columns`.
    Column(usize),
    /// A what-if table stands in no column of formulas. The place in `Answer::beside`.
    Beside(usize),
}
pub struct Advice {
    pub about: About,
    pub kind: &'static str,
    pub title: Line,
    pub why: Vec<Line>,
    pub warn: Option<Line>,
    pub offer: Offer,
    pub how: Vec<Line>,
    pub checked: Vec<Line>,
    pub broken: Vec<Line>,
    pub later: Vec<Line>,
    pub sure: Vec<Line>,
}
pub struct Talk {
    pub view: View,
    /// "This file is not the reason" may stand on the page and on the card exactly when this is true.
    pub not_the_reason: bool,
    pub notes: Vec<Line>,
    pub first: Line,
    pub then: Vec<Line>,
    /// One or two lines. Their keys begin with "card.", and no value points into the file by name.
    pub card: Vec<Line>,
    /// The first line of the question for the IT team.
    pub ask: Line,
    pub own: Own,
    /// One pair for each of `Answer::columns`, in the same order: everything, after each change.
    pub marks: Vec<(Mark, Mark)>,
    /// Where the times come from. `None`: nothing is calculated, so there are none.
    pub times: Option<Line>,
    pub advice: Vec<Advice>,
    /// Name, bytes in the file, bytes when it is read, what to do about it.
    pub big: Vec<(Line, u64, u64, Option<Line>)>,
    pub also: Vec<(Line, Line)>,
    pub sheets: Vec<Line>,
}

/// What the field "How long does Excel need?" has to know.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Own {
    pub about: f64,
    pub most: Option<f64>,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Typed {
    Nothing,
    Bad,
    Fits { scale: f64 },
    TooLong,
}
/// The seconds that a person has measured: do they fit to this file? Then all our times are multiplied by `scale`.
pub fn own(o: &Own, typed: Option<f64>) -> Typed {
    match typed {
        None => Typed::Nothing,
        Some(s) if !(1.0..=86_400.0).contains(&s) => Typed::Bad,
        Some(s) if o.most.is_some_and(|most| s > most) => Typed::TooLong,
        // Without a time of our own there is nothing that could be multiplied.
        Some(_) if o.about.is_nan() || o.about <= 0.0 => Typed::TooLong,
        Some(s) => Typed::Fits { scale: s / o.about },
    }
}

/// The whole conversation about one file. `newer`: the same file, asked for a new program, when `needs_a_second_look` wanted it.
pub fn talk(a: &Answer, t: &Tables, newer: Option<&Answer>) -> Talk {
    let (view, said) = first::sentences(a, t, newer);
    let marks = first::marks(a, said.not_the_reason);
    Talk {
        view,
        not_the_reason: said.not_the_reason,
        notes: first::notes(a),
        own: first::own_time(a),
        times: match a.basis() {
            Basis::Measured => Some(Line::new("ans.calculated")),
            Basis::Partly => Some(Line::new("ans.calculated.partly")),
            Basis::Estimate => Some(Line::new("ans.calculated.estimate")),
            Basis::Nothing => None,
        },
        advice: advice::all(a, t, view, &marks),
        big: rest::big(a),
        also: rest::also(a, t, said.first.key),
        sheets: rest::sheets(a),
        first: said.first,
        then: said.then,
        card: said.card,
        ask: said.ask,
        marks,
    }
}

/// An old program has no index for searches, a new one has: then the file is asked a second time for the new one. `chosen`: the person has named a program.
/// The exact border stands in the table of prices, and `talk` looks there. Here it is only about not asking twice for nothing.
pub fn needs_a_second_look(a: &Answer, chosen: bool) -> bool {
    let old = match a.program {
        Version::Old => true,
        Version::Build(n) => n < 13_000,
        Version::NotKnown | Version::Mac => false,
    };
    old && !chosen && first::searches_named(a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typed_time_counts_only_when_the_formulas_can_need_it() {
        let o = Own { about: 2.5, most: Some(78.3) };
        assert_eq!(own(&o, None), Typed::Nothing);
        assert_eq!(own(&o, Some(5.0)), Typed::Fits { scale: 2.0 });
        assert_eq!(own(&o, Some(78.3)), Typed::Fits { scale: 78.3 / 2.5 });
        assert_eq!(own(&o, Some(79.0)), Typed::TooLong);
        for bad in [0.0, 0.5, -3.0, 86_401.0, f64::NAN, f64::INFINITY] {
            assert_eq!(own(&o, Some(bad)), Typed::Bad, "{bad}");
        }
        assert_eq!(own(&Own { about: 2.5, most: None }, Some(86_400.0)), Typed::Fits { scale: 34_560.0 }, "a column of unknown time: never too long");
        assert_eq!(own(&Own { about: 0.0, most: None }, Some(9.0)), Typed::TooLong, "nothing is calculated, so nothing can be multiplied");
    }
}
