//! The answer as JSON: one format for the page, the command line and other programs.
//! What it may show has three steps. In the first one there is nothing out of the cells, and no name that a person has written.

use crate::answer::{Answer, Code, ColumnAnswer, Part, Said, Sure, Verdict};
use crate::book::{LinkKind, Mode, Version};
use crate::formula::{column_name, copied, moves, shown};
use crate::plan::{index_known, NONE};
use crate::rules::{different, together};
use crate::sheet::Rect;
use crate::source::Problem;
use crate::table::{Cost, Tables, P};
use alloc::{format, string::String, vec::Vec};
use core::fmt::Write;

pub const FORMAT: &str = "sheet-cost-report/1";

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Show {
    /// Only numbers, column letters, numbers of sheets and names of built-in functions. Can be sent to anybody.
    Bare,
    /// Also names of sheets, headings and names of own functions.
    Names,
    /// Also one formula for each column.
    Formulas,
}
impl Show {
    pub fn word(&self) -> &'static str {
        match self {
            Show::Bare => "bare",
            Show::Names => "names",
            Show::Formulas => "formulas",
        }
    }
    pub fn from(word: &str) -> Option<Show> {
        [Show::Bare, Show::Names, Show::Formulas].into_iter().find(|s| s.word() == word)
    }
}

/// Writes JSON from left to right and sets the commas itself. Public, because `engine-say` writes its part of the report with it.
pub struct Json {
    out: String,
    comma: bool,
}
impl Default for Json {
    fn default() -> Self {
        Self::new()
    }
}
impl Json {
    pub fn new() -> Json {
        Json { out: String::new(), comma: false }
    }
    /// What was written so far.
    pub fn end(self) -> String {
        self.out
    }
    fn sep(&mut self) {
        if self.comma {
            self.out.push(',');
        }
        self.comma = false;
    }
    /// `k`: only fixed words of ours. A word out of a file goes through `text`.
    pub fn key(&mut self, k: &str) -> &mut Self {
        self.sep();
        let _ = write!(self.out, "\"{k}\":");
        self
    }
    pub fn open(&mut self, c: char) {
        self.sep();
        self.out.push(c);
    }
    pub fn close(&mut self, c: char) {
        self.out.push(c);
        self.comma = true;
    }
    fn raw(&mut self, v: &str) {
        self.sep();
        self.out.push_str(v);
        self.comma = true;
    }
    /// Text that was written by a person: everything special is escaped.
    pub fn text(&mut self, v: &str) {
        self.sep();
        self.out.push('"');
        for c in v.chars() {
            match c {
                '"' => self.out.push_str("\\\""),
                '\\' => self.out.push_str("\\\\"),
                // Also signs that turn the direction of the text, and "<" for pages that are careless with it
                c if c < ' ' || c == '<' || ('\u{2028}'..='\u{202E}').contains(&c) || ('\u{2066}'..='\u{2069}').contains(&c) => {
                    let _ = write!(self.out, "\\u{:04x}", c as u32);
                }
                c => self.out.push(c),
            }
        }
        self.out.push('"');
        self.comma = true;
    }
    pub fn int(&mut self, v: u64) {
        self.raw(&format!("{v}"));
    }
    pub fn yes(&mut self, v: bool) {
        self.raw(if v { "true" } else { "false" });
    }
    fn maybe(&mut self, v: Option<String>) {
        match v {
            Some(v) => self.text(&v),
            None => self.raw("null"),
        }
    }
    /// `null`: nobody can know it from the file.
    pub fn num(&mut self, v: f64) {
        let s = if !v.is_finite() {
            "null".into()
        } else if v == 0.0 {
            "0".into()
        } else if v >= 1000.0 {
            format!("{v:.0}")
        } else if v >= 1.0 {
            format!("{v:.2}")
        } else {
            format!("{v:.3e}")
        };
        self.raw(&s);
    }
    /// Least and most: for every computer that people may have. About: for the one on which the prices were measured.
    fn time(&mut self, c: Cost, about: f64) {
        self.key("seconds").open('{');
        self.key("least").num(c.lo);
        self.key("about").num(about);
        self.key("most").num(c.hi);
        self.close('}');
    }
    fn two(&mut self, k: &str, c: Cost) {
        self.key(k).open('{');
        self.key("least").num(c.lo);
        self.key("most").num(c.hi);
        self.close('}');
    }
}

impl Part {
    pub fn word(&self) -> &'static str {
        match self {
            Part::Main => "main",
            Part::Candidate => "candidate",
            Part::Fine => "fine",
            Part::Unknown => "unknown",
        }
    }
}
impl Sure {
    pub fn word(&self) -> &'static str {
        match self {
            Sure::High => "sure",
            Sure::Mid => "fairly_sure",
            Sure::Low => "not_sure",
        }
    }
}
/// Seconds on the computer of the reader. Least: a fast computer that shares the work on all cores. Most: a slow one that cannot share.
pub fn seconds(c: Cost, par: (f64, f64), a: &Answer) -> Cost {
    of_wall(a.machine.wall(c, par), a)
}
pub fn of_wall(w: Cost, a: &Answer) -> Cost {
    Cost { lo: w.lo * a.machine.factor.lo / 1e9, hi: w.hi * a.machine.factor.hi / 1e9 }
}
/// Several columns together: how well they can be shared is not known.
pub const ANY: (f64, f64) = (1.0, f64::INFINITY);
pub const ALONE: (f64, f64) = (1.0, 1.0);

/// Nothing to say when there is no upper border.
fn known(c: Cost, par: (f64, f64), a: &Answer) -> f64 {
    if c.hi.is_finite() {
        a.about(c, par)
    } else {
        f64::INFINITY
    }
}

pub fn problem(p: Problem) -> String {
    let mut j = Json::new();
    j.open('{');
    j.key("format").text(FORMAT);
    j.key("problem").open('{');
    j.key("code").text(p.code());
    j.key("place").text(p.place());
    j.close('}');
    j.close('}');
    j.out
}

/// So many different colour rules of a sheet are listed, and so many areas of one rule. More is not a list that a person can work with.
const MOST_RULES: usize = 20;
const MOST_AREAS: usize = 20;

fn place(r: &Rect) -> String {
    let one = |c, r| format!("{}{}", column_name(c), r);
    if (r.c0, r.r0) == (r.c1, r.r1) {
        one(r.c0, r.r0)
    } else {
        format!("{}:{}", one(r.c0, r.r0), one(r.c1, r.r1))
    }
}

/// The number of a sheet for people: its place in the row of tabs, hidden ones counted.
fn id(sheet: u16, col: u32) -> String {
    format!("{}!{}", sheet + 1, column_name(col))
}

impl Json {
    fn judged(&mut self, v: &Verdict) {
        self.key("verdict").text(v.part.word());
        self.key("sure").text(v.sure.word());
        self.key("proof").text(v.proof);
        self.two("share", v.share);
    }
    fn column(&mut self, c: &ColumnAnswer, a: &Answer, t: &Tables, show: Show) {
        let name = |f: u32| if f == NONE { None } else { Some(t.functions[f as usize].name) };
        self.open('{');
        self.key("id").text(&id(c.sheet, c.col));
        self.key("sheet").int(c.sheet as u64 + 1);
        self.key("column").text(&column_name(c.col));
        self.key("to_column").text(&column_name(c.to));
        self.key("first_row").int(c.first as u64);
        self.key("last_row").int(c.last as u64);
        self.key("formulas").int(c.formulas);
        self.key("different_formulas").int(c.different as u64);
        self.two("cells_read", c.cells);
        self.two("empty_cells_read", c.voids);
        if let Some(u) = c.until {
            self.two("cells_until_found", u);
        }
        self.two("work_ns", c.work);
        self.time(seconds(c.work, c.par, a), known(c.work, c.par, a));
        self.two("useful_cores", Cost { lo: c.par.0, hi: c.par.1 });
        self.judged(&c.verdict);
        self.key("why").open('{');
        self.key("code").text(c.why.word());
        self.key("function");
        match name(c.func) {
            Some(n) => self.text(n),
            None => self.raw("null"),
        }
        self.key("grows").yes(c.grow);
        self.key("grows_across").yes(c.across && c.to > c.col);
        self.key("whole_columns").yes(c.whole);
        self.close('}');
        self.key("patterns").open('[');
        for p in &c.patterns {
            self.open('{');
            self.key("id").text(p.id);
            if let Some(n) = name(p.func) {
                self.key("function").text(n);
            }
            self.key("share_cheap").num(p.cheap);
            self.key("share_dear").num(p.dear);
            self.close('}');
        }
        self.close(']');
        self.key("functions").open('[');
        for f in &c.functions {
            self.text(t.functions[*f as usize].name);
        }
        self.close(']');
        self.key("after_every_change").open('{');
        self.key("formulas").int(c.again.formulas);
        self.key("formulas_perhaps").int(c.again.perhaps);
        self.key("starts_it").int(c.volatile);
        self.key("hangs_on").open('[');
        for x in c.hangs_on.iter().map(|i| &a.columns[*i]) {
            self.text(&id(x.sheet, x.col));
        }
        self.close(']');
        self.time(seconds(c.again.cost, c.par_again, a), known(c.again.cost, c.par_again, a));
        self.judged(&c.again_verdict);
        self.close('}');
        if !c.team.is_empty() {
            self.key("together_with").open('[');
            for x in c.team.iter().map(|i| &a.columns[*i]).filter(|x| (x.sheet, x.col) != (c.sheet, c.col)) {
                self.text(&id(x.sheet, x.col));
            }
            self.close(']');
            self.two("share_together", c.team_share);
        }
        self.key("checks").open('[');
        for k in &c.checks {
            self.open('{');
            self.key("id").text(k.id);
            self.key("holds").raw(match k.holds {
                Some(true) => "true",
                Some(false) => "false",
                None => "null",
            });
            if !k.of.is_empty() {
                self.key("looked_at").open('[');
                k.of.iter().for_each(|x| self.text(&id(x.0, x.1)));
                self.close(']');
            }
            if let Some((s, c, r)) = k.first {
                self.key("first").open('{');
                self.key("sheet").int(s as u64 + 1);
                self.key("cell").text(&format!("{}{}", column_name(c), r));
                self.close('}');
            }
            self.close('}');
        }
        self.close(']');
        if let Some(b) = &c.better {
            self.key("better").open('{');
            self.key("kind").text(b.kind);
            self.key("needs").open('[');
            b.needs.iter().for_each(|k| self.text(k));
            self.close(']');
            self.key("same_result").yes(!b.formula.is_empty());
            self.key("proven").yes(b.proven);
            // Only here a new formula leaves the engine: it holds words of the file, so it needs the third step, it exists only when every condition holds,
            // and it is only given away when the real program has confirmed this kind.
            if show >= Show::Formulas && !b.formula.is_empty() && (b.proven || a.unproven) {
                self.key("write").text(&shown(&b.formula));
                self.key("cell").text(&b.cell);
                self.key("fill_to").text(&b.to);
            }
            self.close('}');
        }
        self.key("in_circles").int(c.turning);
        self.key("one_core").yes(c.one_core);
        self.key("unknown_functions").int(c.strangers.len() as u64);
        self.key("formulas_not_understood").int(c.not_read);
        self.key("cells_known_only_when_calculating").yes(c.blind);
        if show >= Show::Names {
            for (k, col) in [("heading", c.col), ("last_heading", c.to)] {
                if let Some(h) = a.headings.get(&(c.sheet, col)).filter(|_| k == "heading" || c.to > c.col) {
                    self.key(k).text(h);
                }
            }
            if !c.strangers.is_empty() {
                self.key("unknown_function_names").open('[');
                for s in &c.strangers {
                    self.text(&String::from_utf8_lossy(s));
                }
                self.close(']');
            }
        }
        if show >= Show::Formulas {
            let g = &a.groups.all[c.group as usize];
            // The dearest formula of the column. When all are the same it is shown as it stands in the first cell, and in the two below.
            let (from, text) = ((g.col as u32, g.row), a.groups.text(c.group));
            let all = c.different == 1 && c.formulas == (c.last - c.first + 1) as u64 * (c.to - c.col + 1) as u64;
            let at = if all { (c.col, c.first) } else { from };
            let (at, now) = copied(text, from, at).map_or((from, text.to_vec()), |t| (at, t));
            self.key("formula").open('{');
            self.key("cell").text(&format!("{}{}", column_name(at.0), at.1));
            self.key("text").text(&format!("={}", shown(&String::from_utf8_lossy(&now))));
            self.key("key").text(&format!("{:016x}", a.groups.fingerprint(c.group)));
            if all {
                self.key("below").open('[');
                for t in (at.1 + 1..=c.last.min(at.1 + 2)).filter_map(|r| copied(text, from, (at.0, r))) {
                    self.text(&format!("={}", shown(&String::from_utf8_lossy(&t))));
                }
                self.close(']');
            }
            self.close('}');
        }
        self.close('}');
    }
    fn colour_rules(&mut self, a: &Answer) {
        self.key("colour_rules").open('[');
        for (i, c) in a.cells.iter().enumerate().filter(|(_, c)| !c.rules.is_empty()) {
            let kinds = different(&c.rules);
            self.open('{');
            self.key("sheet").int(i as u64 + 1);
            self.key("count").int(c.rules.len() as u64);
            self.key("different_rules").int(kinds.len() as u64);
            self.key("different").open('[');
            for k in kinds.iter().take(MOST_RULES) {
                let r = &c.rules[k[0]];
                let areas = together(k.iter().flat_map(|n| c.rules[*n].areas.iter().copied()).collect());
                // The formula as it has to be written for the first cell of the area. When that cell is not the corner of everything, nobody can know it.
                let corner = areas.first().map(|x| (x.c0, x.r0)).filter(|x| areas.iter().all(|y| y.c0 >= x.0));
                let formula = |n: usize| -> Option<String> {
                    let (g, i) = (*r.formulas.get(n)?, *r.formulas.get(n)? as usize);
                    let (from, text) = ((a.groups.all[i].col as u32, a.groups.all[i].row), a.groups.text(g));
                    let now = if moves(text) { copied(text, from, corner.filter(|_| !r.adrift)?)? } else { text.to_vec() };
                    Some(format!("={}", shown(&String::from_utf8_lossy(&now))))
                };
                self.open('{');
                self.key("kind").text(r.kind);
                if r.kind == "cellIs" && !r.operator.is_empty() {
                    self.key("operator").text(r.operator);
                }
                self.key("count").int(k.len() as u64);
                self.key("formula").maybe(formula(0).filter(|_| !matches!(r.kind, "colorScale" | "dataBar" | "iconSet")));
                if let Some(f) = formula(1).filter(|_| r.kind == "cellIs") {
                    self.key("formula_to").text(&f);
                }
                let places = areas.iter().map(place).collect::<Vec<_>>().join(" ");
                self.key("area").maybe((1..=MOST_AREAS).contains(&areas.len()).then_some(places));
                self.close('}');
            }
            self.close(']');
            self.close('}');
        }
        self.close(']');
    }
    fn verdict(&mut self, k: &str, c: Said, a: &Answer, again: bool) {
        self.key(k).open('{');
        self.key("code").text(c.code.word());
        self.key("sure").text(c.sure.word());
        self.key("felt").text(c.felt.word());
        self.key("columns").open('[');
        // Exactly the columns that the word means. The others have their own verdict below.
        for c in a.named(again) {
            self.text(&id(c.sheet, c.col));
        }
        self.close(']');
        self.key("but").open('[');
        for w in a.but(again) {
            self.text(w);
        }
        self.close(']');
    }
}

/// `say` writes its own part, "say", at the end: which sentences are true. The engine itself knows no sentence.
pub fn json(a: &Answer, t: &Tables, show: Show, say: &dyn Fn(&mut Json)) -> String {
    let b = &a.book;
    let mut j = Json { out: String::with_capacity(4096 + a.columns.len() * 700), comma: false };
    j.open('{');
    j.key("format").text(FORMAT);
    j.key("engine").text(env!("CARGO_PKG_VERSION"));
    j.key("shows").text(show.word());

    j.key("file").open('{');
    j.key("bytes").int(a.bytes);
    j.key("unpacked").int(a.size.iter().map(|s| s.unpacked).sum());
    j.key("written_by").text(b.writer.word());
    j.key("strict").yes(b.strict);
    j.key("macros").yes(b.macros);
    j.key("saved").maybe(a.saved().map(String::from));
    j.key("formulas").int(a.columns.iter().map(|c| c.formulas).sum());
    j.close('}');

    // For which program the work was counted. Newer ones keep an index for repeated searches, older ones read every cell again.
    j.key("program").open('{');
    j.key("chosen_by").text(if a.program == b.version() { "file" } else { "person" });
    match a.program {
        Version::Build(u32::MAX) => j.key("build").text("newest"),
        Version::Build(n) => j.key("build").int(n as u64),
        Version::Mac => j.key("build").text("mac"),
        Version::Old => j.key("build").text("old"),
        Version::NotKnown => j.key("build").raw("null"),
    }
    for (k, p) in [("index_for_searches", P::SinceSearch), ("index_for_conditions", P::SinceCompare)] {
        j.key(k).raw(match index_known(t, p, a.program) {
            Some(true) => "true",
            Some(false) => "false",
            None => "null",
        });
    }
    j.close('}');

    // The dearest first. The order uses the middle price, the verdict never does.
    let mut order: Vec<&ColumnAnswer> = a.columns.iter().collect();
    order.sort_by(|x, y| {
        let k = |c: &ColumnAnswer| matches!(c.verdict.part, Part::Main) as u8;
        k(y).cmp(&k(x)).then(y.work.middle().total_cmp(&x.work.middle()))
    });
    j.key("answer").open('{');
    j.verdict("calculate_everything", a.open_code, a, false);
    if a.open_code.code == Code::Spread {
        j.key("spread_over").open('[');
        for k in a.common() {
            j.open('{');
            j.key("code").text(k.why.word());
            j.key("function");
            match t.functions.get(k.func as usize) {
                Some(f) => j.text(f.name),
                None => j.raw("null"),
            }
            j.key("grows").yes(k.grow);
            j.key("columns").int(k.columns);
            j.key("sheets").int(k.sheets);
            j.key("formulas").int(k.formulas);
            j.two("share", k.share);
            j.close('}');
        }
        j.close(']');
    }
    j.time(of_wall(a.total_wall, a), a.about_all(false));
    j.close('}');
    j.verdict("after_every_change", a.again_code, a, true);
    j.key("formulas").int(a.again.formulas);
    j.key("formulas_perhaps").int(a.again.perhaps);
    j.time(of_wall(a.again_wall, a), a.about_all(true));
    j.key("starts").open('[');
    for (i, s) in &a.starts {
        j.open('{');
        j.key("column").text(&id(a.columns[*i].sheet, a.columns[*i].col));
        j.key("formulas").int(s.formulas);
        j.time(seconds(s.cost, ANY, a), known(s.cost, ANY, a));
        j.close('}');
    }
    j.close(']');
    j.key("counted").text(if b.calc.mode == Mode::Manual {
        "the_setting_calculates_nothing"
    } else if b.calc.force_full {
        "the_setting_calculates_everything"
    } else if a.played.is_some() {
        "cell_by_cell"
    } else {
        "column_by_column"
    });
    j.close('}');
    j.key("when_it_opens").open('{');
    let (all, why) = a.opening();
    j.key("calculates").text(all);
    j.key("because").open('[');
    why.iter().for_each(|w| j.text(w));
    j.close(']');
    j.close('}');
    j.close('}');

    j.key("columns").open('[');
    for c in &order {
        j.column(c, a, t, show);
    }
    j.close(']');

    // Set to "by hand" the same formulas wait until somebody asks for the calculation.
    j.key("typing_calculates").text(if b.calc.mode == Mode::Manual { "when_asked" } else { "at_once" });
    j.key("typing").open('[');
    for x in &a.typing {
        j.open('{');
        j.key("into").text(&id(x.sheet, x.col));
        let block = a.columns.iter().find(|c| c.sheet == x.dearest.0 && c.col <= x.dearest.1 && x.dearest.1 <= c.to);
        j.key("dearest").text(&block.map_or(String::new(), |c| id(c.sheet, c.col)));
        j.key("places").open('[');
        for (row, s) in &x.sums {
            j.open('{');
            j.key("row").int(*row as u64);
            j.key("formulas").int(s.formulas);
            j.time(seconds(s.cost, ANY, a), known(s.cost, ANY, a));
            j.close('}');
        }
        j.close(']');
        j.close('}');
    }
    j.close(']');

    j.key("beside").open('[');
    for b in &a.beside {
        j.open('{');
        j.key("kind").text(b.kind);
        j.key("sheet").int(b.sheet as u64 + 1);
        if let Some(r) = b.area {
            j.key("place").text(&place(&r));
        }
        j.key("count").int(b.count);
        j.key("cells").int(b.cells);
        if b.formulas > 0 {
            j.key("formulas_each_time").int(b.formulas);
        }
        j.time(seconds(b.work, ALONE, a), known(b.work, ALONE, a));
        j.judged(&b.verdict);
        j.close('}');
    }
    j.close(']');

    if show >= Show::Formulas {
        j.colour_rules(a);
    }

    j.key("order_of_calculation").open('{');
    if let Some(p) = &a.played {
        j.key("longest_chain").int(p.longest as u64);
        j.key("circles").int(p.circular);
        j.key("share_of_work_in_one_chain").num(if p.all_cost > 0.0 { p.chain_cost / p.all_cost } else { 0.0 });
        j.key("share_of_work_on_one_core").num(if p.all_cost > 0.0 { p.one_core_cost / p.all_cost } else { 0.0 });
    }
    j.close('}');

    j.key("sheets").open('[');
    for (i, (s, c)) in b.sheets.iter().zip(&a.cells).enumerate() {
        let (uc, ur) = c.used();
        let (lc, lr) = c.last();
        j.open('{');
        j.key("sheet").int(i as u64 + 1);
        if show >= Show::Names {
            j.key("name").text(&s.name);
        }
        j.key("hidden").yes(s.hidden);
        j.key("very_hidden").yes(s.very_hidden);
        j.key("right_to_left").yes(c.rtl);
        j.key("cells").int(c.cells);
        j.key("formulas").int(c.formulas);
        j.key("filled_to").text(&if lc == 0 { String::new() } else { format!("{}{}", column_name(lc), lr) });
        j.key("used_to").text(&if uc == 0 { String::new() } else { format!("{}{}", column_name(uc), ur) });
        j.key("empty_cells_with_format").int(c.ghosts);
        j.key("colour_rules").int(c.rules.len() as u64);
        j.key("what_if_tables").int(c.what_ifs.len() as u64);
        j.key("read_by").open('[');
        for (by, n) in &a.read_by[i] {
            j.open('{');
            j.key("sheet").int(*by as u64 + 1);
            j.key("formulas").int(*n);
            j.close('}');
        }
        j.close(']');
        if show >= Show::Names {
            // The headings of columns that hold no formula. Those with formulas have theirs in "columns".
            j.key("headings").open('[');
            let mine = a.headings.range((i as u16, 0)..=(i as u16, u32::MAX)).filter(|(k, _)| c.columns.get(k.1 as usize - 1).is_none_or(|x| x.runs.is_empty()));
            for ((_, col), h) in mine {
                j.open('{');
                j.key("column").text(&column_name(*col));
                j.key("heading").text(h);
                j.close('}');
            }
            j.close(']');
        }
        j.close('}');
    }
    j.close(']');

    j.key("size").open('{');
    j.key("parts").open('[');
    for s in &a.size {
        j.open('{');
        j.key("kind").text(s.kind);
        if let Some(n) = s.sheet {
            j.key("sheet").int(n as u64 + 1);
        }
        j.key("parts").int(s.parts);
        j.key("bytes").int(s.packed);
        j.key("unpacked").int(s.unpacked);
        j.close('}');
    }
    j.close(']');
    j.close('}');
    j.key("findings").open('[');
    for f in &a.findings {
        j.open('{');
        j.key("id").text(f.id);
        if let Some(n) = f.sheet {
            j.key("sheet").int(n as u64 + 1);
        }
        j.key("count").int(f.count);
        for (k, n) in &f.more {
            j.key(k).int(*n);
        }
        if f.unpacked > 0 {
            j.key("bytes").int(f.packed);
            j.key("unpacked").int(f.unpacked);
        }
        j.close('}');
    }
    j.close(']');

    let c = &b.calc;
    j.key("settings").open('{');
    j.key("calculation").text(match c.mode {
        Mode::Automatic => "automatic",
        Mode::NoTables => "automatic_except_what_if_tables",
        Mode::Manual => "manual",
    });
    j.key("engine").int(c.engine as u64);
    j.key("everything_when_it_opens").yes(c.full_on_load);
    j.key("everything_at_every_change").yes(c.force_full);
    j.key("circles_allowed").int(if c.iterate { c.iterations as u64 } else { 0 });
    j.key("one_core_only").yes(c.one_thread);
    j.key("rounds_like_displayed").yes(c.rounded);
    j.close('}');

    j.key("outside").open('{');
    for k in [LinkKind::Web, LinkKind::Network, LinkKind::Disk, LinkKind::SameFolder, LinkKind::Program, LinkKind::Unknown] {
        j.key(&format!("links_{}", k.word())).int(b.links.iter().filter(|x| **x == k).count() as u64);
    }
    j.key("connections").int(b.connections);
    j.key("refresh_when_it_opens").int(b.refresh_on_open);
    j.key("power_query").yes(b.power_query);
    j.close('}');

    j.key("prices").open('{');
    j.key("for").text("one core");
    j.key("yardstick").text(&t.price(P::Machine).source[1]);
    j.two("this_computer", a.machine.factor);
    j.key("cores").num(a.machine.cores.hi);
    j.key("cores_at_least").num(a.machine.cores.lo);
    j.key("people_notice_ms").num(a.machine.noticed / 1e6);
    j.key("people_wait_ms").num(a.machine.waiting / 1e6);
    j.key("cores_used").num(a.cores_used);
    j.key("state").text(a.basis().word());
    j.key("measured_share").num(a.measured_share);
    let missing = t.not_measured();
    j.key("list").open('{');
    j.key("state").text(if missing.is_empty() { "measured" } else { "estimate" });
    j.key("not_measured").open('[');
    missing.iter().for_each(|k| j.text(k));
    j.close(']');
    j.close('}');
    j.key("table").open('[');
    // Only the lines on which this answer rests.
    for p in a.used_prices.iter().map(|i| &t.prices[*i]) {
        j.open('{');
        j.key("key").text(&p.key);
        j.two("call_ns", p.call);
        j.two("cell_ns", p.cell);
        j.two("blank_ns", p.blank);
        j.two("index_row_ns", p.row);
        j.key("basis").text(&p.source[0]);
        j.key("program").text(&p.source[1]);
        j.key("day").text(&p.source[2]);
        j.close('}');
    }
    j.close(']');
    j.close('}');

    j.key("not_known").open('[');
    a.not_known(t).iter().for_each(|w| j.text(w));
    j.close(']');
    say(&mut j);
    j.close('}');
    j.out
}
