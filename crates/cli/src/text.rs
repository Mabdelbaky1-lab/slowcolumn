//! The answer as text for a terminal of 80 columns. Which sentences are true stands in `Talk`; here they are only laid out.

use engine_core::answer::{Answer, ColumnAnswer, Part, Sure};
use engine_core::report::{of_wall, seconds};
use engine_core::table::Tables;
use engine_say::words::{group, Lang, Speaker};
use engine_say::{About, Advice, Line, Mark, Offer, Talk, Time, View};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Plain,
    Strong,
    Quiet,
    /// Only the bar of the slowest column.
    Worst,
}
/// Pieces of one line.
pub type Row = Vec<(String, Tone)>;
const WIDTH: usize = 78;

/// Places in a terminal. Arabic vowel signs stand above their letter and take none.
pub fn long(s: &str) -> usize {
    s.chars().filter(|c| !matches!(c, '\u{064B}'..='\u{0652}' | '\u{0670}')).count()
}
pub fn wrap(text: &str, first: &str, next: &str) -> Vec<String> {
    let mut out = Vec::new();
    let (mut row, mut empty) = (first.to_string(), true);
    for w in text.split(' ').filter(|w| !w.is_empty()) {
        if !empty && long(&row) + long(w) + 1 > WIDTH {
            out.push(std::mem::replace(&mut row, next.to_string()));
            empty = true;
        }
        if !empty {
            row.push(' ');
        }
        row.push_str(w);
        empty = false;
    }
    out.push(row);
    out
}
/// Names that are too long for the table end with dots.
fn cut(s: &str, places: usize) -> String {
    if long(s) <= places {
        s.into()
    } else {
        s.chars().take(places - 1).chain(['…']).collect()
    }
}

pub struct Page<'a> {
    pub say: &'a Speaker<'a>,
    pub tables: &'a Tables,
    /// `false`: the terminal has no signs for bars.
    pub blocks: bool,
    pub all: bool,
    pub rows: Vec<Row>,
}
impl Page<'_> {
    fn arabic(&self) -> bool {
        self.say.texts.lang == Lang::Arabic
    }
    fn put(&mut self, s: impl Into<String>, tone: Tone) {
        self.rows.push(vec![(s.into(), tone)]);
    }
    fn gap(&mut self) {
        self.put("", Tone::Plain);
    }
    pub fn text(&mut self, s: &str, before: &str, tone: Tone) {
        for l in wrap(s, before, before) {
            self.put(l, tone);
        }
    }
    fn sentences(&self, all: &[Line]) -> String {
        all.iter().map(|l| self.say.line(l)).collect::<Vec<_>>().join(" ")
    }
    /// Eighths of a place, and in Arabic only whole places: the signs for parts are filled from the left.
    fn bar(&self, share: f64, places: f64) -> String {
        let eighths = ((share * places * 8.0).round() as usize).max(1);
        if !self.blocks || self.arabic() {
            let sign = if self.blocks { "█" } else { "#" };
            return sign.repeat((eighths as f64 / 8.0).round().max(1.0) as usize);
        }
        "█".repeat(eighths / 8) + ["", "▏", "▎", "▍", "▌", "▋", "▊", "▉"][eighths % 8]
    }
    fn comma(&self) -> &'static str {
        if self.arabic() {
            "، "
        } else {
            ", "
        }
    }

    pub fn answer(&mut self, talk: &Talk, a: &Answer, typed_too_long: Option<String>) {
        for n in &talk.notes {
            let s = self.say.line(n);
            self.text(&s, "", Tone::Quiet);
        }
        if !talk.notes.is_empty() {
            self.gap();
        }
        let first = self.say.line(&talk.first);
        self.text(&first, "", Tone::Strong);
        let then = self.sentences(&talk.then);
        if !then.is_empty() {
            self.text(&then, "", Tone::Plain);
        }
        if let Some(s) = typed_too_long {
            self.gap();
            self.text(&s, "", Tone::Plain);
        }
        if talk.then.iter().any(|l| matches!(l.key, "ans.fine.text" | "ans.none.text" | "ans.hardly.text")) {
            // The three tests stand on the page.
            self.gap();
            self.put(format!("https://{}", self.say.texts.get("app.address")), Tone::Quiet);
        }
        self.table(talk, a);
        self.unknown(a);
        let mut n = 0;
        let mut teams: Vec<&[usize]> = Vec::new();
        for x in &talk.advice {
            // Columns that make the same search get one advice together.
            if let (About::Column(c), "helper") = (x.about, x.kind) {
                let team = &a.columns[c].team[..];
                if !team.is_empty() && teams.contains(&team) {
                    continue;
                }
                teams.push(team);
            }
            n += 1;
            self.advice(x, n, talk.view, a);
        }
        self.found(talk, a);
        if self.all {
            self.beside(talk, a);
        }
        let times = match (&talk.times, self.say.own) {
            (Some(_), Some(_)) => Some(self.say.texts.get("ans.calculated.mine").to_string()),
            (Some(l), None) => Some(self.say.line(l)),
            _ => None,
        };
        if let Some(s) = times {
            self.gap();
            self.text(&s, "", Tone::Quiet);
        }
    }

    fn time_of(&self, c: &ColumnAnswer, a: &Answer, again: bool) -> Time {
        let (cost, par) = if again { (c.again.cost, c.par_again) } else { (c.work, c.par) };
        let s = seconds(cost, par, a);
        Time { least: s.lo, about: a.about(cost, par), most: s.hi.is_finite().then_some(s.hi) }
    }
    /// The marked columns, the slowest first, and what is left. With `--all` every column that costs something.
    fn table(&mut self, talk: &Talk, a: &Answer) {
        let again = talk.view == View::AfterEachChange;
        let mark = |i: usize| if again { talk.marks[i].1 } else { talk.marks[i].0 };
        // What nobody can know is no part of the hundred percent.
        let unknown = |c: &ColumnAnswer| if again { c.again_verdict.part } else { c.verdict.part } == Part::Unknown;
        let total = a.about_all(again) - a.columns.iter().filter(|c| unknown(c)).map(|c| self.time_of(c, a, again).about).sum::<f64>();
        let mut order: Vec<usize> = (0..a.columns.len()).filter(|i| if self.all { !again || a.columns[*i].again.any() } else { mark(*i) != Mark::None }).collect();
        let about = |i: usize| self.time_of(&a.columns[i], a, again).about;
        order.sort_by(|x, y| about(*y).total_cmp(&about(*x)).then(x.cmp(y)));
        if order.is_empty() {
            return;
        }
        self.gap();
        let mut left = 100.0;
        let any = order.iter().any(|i| !unknown(&a.columns[*i]));
        for i in order {
            let c = &a.columns[i];
            let v = if again { &c.again_verdict } else { &c.verdict };
            let t = self.time_of(c, a, again);
            let part = if total > 0.0 { t.about / total } else { 0.0 };
            let known = !unknown(c);
            // A column that nobody blames is counted as well as any other: "or more" would be a hint.
            let sure = if mark(i) == Mark::None { Sure::High } else { v.sure };
            if known {
                left -= (part * 100.0).round();
            }
            let time = if known { self.say.when(&t, sure) } else { "?".into() };
            self.bar_row((c.sheet, c.col, c.to), known.then_some((part, sure)), &time, mark(i));
        }
        if left >= 1.0 && any {
            let (name, blank) = (self.say.texts.get("cli.rest").to_string(), String::new());
            if self.arabic() {
                let share = self.say.texts.share(left, Sure::High);
                self.put(format!(" {name}: {share}"), Tone::Plain);
                let bar = self.bar(left / 100.0, 60.0);
                self.put(format!(" {bar}"), Tone::Quiet);
            } else {
                self.english_row(&name, Some(left / 100.0), &blank, Tone::Quiet);
            }
        }
    }
    fn bar_row(&mut self, at: (u16, u32, u32), part: Option<(f64, Sure)>, time: &str, mark: Mark) {
        let tone = if mark == Mark::Worst { Tone::Worst } else { Tone::Quiet };
        if self.arabic() {
            // A terminal turns lines with both directions in its own way: so words and bars stand on lines of their own.
            let share = part.map(|p| self.say.texts.share(p.0 * 100.0, p.1) + self.comma()).unwrap_or_default();
            let place = self.say.place(at.0, at.1, at.2);
            self.put(format!(" {place}: {share}{time}"), Tone::Plain);
            if let Some((p, _)) = part {
                let bar = self.bar(p, 60.0);
                self.put(format!(" {bar}"), tone);
            }
        } else {
            let name = format!("{}!{}", self.say.in_formula(at.0), Speaker::range(at.1, at.2));
            self.english_row(&name, part.map(|p| p.0), time, tone);
        }
    }
    fn english_row(&mut self, name: &str, part: Option<f64>, time: &str, tone: Tone) {
        // The letter of the column is the end of the name, so the sheet is what gets shorter.
        let name = match name.rsplit_once('!') {
            Some((s, c)) if long(name) > 16 => format!("{}!{c}", cut(s, 15usize.saturating_sub(long(c)).max(2))),
            _ => name.to_string(),
        };
        let bar = part.map_or(String::new(), |p| self.bar(p, 26.0));
        let gap = " ".repeat(27usize.saturating_sub(long(&bar)).max(1));
        let percent = part.map_or("    ".into(), |p| format!("{:>3}%", (p * 100.0).round()));
        self.rows.push(vec![
            (format!("  {name}{}", " ".repeat(17usize.saturating_sub(long(&name)).max(1))), Tone::Plain),
            (bar, tone),
            (format!("{gap}{percent}  {time}").trim_end().into(), Tone::Plain),
        ]);
    }

    fn unknown(&mut self, a: &Answer) {
        let all: Vec<usize> = (0..a.columns.len()).filter(|i| a.columns[*i].verdict.part == Part::Unknown).collect();
        if all.is_empty() {
            return;
        }
        self.gap();
        self.put(self.say.texts.get("unknown.head").to_string(), Tone::Strong);
        let most = if self.all { usize::MAX } else { 10 };
        for &i in all.iter().take(most) {
            let c = &a.columns[i];
            let s = format!("{}: {}", self.say.place(c.sheet, c.col, c.to), self.say.unknown(i, self.tables));
            self.text(&s, "   ", Tone::Plain);
        }
        if all.len() > most {
            self.put("   …  (--all)", Tone::Quiet);
        }
        self.text(self.say.texts.get("unknown.test"), "   ", Tone::Plain);
    }

    fn formula(&mut self, label: &str, f: String, tone: Tone) {
        const IN: &str = "   ";
        let name = self.say.texts.get(label).to_string();
        if self.arabic() {
            self.put(format!("{IN}{name}:"), Tone::Quiet);
            self.put(format!("{IN}  {f}"), tone);
            return;
        }
        let head = format!("{IN}{name:<15}");
        if long(&head) + long(&f) <= 80 {
            self.rows.push(vec![(head, Tone::Quiet), (f, tone)]);
        } else {
            self.put(head.trim_end().to_string(), Tone::Quiet);
            // A formula is never broken: somebody wants to copy it.
            self.put(format!("{IN}  {f}"), tone);
        }
    }
    fn advice(&mut self, x: &Advice, n: usize, view: View, a: &Answer) {
        const IN: &str = "   ";
        let again = view == View::AfterEachChange;
        let say = self.say;
        let t = say.texts;
        let all = |l: &[Line]| l.iter().map(|l| say.of(x, l)).collect::<Vec<_>>().join(" ");
        self.gap();
        self.text(&format!("{n}. {}", say.of(x, &x.title)), "", Tone::Strong);
        match x.about {
            About::Column(i) => {
                let c = &a.columns[i];
                let v = if again { &c.again_verdict } else { &c.verdict };
                let time = self.time_of(c, a, again);
                let total = a.about_all(again);
                let team = if x.kind == "helper" && !c.team.is_empty() { c.team.clone() } else { vec![i] };
                let places: Vec<String> = team
                    .iter()
                    .map(|i| &a.columns[*i])
                    .map(|c| {
                        let (from, to) = (format!("{}{}", engine_core::formula::column_name(c.col), c.first), format!("{}{}", engine_core::formula::column_name(c.to), c.last));
                        format!("{}!{}", say.in_formula(c.sheet), if from == to { from } else { format!("{from}:{to}") })
                    })
                    .collect();
                let mut facts = Vec::new();
                if team.len() == 1 {
                    facts.extend(a.headings.get(&(c.sheet, c.col)).map(|h| engine_say::words::clean(h)).filter(|h| !h.is_empty()));
                    facts.push(t.share(if total > 0.0 { time.about / total * 100.0 } else { 0.0 }, v.sure));
                    facts.push(say.when(&time, v.sure));
                }
                if self.arabic() {
                    places.iter().for_each(|p| self.put(format!("{IN}{p}"), Tone::Quiet));
                    if !facts.is_empty() {
                        self.text(&facts.join("، "), IN, Tone::Quiet);
                    }
                } else {
                    self.text(&places.into_iter().chain(facts).collect::<Vec<_>>().join(", "), IN, Tone::Quiet);
                }
                self.text(&all(&x.why), IN, Tone::Plain);
                if let Some(f) = say.formula(i) {
                    self.formula("todo.now", f, Tone::Plain);
                }
            }
            About::Beside(b) => {
                let place = say.sheet(a.beside[b].sheet);
                self.text(&place, IN, Tone::Quiet);
                self.text(&all(&x.why), IN, Tone::Plain);
            }
        }
        let none = t.get("todo.same.none");
        let semi = if self.arabic() { "؛ " } else { "; " };
        let list = |l: &[Line]| l.iter().map(|l| say.of(x, l)).collect::<Vec<_>>().join(semi);
        match &x.offer {
            Offer::Formula => {
                if let Some(w) = &x.warn {
                    self.text(&say.of(x, w), IN, Tone::Plain);
                }
                let About::Column(i) = x.about else { return };
                let Some(b) = a.columns[i].better.as_ref().filter(|_| say.formula(i).is_some()) else {
                    self.formula("todo.instead", "(--show formulas)".into(), Tone::Quiet);
                    return;
                };
                self.formula("todo.instead", engine_say::words::clean(&engine_core::formula::shown(&b.formula)), Tone::Strong);
                let mut same = t.fill("cli.same", &[("list", &list(&x.checked))]);
                // What else is true about the new formula, without the sentences that explain it: those stand on the page.
                for l in x.how.iter().filter(|l| matches!(l.key, "grow.rounding" | "grow.simple.why" | "product.again")) {
                    same = same + " " + &say.of(x, l);
                }
                self.text(&same, IN, Tone::Plain);
                if !x.later.is_empty() {
                    self.text(&format!("{}: {}", t.get("todo.later"), all(&x.later)), IN, Tone::Plain);
                }
            }
            Offer::Unproven => self.text(t.get("todo.unproven"), IN, Tone::Plain),
            Offer::Broken => self.text(&format!("{} {}. {none}", t.get("todo.same.no"), list(&x.broken)), IN, Tone::Plain),
            Offer::Help(l) => {
                // The Arabic label is a question and needs no colon.
                let label = t.get("todo.helps");
                let colon = if label.ends_with('؟') { "" } else { ":" };
                self.text(&format!("{label}{colon} {}", say.of(x, l)), IN, Tone::Plain)
            }
            Offer::None(l) => self.text(&format!("{none} {}", say.of(x, l)), IN, Tone::Plain),
        }
    }

    /// The first sentence spoke of something else than formulas: what can be done about it?
    fn found(&mut self, talk: &Talk, a: &Answer) {
        let t = self.say.texts;
        let big = |key: &str| talk.big.iter().find(|b| b.0.key == key).and_then(|b| b.3.as_ref()).map(|l| self.say.line(l));
        let get = |keys: &[&str]| keys.iter().map(|k| t.get(k).to_string()).collect::<Vec<_>>();
        let names = |f: &engine_core::answer::Finding| self.say.line(&engine_say::names_help(f));
        let parts: Vec<String> = match talk.first.key {
            "ans.heavy" => get(&["heavy.rules.why", "heavy.rules.do.1", "heavy.rules.do.each"]),
            "ans.heavy.file" if a.findings.iter().any(|f| f.id == "many_drawings" && f.more.iter().any(|m| m.0 == "hidden" && m.1 > 0)) => get(&["heavy.drawings.do"]),
            "ans.names" => a.findings.iter().filter(|f| f.id == "dead_names").map(names).chain(get(&["also.names.same"])).collect(),
            "ans.links" | "ans.links.one" => get(&["also.links.quick", "also.links.do"]),
            "ans.empty" => big("size.empty").into_iter().collect(),
            _ => return,
        };
        if parts.is_empty() {
            return;
        }
        self.gap();
        self.put(t.get("todo.head").to_string(), Tone::Strong);
        self.text(&parts.join(" "), "   ", Tone::Plain);
    }

    /// Only with `--all`: the size of the parts, who reads which sheet, and what is good to know.
    fn beside(&mut self, talk: &Talk, a: &Answer) {
        const IN: &str = "   ";
        let say = self.say;
        let t = say.texts;
        self.gap();
        self.put(t.get("size.head").to_string(), Tone::Strong);
        for (name, bytes, open, _) in &talk.big {
            let s = format!("{}: {} ({}: {})", say.line(name), t.size(*bytes), t.get("size.open"), t.size(*open));
            self.text(&s, IN, Tone::Plain);
        }
        self.gap();
        self.put(t.get("who.head").to_string(), Tone::Strong);
        for (i, l) in talk.sheets.iter().enumerate() {
            let s = if i < a.book.sheets.len() { format!("{}: {}", say.sheet(i as u16), say.line(l)) } else { say.line(l) };
            self.text(&s, IN, Tone::Plain);
        }
        if !talk.also.is_empty() {
            self.gap();
            self.put(t.get("also.head").to_string(), Tone::Strong);
            for (title, text) in &talk.also {
                self.text(&format!("{}. {}", say.line(title), say.line(text)), IN, Tone::Plain);
            }
        }
    }
}

/// One border of `check`, with what the file has instead. `None`: it is kept.
pub struct Limits {
    pub cells: Option<u64>,
    pub seconds: Option<f64>,
    pub bytes: Option<u64>,
}
/// What the file needs, with the border that it breaks.
pub fn broken(l: &Limits, a: &Answer, talk: &Talk, say: &Speaker) -> Vec<(&'static str, String, String)> {
    let t = say.texts;
    let cells = most_cells(a);
    let mut v = Vec::new();
    if let Some(m) = l.cells.filter(|m| cells > *m) {
        v.push(("max_cells", t.fill("cli.reads", &[("n", &t.count("say.cells", cells))]), t.count("say.cells", m)));
    }
    let s = talk.own.about * say.own.map_or(1.0, |o| o.scale);
    if let Some(m) = l.seconds.filter(|m| s > *m) {
        // The page would say "about": here two numbers are compared, so they are written as numbers.
        let exact = |s: f64| t.get("plain.s.many").replace("{n}", &exact(s));
        v.push(("max_seconds", t.fill("cli.takes", &[("time", &exact(s))]), exact(m)));
    }
    if let Some(m) = l.bytes.filter(|m| a.bytes > *m) {
        v.push(("max_size", t.fill("cli.weighs", &[("size", &t.size(a.bytes))]), t.size(m)));
    }
    v
}
/// Two digits that count, so that "0.31 seconds, allowed: 0.3" can be read.
fn exact(s: f64) -> String {
    match s {
        s if s >= 100.0 => group(s.round() as u64),
        s if s >= 1.0 => format!("{s:.2}").trim_end_matches('0').trim_end_matches('.').into(),
        s => format!("{s:.4}").trim_end_matches('0').trim_end_matches('.').into(),
    }
}
/// The most cells that all formulas together can read.
pub fn most_cells(a: &Answer) -> u64 {
    a.columns.iter().map(|c| c.cells.hi).filter(|c| c.is_finite()).sum::<f64>().round() as u64
}
pub fn unknown_columns(a: &Answer) -> u64 {
    a.columns.iter().filter(|c| !of_wall(c.work, a).hi.is_finite()).map(|c| (c.to - c.col + 1) as u64).sum()
}
