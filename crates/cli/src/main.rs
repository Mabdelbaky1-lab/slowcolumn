//! The command line program: the same engine as the page, the same answer.

use engine_core::answer::{analyse, Answer, Code, Felt, Options, Part, Said};
use engine_core::book::Version;
use engine_core::formula::column_name;
use engine_core::plan::NONE;
use engine_core::report::{json, of_wall, problem, seconds, Show, ALONE};
use engine_core::source::{Problem, Source};
use engine_core::table::{Cost, Tables, PRICES};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
    process::ExitCode,
    time::Instant,
};

struct Disk(File, u64);
impl Source for Disk {
    fn size(&self) -> u64 {
        self.1
    }
    fn read_at(&mut self, at: u64, out: &mut [u8]) -> Result<(), Problem> {
        self.0.seek(SeekFrom::Start(at)).and_then(|_| self.0.read_exact(out)).map_err(|_| Problem::Read)
    }
}

/// The name of this program. It stands only in `Cargo.toml` and in `project.json`.
const ME: &str = env!("CARGO_BIN_NAME");
const HELP: &str = " FILE [options]

Which column makes the workbook slow, why, and how sure that is. The file is only read. Nothing is sent anywhere.

  --json              the whole answer as JSON
  --show bare         only numbers and column letters: safe to share (this is the normal case)
  --show names        also names of sheets, headings and own functions
  --show formulas     also one formula for each column
  --top N             so many columns in the text (10)
  --cores N           processor cores of the computer on which the workbook is slow
  --program 365       the program that calculates the workbook: 365, 2024, 2021, 2019, 2016, older or unknown.
                      Without this option: the one that saved the file last, if the file says it
  --prices FILE       another table of prices
  --time              how long the reading took, on the error output

End of the program: 0 an answer, 1 the file cannot be read, 2 wrong options.
";

fn time(c: Cost) -> String {
    let one = |s: f64| match s {
        s if !s.is_finite() => "?".into(),
        s if s < 0.0005 => "0".into(),
        s if s < 1.0 => format!("{:.0} ms", s * 1000.0),
        s if s < 100.0 => format!("{s:.1} s"),
        s if s < 7200.0 => format!("{:.0} min", s / 60.0),
        s => format!("{:.0} h", s / 3600.0),
    };
    if c.hi < 0.001 {
        "under 1 ms".into()
    } else {
        format!("{} to {}", one(c.lo), one(c.hi))
    }
}
fn group(n: f64) -> String {
    let s = format!("{n:.0}");
    let mut o = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            o.push(',');
        }
        o.push(c);
    }
    o
}

fn words(a: &Answer, t: &Tables, show: Show, top: usize) -> String {
    use std::fmt::Write;
    let mut o = String::new();
    // Names and formulas come out of the file. Signs that steer a terminal or turn the reading direction are taken out.
    let clean = |t: &str| -> String { t.chars().filter(|c| !c.is_control() && !matches!(c, '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')).collect() };
    let sheet = |s: u16| if show >= Show::Names { clean(&a.book.sheets[s as usize].name) } else { format!("sheet {}", s + 1) };
    let place = |s: u16, c: u32, to: u32| {
        let head = |c| if show >= Show::Names { a.headings.get(&(s, c)).map(|h| format!(" ({})", clean(h))).unwrap_or_default() } else { String::new() };
        if c == to {
            format!("{}, column {}{}", sheet(s), column_name(c), head(c))
        } else {
            format!("{}, columns {}{} to {}{}", sheet(s), column_name(c), head(c), column_name(to), head(to))
        }
    };
    let say = |c: Said, what: &str| {
        let sure = c.sure.word().replace('_', " ");
        match (c.code, c.felt) {
            (Code::OneColumn, Felt::Yes) => format!("{what}: one column is the reason ({sure})."),
            (Code::OneColumn, _) => format!("{what}: if you have to wait, one column is the reason ({sure})."),
            (Code::ColumnsTogether, Felt::Yes) => format!("{what}: a few columns that belong together are the reason ({sure})."),
            (Code::ColumnsTogether, _) => format!("{what}: if you have to wait, a few columns that belong together are the reason ({sure})."),
            (Code::Nothing, _) => format!("{what}: no formula hangs on something that is always calculated."),
            (Code::OnlyWhenAsked, _) => format!("{what}: nothing is calculated, because the workbook is set to \"by hand\"."),
            (Code::OneOfThese, Felt::Yes) => format!("{what}: the reason is one of the columns below ({sure})."),
            (Code::OneOfThese, _) => format!("{what}: the file does not say how long this takes. If you have to wait, it is one of the columns below ({sure})."),
            (Code::Spread, _) => format!("{what}: no single column is the reason, the work is spread ({sure})."),
            (Code::NotTheFormulas, Felt::Hardly) => format!("{what}: the formulas are most probably not the reason. Only a very old computer could feel them."),
            (Code::NotTheFormulas, _) => format!("{what}: the formulas are not the reason ({sure})."),
            (Code::NotKnown, _) => format!("{what}: what could be slow cannot be known from the file."),
            (Code::NoFormulas, _) => format!("{what}: there is nothing to calculate."),
            (Code::WhatIfTable, _) => format!("{what}: a what-if table is the reason ({sure})."),
            (Code::PerhapsColourRules, _) => format!("{what}: not the formulas, but perhaps the rules for colours, while their sheet is visible."),
        }
    };
    let _ = writeln!(o, "{}", say(a.open_code, "Calculating everything once"));
    let _ = writeln!(o, "  {}", time(of_wall(a.total_wall, a)));
    let but = |o: &mut String, again: bool| {
        for w in a.but(again) {
            let _ = writeln!(
                o,
                "  But: {}",
                match w {
                    "columns_with_unknown_time" => "there are columns whose time the file does not tell. Each of them could be worse",
                    "circles_with_rounds" => "there are circles, and nobody knows how many rounds they need",
                    _ => "rules for colours work while their sheet is visible, and they could be worse",
                }
            );
        }
    };
    but(&mut o, false);
    if a.open_code.code == Code::Spread {
        for k in a.common() {
            let f = t.functions.get(k.func as usize).map_or(String::new(), |f| format!(" {}", f.name));
            let _ = writeln!(
                o,
                "  {:.0}% to {:.0}% of the work: {}{}{} in {} columns on {} sheets",
                k.share.lo * 100.0,
                k.share.hi * 100.0,
                k.why.word().replace('_', " "),
                f,
                if k.grow { " (the area grows)" } else { "" },
                k.columns,
                k.sheets
            );
        }
    }
    let _ = writeln!(o, "{}", say(a.again_code, "After every change, wherever you type"));
    let _ = writeln!(
        o,
        "  {} formulas{}, {}",
        group(a.again.formulas as f64),
        if a.again.perhaps > 0 { format!(" for sure and {} perhaps", group(a.again.perhaps as f64)) } else { String::new() },
        time(of_wall(a.again_wall, a))
    );
    but(&mut o, true);
    let mut order: Vec<_> = a.columns.iter().collect();
    order.sort_by(|x, y| ((y.verdict.part == Part::Main) as u8).cmp(&((x.verdict.part == Part::Main) as u8)).then(y.work.middle().total_cmp(&x.work.middle())));
    if !order.is_empty() {
        let _ = writeln!(o, "\nColumns, the dearest first");
    }
    for c in order.iter().take(top) {
        let f = if c.func == NONE { String::new() } else { format!(" {}", t.functions[c.func as usize].name) };
        let v = &c.verdict;
        let _ = writeln!(o, "  {}: {}, {} ({})", place(c.sheet, c.col, c.to), v.part.word(), v.sure.word().replace('_', " "), v.proof.replace('_', " "));
        let _ = writeln!(o, "    between {:.0}% and {:.0}% of all the work", v.share.lo * 100.0, v.share.hi * 100.0);
        let _ = writeln!(o, "    {} formulas read {} to {} cells; {}", group(c.formulas as f64), group(c.cells.lo), group(c.cells.hi), time(seconds(c.work, c.par, a)));
        let _ = writeln!(
            o,
            "    why: {}{}{}{}",
            c.why.word(),
            f,
            if c.grow { ", the area grows with every row" } else { "" },
            if c.whole {
                ", whole columns"
            } else if c.across && c.to > c.col {
                ", the area grows from column to column"
            } else {
                ""
            }
        );
        if c.again.perhaps > 0 {
            let _ = writeln!(o, "    {} of them are perhaps calculated after every change", group(c.again.perhaps as f64));
        }
        if c.again.formulas > 0 {
            let _ = writeln!(o, "    {} of them are calculated after every change", group(c.again.formulas as f64));
        }
        for p in &c.patterns {
            let f = if p.func == NONE { String::new() } else { format!(" {}", t.functions[p.func as usize].name) };
            let _ = writeln!(o, "    {:.0} to {:.0}% of it: {}{}", p.cheap.min(p.dear) * 100.0, p.cheap.max(p.dear) * 100.0, p.id.replace('_', " "), f);
        }
        if let Some(b) = &c.better {
            let _ = match (b.formula.is_empty(), show >= Show::Formulas) {
                (true, _) => writeln!(o, "    a quicker form exists ({}), but in this file it could give another result, so it is not shown", b.kind.replace('_', " ")),
                (false, false) => writeln!(o, "    a quicker form exists ({}), and everything that could change the result was looked up: see it with --show formulas", b.kind.replace('_', " ")),
                (false, true) if !b.proven && !a.unproven => writeln!(o, "    a quicker form exists ({}), but the real program has not confirmed it yet, so it is not shown", b.kind.replace('_', " ")),
                (false, true) => writeln!(o, "    instead: {}   in {}, filled to {}", clean(&b.formula), b.cell, b.to),
            };
        }
        if show >= Show::Formulas {
            let _ = writeln!(o, "    ={}", clean(&String::from_utf8_lossy(a.groups.text(c.group))));
        }
    }
    for b in &a.beside {
        let _ = writeln!(
            o,
            "  {}: {} with {} cells, {} ({}); {}",
            sheet(b.sheet),
            b.kind.replace('_', " "),
            group(b.cells as f64),
            b.verdict.part.word(),
            b.verdict.sure.word().replace('_', " "),
            time(seconds(b.work, ALONE, a))
        );
    }
    let _ = writeln!(o, "\nWhat makes the file big");
    for s in a.size.iter().filter(|s| s.packed * 50 >= a.bytes) {
        let on = s.sheet.map(|n| format!(", {}", sheet(n))).unwrap_or_default();
        let _ = writeln!(o, "  {:>12} bytes  {}{}", group(s.packed as f64), s.kind.replace('_', " "), on);
    }
    for f in &a.findings {
        let on = f.sheet.map(|n| format!(", {}", sheet(n))).unwrap_or_default();
        let _ = writeln!(o, "  found: {} {}{}{}", group(f.count as f64), f.id.replace('_', " "), on, if f.packed > 0 { format!(" ({} bytes)", group(f.packed as f64)) } else { String::new() });
    }
    let _ = writeln!(o, "\nNot known: {}", a.not_known(t).join(", ").replace('_', " "));
    o
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (mut file, mut as_json, mut show, mut top, mut cores, mut prices, mut clock) = (None, false, Show::Bare, 10usize, 0u32, PRICES.to_string(), false);
    let wrong = |w: &str| {
        eprintln!("{w}\n\n{ME}{HELP}");
        ExitCode::from(2)
    };
    let (mut program, mut unproven) = (None, false);
    while let Some(a) = args.next() {
        match a.as_str() {
            "-h" | "--help" => {
                print!("{ME}{HELP}");
                return ExitCode::SUCCESS;
            }
            "--json" => as_json = true,
            "--time" => clock = true,
            "--unproven" => unproven = true, // only for the proofs, therefore not in the help
            "--show" => match args.next().as_deref().and_then(Show::from) {
                Some(s) => show = s,
                None => return wrong("--show needs bare, names or formulas"),
            },
            "--top" | "--cores" => match args.next().and_then(|n| n.parse::<u32>().ok()) {
                Some(n) if a == "--top" => top = n as usize,
                Some(n) if n > 0 => cores = n,
                _ => return wrong("a number is missing"),
            },
            // The build numbers decide which of the newer versions keeps an index. The table of prices says from which one on.
            "--program" => match args.next().as_deref() {
                Some("365") => program = Some(Version::Build(u32::MAX)),
                Some("2024") => program = Some(Version::Build(17932)),
                Some("2021") => program = Some(Version::Build(14332)),
                Some("2019") => program = Some(Version::Build(10417)),
                Some("2016" | "older") => program = Some(Version::Old),
                Some("unknown") => program = Some(Version::NotKnown),
                _ => return wrong("--program needs 365, 2024, 2021, 2019, 2016, older or unknown"),
            },
            "--prices" => match args.next().map(std::fs::read_to_string) {
                Some(Ok(t)) => prices = t,
                _ => return wrong("the table of prices cannot be read"),
            },
            a if a.starts_with("--") => return wrong("unknown option"),
            _ if file.is_none() => file = Some(a),
            _ => return wrong("only one file at a time"),
        }
    }
    let Some(path) = file else { return wrong("a file is missing") };
    let tables = match Tables::new(&prices) {
        Ok(t) => t,
        Err(line) => return wrong(&format!("line {line} of the table of prices is wrong")),
    };
    if cores == 0 {
        cores = std::thread::available_parallelism().map_or(1, |n| n.get() as u32);
    }
    let begin = Instant::now();
    let answer = File::open(&path).and_then(|f| f.metadata().map(|m| (f, m.len()))).map_err(|_| Problem::Read).and_then(|(f, n)| {
        let mut disk = Disk(f, n);
        let mut ask = |program| analyse(&mut disk, &tables, &Options { cores, headings: show >= Show::Names, program, unproven });
        let a = ask(program)?;
        // A file of an old program: is it slow in a new one too?
        let newer = if engine_say::needs_a_second_look(&a, program.is_some()) { ask(Some(Version::Build(u32::MAX))).ok() } else { None };
        let talk = engine_say::talk(&a, &tables, newer.as_ref());
        Ok((a, talk))
    });
    if clock {
        eprintln!("{:.3} s", begin.elapsed().as_secs_f64());
    }
    let (text, code) = match &answer {
        Ok((a, talk)) if as_json => (json(a, &tables, show, &|j| engine_say::write(talk, a, j)) + "\n", 0),
        Ok((a, _)) => (words(a, &tables, show, top), 0),
        Err(p) if as_json => (problem(*p) + "\n", 1),
        Err(p) => (format!("The file cannot be read: {} {}\n", p.code().replace('_', " "), p.place()), 1),
    };
    let _ = std::io::stdout().write_all(text.as_bytes());
    ExitCode::from(code)
}
