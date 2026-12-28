//! The words themselves, for the terminal: the same rules as `web/js/words.js`, so that both say the same sentence. The page has the same table inside.
//!
//! Words out of the file go through `clean`: signs that steer a terminal or turn the reading direction are taken out.

use crate::{About, Advice, Line, Own, Time, Value};
use engine_core::answer::{Answer, Basis, Felt, Sure};
use engine_core::formula::column_name;
use engine_core::report::Show;
use std::collections::HashMap;

const TABLE: &str = include_str!("../../../texts.csv");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    English,
    Arabic,
}
pub struct Texts {
    pub lang: Lang,
    all: HashMap<String, String>,
}

/// Takes out what could steer a terminal or turn the direction of a line.
pub fn clean(s: &str) -> String {
    s.chars()
        .filter_map(|c| match c {
            '\u{00A0}' => Some(' '),
            c if c.is_control() || matches!(c, '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{2028}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}') => None,
            c => Some(c),
        })
        .collect()
}
/// 60000 -> 60,000
pub fn group(n: u64) -> String {
    let s = n.to_string();
    let mut o = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            o.push(',');
        }
        o.push(c);
    }
    o
}
fn whole(x: f64) -> u64 {
    (x + 0.5).floor().max(0.0) as u64
}
/// One digit behind the point, and none when it is a nought.
fn tenth(x: f64) -> String {
    let s = format!("{x:.1}");
    s.strip_suffix(".0").map_or(s.clone(), Into::into)
}
/// Seconds as people say them. 0: less than one, 601: more than ten minutes.
fn round(s: f64) -> u64 {
    match s {
        s if s < 1.0 => 0,
        s if s < 9.5 => whole(s),
        s if s < 57.5 => whole(s / 5.0) * 5,
        s if s < 600.0 => whole(s / 60.0) * 60,
        _ => 601,
    }
}

impl Texts {
    pub fn new(lang: Lang) -> Texts {
        let place = if lang == Lang::Arabic { 2 } else { 1 };
        Texts { lang, all: rows(TABLE).skip(1).map(|mut r| (std::mem::take(&mut r[0]), std::mem::take(&mut r[place]))).collect() }
    }
    pub fn get(&self, key: &str) -> &str {
        self.all.get(key).unwrap_or_else(|| panic!("no text: {key}"))
    }
    /// A text of ours with values that are words already.
    pub fn fill(&self, key: &str, holes: &[(&str, &str)]) -> String {
        fill(self.get(key), |h| holes.iter().find(|x| x.0 == h).map(|x| x.1.to_string()))
    }
    /// The form for this number: Arabic has six, English two. Where one is missing, the next one stands for it.
    fn form(&self, key: &str, n: u64) -> &str {
        let rule = match (self.lang, n, n % 100) {
            (_, 1, _) => "one",
            (Lang::Arabic, 2, _) => "two",
            (Lang::Arabic, _, 3..=10) => "few",
            (Lang::Arabic, _, 11..=99) => "many",
            _ => "other",
        };
        [rule, "many", "other", "few"].iter().find_map(|r| self.all.get(&format!("{key}.{r}"))).unwrap_or_else(|| panic!("no text: {key}"))
    }
    fn plural(&self, key: &str, n: u64) -> String {
        self.form(key, n).replace("{n}", &group(n))
    }
    /// From a million on in words: "1.8 billion cells".
    pub fn count(&self, key: &str, n: u64) -> String {
        let big = match n {
            0..=999_999 => return self.plural(key, n),
            1_000_000..=999_999_999 => self.plural("num.million", whole(n as f64 / 1e6)),
            _ => {
                let b = tenth(n as f64 / 1e9);
                b.parse().map_or_else(|_| self.fill("num.billion.many", &[("n", &b)]), |b| self.plural("num.billion", b))
            }
        };
        let many = [".many", ".other"].iter().find_map(|r| self.all.get(&format!("{key}{r}")));
        many.map_or(String::new(), |t| t.replace("{n}", &big))
    }
    pub fn size(&self, bytes: u64) -> String {
        let b = bytes as f64;
        match bytes {
            0..=999_999 => self.fill("size.kb", &[("n", &whole(b / 1e3).max(1).to_string())]),
            1_000_000..=99_999_999 => self.fill("size.mb", &[("n", &tenth(b / 1e6))]),
            _ => self.fill("size.mb", &[("n", &format!("{:.0}", b / 1e6))]),
        }
    }
    fn known(&self, s: f64) -> String {
        match round(s) {
            0 => self.get("time.under").into(),
            601 => self.get("time.over").into(),
            r if r < 60 => self.plural("time.s", r),
            r => self.plural("time.m", r / 60),
        }
    }
    /// "10 seconds" without "about", in the form that stands behind "to".
    fn bare(&self, s: f64) -> String {
        let k = self.known(s);
        ["about ", "نحو "].iter().find_map(|w| k.strip_prefix(w)).map_or(k.clone(), Into::into)
    }
    /// The upper one of two ends. "Up to more than 10 minutes" would say nothing.
    fn upper(&self, s: f64) -> String {
        if round(s) > 600 {
            self.plain(s)
        } else {
            self.bare(s)
        }
    }
    /// Up to six times as long is "half as long to three times as long": one number with "about". Wider than that both ends are said.
    fn span(&self, least: f64, most: f64) -> String {
        let (a, b) = (round(least), round(most));
        match a {
            _ if a == b || most <= least * 6.0 => self.known((least * most).sqrt()),
            0 => self.fill("time.upto", &[("b", &self.upper(most))]),
            _ => self.fill("time.range", &[("a", &if a < 60 && b < 60 { group(a) } else { self.bare(least) }), ("b", &self.upper(most))]),
        }
    }
    /// An upper border. Over ten minutes in whole minutes, rounded up: "at most ten" would be false.
    pub fn plain(&self, s: f64) -> String {
        match round(s) {
            601 => self.long((s / 60.0).ceil(), f64::ceil),
            r if r < 60 => self.plural("plain.s", r.max(1)),
            r => self.plural("plain.m", r / 60),
        }
    }
    /// A lower border: over ten minutes rounded down.
    fn at_least(&self, s: f64) -> String {
        if round(s) > 600 {
            self.long((s / 60.0).floor(), f64::floor)
        } else {
            self.plain(s)
        }
    }
    /// Whole minutes, from two hours on whole hours.
    fn long(&self, minutes: f64, whole: fn(f64) -> f64) -> String {
        if minutes < 120.0 {
            self.plural("plain.m", minutes as u64)
        } else {
            self.plural("plain.h", whole(minutes / 60.0) as u64)
        }
    }
    /// The seconds that a person has typed, as they were typed.
    pub fn typed(&self, s: f64) -> String {
        match s {
            s if s.fract() != 0.0 => self.get("plain.s.many").replace("{n}", &s.to_string()),
            s if s >= 120.0 && s % 60.0 == 0.0 => self.plural("plain.m", (s / 60.0) as u64),
            _ => self.plural("plain.s", s as u64),
        }
    }
    pub fn share(&self, percent: f64, sure: Sure) -> String {
        let n = whole(percent);
        let about = || self.fill("share.about", &[("n", &n.to_string())]);
        match n {
            0 if sure == Sure::Low => self.get("share.more.little").into(),
            0 => self.get("share.under").into(),
            1..=89 if sure == Sure::Low => self.fill("share.more", &[("n", &n.to_string())]),
            _ => about(),
        }
    }
    pub fn quoted(&self, name: &str) -> String {
        if self.lang == Lang::Arabic {
            format!("«{name}»")
        } else {
            format!("“{name}”")
        }
    }
    /// "A, B, and C", as the browsers join a list.
    pub fn list(&self, all: &[String]) -> String {
        match (all, self.lang) {
            ([], _) => String::new(),
            ([one], _) => one.clone(),
            (all, Lang::Arabic) => all.join(" و"),
            ([a, b], _) => format!("{a} and {b}"),
            ([rest @ .., last], _) => format!("{}, and {last}", rest.join(", ")),
        }
    }
}

fn fill(text: &str, value: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('{') {
        let (hole, end) = after.split_once('}').unwrap_or((after, ""));
        out += before;
        out += &value(hole).unwrap_or_else(|| panic!("no value for {hole} in: {text}"));
        rest = end;
    }
    out + rest
}

/// One answer in one language. `own`: the times of ours are multiplied by `scale`, because the person has measured `seconds`.
pub struct Speaker<'a> {
    pub texts: &'a Texts,
    pub a: &'a Answer,
    pub show: Show,
    pub own: Option<Mine>,
}
#[derive(Clone, Copy, Debug)]
pub struct Mine {
    pub scale: f64,
    pub seconds: f64,
}
impl Speaker<'_> {
    pub fn sheet(&self, s: u16) -> String {
        if self.show >= Show::Names {
            clean(&self.a.book.sheets[s as usize].name)
        } else {
            self.texts.fill("card.sheet", &[("i", &(s + 1).to_string())])
        }
    }
    /// The name as it stands in a formula: 'Sales 2026'!
    pub fn in_formula(&self, s: u16) -> String {
        let n = self.sheet(s);
        if n.chars().all(|c| c.is_alphanumeric() || c == '_') {
            n
        } else {
            format!("'{}'", n.replace('\'', "''"))
        }
    }
    pub fn range(from: u32, to: u32) -> String {
        if from == to {
            column_name(from)
        } else {
            format!("{}–{}", column_name(from), column_name(to))
        }
    }
    /// "Orders, column B"
    pub fn place(&self, s: u16, from: u32, to: u32) -> String {
        let key = ["say.column", "say.columns.pair", "say.columns"][(to - from).min(2) as usize];
        self.texts.fill(key, &[("sheet", &self.sheet(s)), ("col", &Self::range(from, to))])
    }
    /// How long something takes, on the computer of the measurement or, with an own time, on this one.
    pub fn time(&self, t: &Time) -> String {
        let s = t.about * self.own.map_or(1.0, |o| o.scale);
        match t.most {
            None if round(s) < 1 => self.texts.get("time.more.little").into(),
            None => self.texts.fill("time.least", &[("time", &self.texts.at_least(s))]),
            Some(most) if self.estimate() && round(most) > 0 => self.texts.span(t.least, most),
            _ => self.texts.known(s),
        }
    }
    /// The same for one column. When we are not sure about it, the words say so: it can be more or less.
    pub fn when(&self, t: &Time, sure: Sure) -> String {
        match sure {
            Sure::Low if t.most.is_some() && !self.estimate() => match round(t.about * self.own.map_or(1.0, |o| o.scale)) {
                0 => self.texts.get("time.more.little").into(),
                _ => self.texts.fill("time.more", &[("time", &self.time(t))]),
            },
            _ => self.time(t),
        }
    }
    /// Then both ends are said, because the middle would be a guess. With an own time there is nothing to guess.
    fn estimate(&self) -> bool {
        self.own.is_none() && self.a.basis() == Basis::Estimate
    }
    pub fn line(&self, l: &Line) -> String {
        self.about(l, None)
    }
    /// A line of an advice: a cell on its own sheet stands there without the name of the sheet.
    pub fn of(&self, x: &Advice, l: &Line) -> String {
        self.about(
            l,
            Some(match x.about {
                About::Column(c) => self.a.columns[c].sheet,
                About::Beside(b) => self.a.beside[b].sheet,
            }),
        )
    }
    fn about(&self, l: &Line, here: Option<u16>) -> String {
        // The person knows how long it takes. "On an old computer" has nothing to say any more.
        let key = match l.key {
            k if self.own.is_none() => k,
            "ans.time.maybe" => "ans.time.spread",
            k => k.strip_suffix(".maybe").filter(|k| k.contains(".time")).unwrap_or(k),
        };
        self.text(key, l, here)
    }
    fn text(&self, key: &str, l: &Line, here: Option<u16>) -> String {
        clean(&fill(self.texts.get(key), |hole| l.with.iter().find(|w| w.0 == hole).map(|w| self.value(hole, &w.1, l, here))))
    }
    fn value(&self, hole: &str, v: &Value, l: &Line, here: Option<u16>) -> String {
        let t = self.texts;
        match v {
            Value::Sheet(s) => t.quoted(&self.sheet(*s)),
            Value::Columns(all) if hole.starts_with("list") || all.iter().any(|c| c.0 != all[0].0) => t.list(&all.iter().map(|c| self.place(c.0, c.1, c.2)).collect::<Vec<_>>()),
            Value::Columns(all) => t.list(&all.iter().map(|c| Self::range(c.1, c.2)).collect::<Vec<_>>()),
            Value::Cell(s, c, r) if here == Some(*s) && !l.key.starts_with("break.") => format!("{}{r}", column_name(*c)),
            Value::Cell(s, c, r) => format!("{}!{}{r}", self.in_formula(*s), column_name(*c)),
            Value::Rows(s, from, to) => format!("{}!{from}:{to}", self.in_formula(*s)),
            Value::Sheets(all) => t.list(&all.iter().map(|s| t.quoted(&self.sheet(*s))).collect::<Vec<_>>()),
            Value::Time(x) if hole == "most" => t.plain(x.most.unwrap_or(x.about) * self.own.map_or(1.0, |o| o.scale)),
            Value::Time(x) => self.time(x),
            Value::Share { percent, sure } => t.share(*percent, *sure),
            Value::Count(key, n) => t.count(key, *n),
            Value::Number(n) => group(*n),
            Value::Bytes(n) => t.size(*n),
            Value::Text(key) => self.text(key, l, here),
            Value::Texts(all) => t.list(&all.iter().map(|k| t.get(k).to_string()).collect::<Vec<_>>()),
            Value::Fixed(s) => s.to_string(),
            Value::Functions(all) => all.join(", "),
            Value::Formula(c) => self.formula(*c as usize).unwrap_or_default(),
            Value::Wait => match (self.a.open_code.felt, self.own) {
                (Felt::Yes, _) => t.get("ans.wait").into(),
                (Felt::Perhaps, Some(o)) => t.fill("ans.wait.mine", &[("mine", &t.typed(o.seconds))]),
                _ => t.get(if self.felt_where_measured(false) { "ans.wait.likely" } else { "ans.wait.maybe" }).into(),
            },
            // The person has measured the whole file, and at least a second of it comes back with every change: then nothing is "maybe on a slow computer".
            Value::Each => t
                .get(match () {
                    _ if self.a.again_code.felt == Felt::Yes || self.own.is_some_and(|o| self.a.about_all(true) * o.scale >= 1.0) => "ans.each",
                    _ if self.felt_where_measured(true) => "ans.each.likely",
                    _ => "ans.each.maybe",
                })
                .into(),
        }
    }
    /// A second or more on the computer of the measurement, and most others are slower: "on a slow computer" would be too little.
    fn felt_where_measured(&self, again: bool) -> bool {
        self.own.is_none() && self.a.basis() != Basis::Estimate && self.a.about_all(again) >= 1.0
    }
    /// The formula of a column as it stands in its first cell. `None`: the person did not ask for formulas.
    pub fn formula(&self, column: usize) -> Option<String> {
        if self.show < Show::Formulas {
            return None;
        }
        let c = &self.a.columns[column];
        let (g, text) = (&self.a.groups.all[c.group as usize], self.a.groups.text(c.group));
        let (from, to) = ((g.col as u32, g.row), (c.col, if c.different == 1 { c.first } else { g.row }));
        let now = engine_core::formula::copied(text, from, to).unwrap_or(text.to_vec());
        Some(clean(&format!("={}", engine_core::formula::shown(&String::from_utf8_lossy(&now)))))
    }
    /// Why nobody can know the time of this column, with the name of the function when there is one.
    pub fn unknown(&self, column: usize, t: &engine_core::table::Tables) -> String {
        let c = &self.a.columns[column];
        let name = match c.strangers.first() {
            Some(n) if self.show >= Show::Names => clean(&String::from_utf8_lossy(n)),
            _ => self.texts.get("cli.hidden").into(),
        };
        self.texts.fill(crate::unknown(self.a, t, c), &[("name", &name)])
    }
    /// "Even on a very old computer …": the seconds of the person do not fit to these formulas.
    pub fn too_long(&self, own: &Own, seconds: f64) -> String {
        self.texts.fill("mine.toolong", &[("most", &self.texts.plain(own.most.unwrap_or(own.about))), ("mine", &self.texts.typed(seconds))])
    }
}

/// Rows of a table with commas and quotation marks. A quotation mark inside a cell stands twice.
fn rows(csv: &str) -> impl Iterator<Item = Vec<String>> {
    let (mut all, mut row, mut cell, mut quoted) = (Vec::new(), Vec::new(), String::new(), false);
    let mut signs = csv.chars().peekable();
    while let Some(c) = signs.next() {
        match c {
            '"' if quoted && signs.peek() == Some(&'"') => {
                signs.next();
                cell.push('"');
            }
            '"' => quoted = !quoted,
            ',' if !quoted => row.push(std::mem::take(&mut cell)),
            '\n' if !quoted => {
                row.push(std::mem::take(&mut cell));
                all.push(std::mem::take(&mut row));
            }
            c => cell.push(c),
        }
    }
    all.into_iter()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_has_both_languages() {
        let (en, ar) = (Texts::new(Lang::English), Texts::new(Lang::Arabic));
        assert_eq!(en.all.len(), TABLE.lines().count() - 1, "a key stands twice, or a cell has more than one line");
        assert_eq!(en.all.len(), ar.all.len());
        assert!(en.all.values().chain(ar.all.values()).all(|t| !t.is_empty()));
        assert_eq!(en.all["pic.caption"], "The wider a column, the longer you wait for it.");
        assert_eq!(ar.all["nav.other"], "English");
        for (k, t) in &en.all {
            let holes = |t: &str| t.split('{').skip(1).map(|h| h.split('}').next().unwrap_or("").to_string()).collect::<std::collections::BTreeSet<_>>();
            // "One" and "two" are written out in Arabic and need no number.
            assert!(holes(t) == holes(&ar.all[k]) || k.ends_with(".one") || k.ends_with(".two"), "{k} has other holes in Arabic");
        }
    }

    #[test]
    fn numbers_and_times_as_people_say_them() {
        let (en, ar) = (Texts::new(Lang::English), Texts::new(Lang::Arabic));
        assert_eq!(
            [0.4, 1.0, 2.4, 13.0, 58.0, 90.0, 700.0].map(|s| en.known(s)),
            ["less than 1 second", "about 1 second", "about 2 seconds", "about 15 seconds", "about 1 minute", "about 2 minutes", "more than 10 minutes"]
        );
        assert_eq!([2.0, 3.0, 15.0].map(|s| ar.known(s)), ["نحو ثانيتين", "نحو 3 ثوانٍ", "نحو 15 ثانية"]);
        assert_eq!(
            [(0.2, 5.0), (3.0, 25.0), (2.0, 10.0), (30.0, 400.0), (0.3, 2050.0), (90.0, 9000.0), (200.0, 900.0)].map(|(a, b)| en.span(a, b)),
            ["up to 5 seconds", "3 to 25 seconds", "about 4 seconds", "30 seconds to 7 minutes", "up to 35 minutes", "2 minutes to 3 hours", "about 7 minutes"]
        );
        assert_eq!([0.1, 78.3, 601.0, 2050.0].map(|s| en.plain(s)), ["1 second", "1 minute", "11 minutes", "35 minutes"], "an upper border is never too small above ten minutes");
        assert_eq!(
            [2050.0, 7100.0, 7200.0, 270_000.0].map(|s| [en.plain(s), en.at_least(s)].join(" ")),
            ["35 minutes 34 minutes", "119 minutes 118 minutes", "2 hours 2 hours", "75 hours 75 hours"],
            "and a lower one never too large"
        );
        assert_eq!([7200.0, 9000.0, 43_000.0].map(|s| ar.plain(s)), ["ساعتين", "3 ساعات", "12 ساعة"]);
        assert_eq!([90.0, 9000.0, 2.5, 40.0].map(|s| en.typed(s)), ["90 seconds", "150 minutes", "2.5 seconds", "40 seconds"]);
        assert_eq!([999_999, 1_000_000, 5_600_000, 1_800_030_000].map(|n| en.count("say.cells", n)), ["999,999 cells", "1 million cells", "6 million cells", "1.8 billion cells"]);
        assert_eq!([1, 2, 5, 11, 100, 103].map(|n| ar.count("count.columns", n)), ["عمود واحد", "عمودين", "5 أعمدة", "11 عمودًا", "100 عمود", "103 أعمدة"]);
        assert_eq!(
            [1, 2, 4, 40, 1000, 2000, 3400].map(|n| ar.count("say.cells", n * 1_000_000)),
            ["مليون خلية", "مليوني خلية", "4 ملايين خلية", "40 مليون خلية", "مليار خلية", "ملياري خلية", "3.4 مليار خلية"]
        );
        assert_eq!([en.span(0.2, 5.0), ar.span(0.2, 480.0)], ["up to 5 seconds", "8 دقائق على الأكثر"]);
        assert_eq!([900, 1_200_000, 123_400_000].map(|n| en.size(n)), ["1 kB", "1.2 MB", "123 MB"]);
        let list = |n: usize| ["A", "B", "C"][..n].iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!([en.list(&list(2)), en.list(&list(3)), ar.list(&list(3))], ["A and B", "A, B, and C", "A وB وC"]);
        assert_eq!([en.share(62.4, Sure::High), en.share(21.0, Sure::Low), en.share(100.0, Sure::Low), en.share(0.2, Sure::Mid)], ["about 62%", "perhaps 21%", "about 100%", "under 1%"]);
        assert_eq!(clean("a\u{1b}[31m\u{202e}b\u{a0}c"), "a[31mb c");
    }
}
