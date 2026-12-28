//! The two tables that people can change without knowing Rust: what each function does, and what each piece of work costs.

use alloc::{string::String, vec::Vec};

/// Two borders: the truth lies between them. `hi` can be infinite, when nobody can know it from the file.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Cost {
    pub lo: f64,
    pub hi: f64,
    /// Work of a kind that was measured only in one way, while another program may do it in another way (an index or not): the borders hold both ways.
    /// So much above `lo` and below `hi` lie the borders of the way that was measured. The middle is taken from these.
    pub above: f64,
    pub below: f64,
}
impl core::ops::AddAssign for Cost {
    fn add_assign(&mut self, o: Cost) {
        self.lo += o.lo;
        self.hi += o.hi;
        self.above += o.above;
        self.below += o.below;
    }
}
impl Cost {
    pub const fn new(lo: f64, hi: f64) -> Cost {
        Cost { lo, hi, above: 0.0, below: 0.0 }
    }
    /// The borders of what was measured: the same as `lo` and `hi`, but for work that another program may do in another way.
    pub fn seen(&self) -> Cost {
        Cost::new(self.lo + self.above, if self.hi.is_finite() { (self.hi - self.below).max(0.0) } else { self.hi })
    }
    /// The middle between two borders that are far apart. Only for drawing and sorting, never for blaming.
    pub fn middle(&self) -> f64 {
        let s = self.seen();
        if s.hi.is_finite() {
            root(s.lo * s.hi)
        } else {
            s.lo
        }
    }
}
/// Square root without the standard library.
pub fn root(x: f64) -> f64 {
    if x <= 0.0 || !x.is_finite() {
        return if x > 0.0 { x } else { 0.0 };
    }
    let mut y = f64::from_bits((x.to_bits() >> 1) + 0x1FF8_0000_0000_0000);
    for _ in 0..4 {
        y = 0.5 * (y + x / y);
    }
    y
}
/// How often a list can be halved.
pub fn halvings(n: f64) -> f64 {
    if n < 2.0 {
        1.0
    } else {
        ((n.to_bits() >> 52) as f64) - 1023.0 + 1.0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Call,
    Cell,
    Blank,
    /// A row of an index. The index is made once for a whole column of formulas.
    Row,
}

#[derive(Clone, Debug)]
pub struct Price {
    pub key: String,
    pub call: Cost,
    pub cell: Cost,
    pub blank: Cost,
    pub row: Cost,
    pub measured: bool,
    /// Where it comes from: read, own or measured; the program; the day.
    pub source: [String; 3],
}
impl Price {
    pub fn part(&self, p: Part) -> Cost {
        match p {
            Part::Call => self.call,
            Part::Cell => self.cell,
            Part::Blank => self.blank,
            Part::Row => self.row,
        }
    }
}

/// Prices that the engine itself asks for. The order is the order of `KEYS`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum P {
    Machine,
    Formula,
    Value,
    Operator,
    Function,
    Text,
    Read,
    Compare,
    Search,
    IndexCompare,
    IndexSearch,
    Step,
    Array,
    Sort,
    Solve,
    Pivot,
    Outside,
    Unknown,
    Link,
    SinceSearch,
    SinceCompare,
    Noticed,
    /// The same for the wait after each change.
    NoticedTyping,
    /// Compares with a pattern that holds * or ?
    Pattern,
    /// So many times faster everything goes on all cores than on one, seen on the computer of the measurement. In the column "call".
    CoresUsed,
    /// Not a line: from here on there are the lines for single functions.
    Last,
}
const KEYS: [&str; 25] = [
    "machine",
    "formula",
    "value",
    "operator",
    "function",
    "text",
    "read",
    "compare",
    "search",
    "index_compare",
    "index_search",
    "step",
    "array",
    "sort",
    "solve",
    "pivot",
    "outside",
    "unknown",
    "link",
    "since_search",
    "since_compare",
    "noticed",
    "noticed_typing",
    "compare_pattern",
    "cores_used",
];

/// Lines for work without a function of its own. They only exist after a measurement.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Extra {
    Join,
    CompareText,
    CompareNumber,
    Math,
    Branch,
    Empty,
    SearchInList,
}
const EXTRA: [&str; 7] = ["join", "array compare text", "array compare number", "array math", "array IF", "array empty", "MATCH array"];

/// Lines for a function in one situation. They only exist after a measurement.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[repr(usize)]
pub enum Kind {
    Running,
    Equal,
    EqualNumber,
    Greater,
    Pattern,
    Exact,
    ExactNumber,
    Sorted,
}
const KINDS: [&str; 8] = [" running", " =", " = number", " >", " *", " exact", " exact number", " sorted"];

#[derive(Clone, Debug)]
pub struct Function {
    pub name: &'static str,
    pub roles: &'static str,
    /// Index into the prices: a line of its own (`TEXTJOIN`) wins over the line of its class (`text`).
    pub price: usize,
    /// It has a line of its own.
    pub own: bool,
    kinds: [Option<u16>; 8],
    pub volatile: bool,
    pub sometimes: bool,
    pub one_core: bool,
    pub lists: bool,
    pub asks: bool,
}

pub struct Tables {
    pub prices: Vec<Price>,
    pub functions: Vec<Function>,
    extra: [Option<u16>; 7],
}

pub const PRICES: &str = include_str!("../prices.tsv");
const FUNCTIONS: &str = include_str!("../functions.tsv");
const OFFERS: &str = include_str!("../offers.tsv");
/// Did the proof workbooks agree in the real program for this kind of better formula? Without that no such formula is shown to anybody.
pub fn proven(kind: &str) -> bool {
    OFFERS.lines().filter(|l| !l.starts_with('#')).any(|l| {
        let mut f = l.split('\t');
        f.next() == Some(kind) && f.next() == Some("proven")
    })
}

fn number(s: &str) -> Option<f64> {
    if s == "-" {
        Some(f64::INFINITY)
    } else {
        s.parse().ok().filter(|x: &f64| *x >= 0.0)
    }
}

impl Tables {
    /// `Err` holds the number of the line that is wrong.
    pub fn new(prices: &str) -> Result<Tables, usize> {
        let mut all: Vec<Price> = Vec::new();
        let mut lines: Vec<usize> = Vec::new();
        for (i, l) in prices.lines().enumerate() {
            if l.is_empty() || l.starts_with('#') {
                continue;
            }
            let f: Vec<&str> = l.split('\t').collect();
            let pair = |k: usize| -> Option<Cost> {
                let c = Cost::new(number(f.get(k)?)?, number(f.get(k + 1)?)?);
                (c.lo <= c.hi && c.lo.is_finite()).then_some(c)
            };
            let (Some(call), Some(cell), Some(blank), Some(row)) = (pair(1), pair(3), pair(5), pair(7)) else { return Err(i + 1) };
            if all.iter().any(|p| p.key == f[0]) {
                return Err(i + 1);
            }
            lines.push(i + 1);
            all.push(Price { key: f[0].into(), call, cell, blank, row, measured: f.get(9) == Some(&"measured"), source: [9, 10, 11].map(|k| f.get(k).copied().unwrap_or("").into()) });
        }
        // The lines that the engine asks for stand first, in a fixed order.
        for (i, k) in KEYS.iter().enumerate() {
            let at = all.iter().position(|p| p.key == *k).ok_or(0usize)?;
            all.swap(i, at);
            lines.swap(i, at);
        }
        let line = |name: &str, tail: &str| all.iter().position(|p| p.key.len() == name.len() + tail.len() && p.key.starts_with(name) && p.key.ends_with(tail)).map(|i| i as u16);
        let mut functions = Vec::new();
        for (i, l) in FUNCTIONS.lines().enumerate() {
            if l.is_empty() || l.starts_with('#') {
                continue;
            }
            let f: Vec<&'static str> = l.split('\t').collect();
            let [roles, price, flags, names] = f[..] else { return Err(i + 1) };
            let class = KEYS.iter().position(|k| *k == price).ok_or(i + 1)?;
            for name in names.split(' ').filter(|n| !n.is_empty()) {
                functions.push(Function {
                    name,
                    roles,
                    price: line(name, "").map_or(class, |i| i as usize),
                    own: line(name, "").is_some(),
                    kinds: KINDS.map(|k| line(name, k)),
                    volatile: flags.contains('V'),
                    sometimes: flags.contains('W'),
                    one_core: flags.contains('1'),
                    lists: flags.contains('A'),
                    asks: flags.contains('Q'),
                });
            }
        }
        functions.sort_by_key(|f| f.name);
        let extra = EXTRA.map(|k| line(k, ""));
        // A line that nothing asks for is a mistake in writing. Without this check a measurement could be lost without a word.
        for (i, l) in lines.iter().enumerate().skip(KEYS.len()) {
            let n = Some(i as u16);
            if !extra.contains(&n) && !functions.iter().any(|f| f.price == i || f.kinds.contains(&n)) {
                return Err(*l);
            }
        }
        Ok(Tables { prices: all, functions, extra })
    }
    /// Lines without which nobody may publish anything: the work that is behind nearly every slow workbook. The answer names those that nobody has measured.
    pub fn not_measured(&self) -> Vec<&'static str> {
        const MUST: [&str; 12] =
            ["cores_used", "SUM", "SUM running", "SUMIFS =", "COUNTIF =", "COUNTIF >", "COUNTIF running", "SUMPRODUCT", "MATCH exact", "VLOOKUP exact", "array compare text", "array math"];
        MUST.into_iter().filter(|k| !self.prices.iter().any(|p| p.key == *k && p.measured)).collect()
    }
    pub fn price(&self, p: P) -> &Price {
        &self.prices[p as usize]
    }
    pub fn extra(&self, e: Extra) -> Option<usize> {
        self.extra[e as usize].map(|i| i as usize)
    }
    /// The line for a function in this situation.
    pub fn kind(&self, function: u32, k: Kind) -> Option<usize> {
        self.functions[function as usize].kinds[k as usize].map(|i| i as usize)
    }
    /// The number of a function. The name can carry the prefixes that the file format uses for newer functions.
    pub fn function(&self, name: &[u8]) -> Option<usize> {
        let mut n = name;
        for p in [&b"_xlfn."[..], b"_xlws.", b"_xll."] {
            if n.len() > p.len() && n[..p.len()].eq_ignore_ascii_case(p) {
                if p == b"_xll." {
                    return None; // an add-in: never one of the built-in functions, whatever its name is
                }
                n = &n[p.len()..];
            }
        }
        let order = |f: &Function| f.name.bytes().cmp(n.iter().map(|c| c.to_ascii_uppercase()));
        self.functions.binary_search_by(order).ok()
    }
}

/// The roles of the arguments: letters in brackets repeat to the end.
pub fn role(roles: &str, i: usize) -> u8 {
    let r = roles.as_bytes();
    let open = r.iter().position(|&c| c == b'(');
    let fixed = open.unwrap_or(r.len());
    if i < fixed {
        return r[i];
    }
    match open {
        Some(o) => {
            let inner = &r[o + 1..r.len() - 1];
            inner[(i - fixed) % inner.len()]
        }
        None => b'v',
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables() {
        // The list from before any measurement, so that this test stays the same when measured prices come in.
        const OLD: &str = include_str!("../../../proof/estimated-prices.tsv");
        assert!(Tables::new(PRICES).is_ok());
        let t = Tables::new(OLD).unwrap();
        assert!(t.functions.len() > 500);
        assert_eq!(t.functions[t.function(b"_xlfn._xlws.FILTER").unwrap()].name, "FILTER");
        assert_eq!(t.functions[t.function(b"sum").unwrap()].roles, "(r)");
        assert!(t.function(b"_xll.SUM").is_none() && t.function(b"MyMacro").is_none());
        assert_eq!([role("s(cv)", 0), role("s(cv)", 1), role("s(cv)", 2), role("s(cv)", 3), role("vv", 7)], *b"scvcv");
        assert!((root(2.0e18) - 1414213562.373095).abs() < 1.0 && root(0.0) == 0.0);
        assert_eq!([halvings(1.0), halvings(1024.0), halvings(1_000_000.0)], [1.0, 11.0, 20.0]);
        let own = alloc::format!("{OLD}MAX\t1\t1\t2\t2\t0\t0\t0\t0\tmeasured\tx\t2026-12-25\ty\nCOUNTIF =\t1\t1\t0\t0\t0\t0\t3\t3\tmeasured\tx\t2026-12-25\ty\n");
        let t = Tables::new(&own).unwrap();
        assert_eq!(t.prices[t.functions[t.function(b"MAX").unwrap()].price].cell.lo, 2.0);
        let c = t.function(b"COUNTIF").unwrap() as u32;
        assert_eq!(t.kind(c, Kind::Equal).map(|i| t.prices[i].row.lo), Some(3.0));
        assert!(t.kind(c, Kind::Greater).is_none() && t.extra(Extra::Math).is_none());
        let count = OLD.lines().count();
        for wrong in ["SUM\t1\t1\t2\t2\t0\t0\t0\t0\n", "SUMM\t1\t1\t2\t2\t0\t0\t0\t0\n", "MAX\t1\t1\t2\t1\t0\t0\t0\t0\n", "MAX\t-\t-\t2\t2\t0\t0\t0\t0\n"] {
            assert_eq!(Tables::new(&alloc::format!("{OLD}{wrong}")).err(), Some(count + 1));
        }
        assert_eq!(Tables::new("formula\t2\t1\t0\t0\t0\t0\n").err(), Some(1));
    }
}
