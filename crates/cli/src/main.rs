//! The command line program: the same engine and the same sentences as the page.

mod text;

use engine_core::answer::{analyse, Answer, Options};
use engine_core::book::Version;
use engine_core::report::{json, problem, Json, Show};
use engine_core::source::{Problem, Source};
use engine_core::table::{Tables, PRICES};
use engine_say::words::{clean, Lang, Mine, Speaker, Texts};
use engine_say::{own, Talk, Typed};
use std::{
    fs::File,
    io::{IsTerminal, Read, Seek, SeekFrom, Write},
    process::ExitCode,
    time::Instant,
};
use text::{Limits, Page, Row, Tone};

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

/// What the person has asked for.
struct Asked {
    check: bool,
    file: Option<String>,
    all: bool,
    as_json: bool,
    show: Option<Show>,
    program: Option<Version>,
    wait: Option<f64>,
    limits: Limits,
    lang: Option<Lang>,
    help: bool,
    version: bool,
    // Only for proofs and measurements, therefore not in the help.
    prices: Option<String>,
    cores: u32,
    clock: bool,
    unproven: bool,
}
enum Wrong {
    Option(String),
    Value(String),
    File,
    Limit,
}

fn language(name: &str) -> Option<Lang> {
    match name {
        "en" => Some(Lang::English),
        "ar" => Some(Lang::Arabic),
        _ => None,
    }
}
/// `20MB`, `500kB`, `1.5GB` or plain bytes. A thousand, as in the sizes that the answer shows.
fn bytes(s: &str) -> Option<u64> {
    let digits = s.trim_end_matches(|c: char| c.is_ascii_alphabetic());
    let times = match s[digits.len()..].to_ascii_lowercase().as_str() {
        "" | "b" => 1.0,
        "k" | "kb" => 1e3,
        "m" | "mb" => 1e6,
        "g" | "gb" => 1e9,
        _ => return None,
    };
    digits.parse::<f64>().ok().filter(|n| n.is_finite() && *n >= 0.0).map(|n| (n * times).round() as u64)
}

fn asked(args: &[String]) -> Result<Asked, Wrong> {
    let mut a = Asked {
        check: false,
        file: None,
        all: false,
        as_json: false,
        show: None,
        program: None,
        wait: None,
        limits: Limits { cells: None, seconds: None, bytes: None },
        lang: None,
        help: false,
        version: false,
        prices: None,
        cores: 0,
        clock: false,
        unproven: false,
    };
    let mut rest = args.iter().map(|s| s.as_str()).peekable();
    if rest.peek() == Some(&"check") {
        a.check = true;
        rest.next();
    }
    let mut only_files = false;
    while let Some(one) = rest.next() {
        let wrong = || Wrong::Value(one.to_string());
        let mut value = || rest.next().ok_or_else(|| Wrong::Value(one.to_string()));
        match one {
            _ if only_files || !one.starts_with('-') || one == "-" => {
                if a.file.replace(one.to_string()).is_some() {
                    return Err(Wrong::File);
                }
            }
            "--" => only_files = true,
            "-h" | "--help" => a.help = true,
            "-V" | "--version" => a.version = true,
            "--all" if !a.check => a.all = true,
            "--json" => a.as_json = true,
            "--lang" => a.lang = Some(language(value()?).ok_or_else(wrong)?),
            "--show" if !a.check => a.show = Some(Show::from(value()?).ok_or_else(wrong)?),
            "--wait" => {
                let seconds = value()?.parse::<f64>().ok().filter(|s| (1.0..=86_400.0).contains(s));
                a.wait = Some(seconds.ok_or_else(wrong)?);
            }
            // The build numbers decide which of the newer versions keeps an index. The table of prices says from which one on.
            "--program" => {
                a.program = Some(match value()? {
                    "365" => Version::Build(u32::MAX),
                    "mac" => Version::Mac,
                    "2024" => Version::Build(17932),
                    "2021" => Version::Build(14332),
                    "2019" => Version::Build(10417),
                    "2016" | "older" => Version::Old,
                    "unknown" => Version::NotKnown,
                    _ => return Err(wrong()),
                })
            }
            "--max-cells" if a.check => a.limits.cells = Some(value()?.replace([',', '_'], "").parse().map_err(|_| wrong())?),
            "--max-seconds" if a.check => a.limits.seconds = Some(value()?.parse::<f64>().ok().filter(|s| s.is_finite() && *s >= 0.0).ok_or_else(wrong)?),
            "--max-size" if a.check => a.limits.bytes = Some(bytes(value()?).ok_or_else(wrong)?),
            "--prices" => a.prices = Some(std::fs::read_to_string(value()?).map_err(|_| wrong())?),
            "--cores" => a.cores = value()?.parse::<u32>().ok().filter(|n| *n > 0).ok_or_else(wrong)?,
            "--time" => a.clock = true,
            "--unproven" => a.unproven = true,
            _ => return Err(Wrong::Option(one.to_string())),
        }
    }
    if a.help || a.version {
        return Ok(a);
    }
    if a.file.is_none() {
        return Err(Wrong::File);
    }
    if a.check && a.limits.cells.is_none() && a.limits.seconds.is_none() && a.limits.bytes.is_none() {
        return Err(Wrong::Limit);
    }
    Ok(a)
}

/// The first one of these that says something counts, as for every other program.
fn surroundings(names: &[&str]) -> String {
    names.iter().filter_map(|n| std::env::var(n).ok()).find(|v| !v.is_empty()).unwrap_or_default()
}

fn help(t: &Texts) -> Vec<Row> {
    let arabic = t.lang == Lang::Arabic;
    let mut out: Vec<Row> = Vec::new();
    let one = |s: String, tone| vec![(s, tone)];
    let blank = " ".repeat(26);
    let mut block = |all: &[(String, &str)]| {
        for (what, key) in all {
            let text = clean(t.get(key));
            if arabic || what.len() > 22 {
                out.push(one(format!("  {what}"), Tone::Strong));
                let before = if arabic { "  " } else { &blank };
                out.extend(text::wrap(&text, before, before).into_iter().map(|l| one(l, Tone::Plain)));
            } else {
                for (i, l) in text::wrap(&text, &blank, &blank).into_iter().enumerate() {
                    out.push(if i == 0 { vec![(format!("  {what:<24}"), Tone::Strong), (l[26..].to_string(), Tone::Plain)] } else { one(l, Tone::Plain) });
                }
            }
        }
        out.push(one(String::new(), Tone::Plain));
    };
    block(&[(format!("{ME} FILE"), "cli.usage.one"), (format!("{ME} check FILE"), "cli.usage.check")]);
    block(
        &[
            ("--all", "cli.opt.all"),
            ("--wait SECONDS", "cli.opt.wait"),
            ("--program 2016|2019|2021|2024|365|mac", "cli.opt.program"),
            ("--show bare|names|formulas", "cli.opt.show"),
            ("--json", "cli.opt.json"),
            ("--lang en|ar", "cli.opt.lang"),
            ("--max-cells N  --max-seconds N  --max-size 20MB", "cli.opt.max"),
        ]
        .map(|(a, k)| (a.to_string(), k)),
    );
    for key in ["cli.safe", "cli.ends"] {
        out.extend(text::wrap(&clean(t.get(key)), "", "").into_iter().map(|l| one(l, Tone::Plain)));
    }
    out
}

/// Colours are only for a terminal, and only when nobody has switched them off.
fn paint(rows: &[Row], colours: bool) -> String {
    let mut o = String::new();
    for row in rows {
        let mut line = String::new();
        for (s, tone) in row {
            let code = match tone {
                Tone::Plain => "",
                Tone::Strong => "1",
                Tone::Quiet => "2",
                Tone::Worst => "33",
            };
            if colours && !code.is_empty() && !s.is_empty() {
                line += &format!("\x1b[{code}m{s}\x1b[0m");
            } else {
                line += s;
            }
        }
        o += line.trim_end();
        o.push('\n');
    }
    o
}

fn not_read(t: &Texts, file: &str, p: Option<Problem>) -> String {
    let pair = |head: &str, text: &str| format!("{}. {}", t.get(head), t.get(text));
    let ending = file.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    let kind = |key: &str| format!("{}. {}", t.get("no.kind.head"), t.fill(key, &[("file", file)]));
    let reason = match p {
        None => t.get("cli.no.file").into(),
        Some(p) => match p.code() {
            "password" => pair("no.password.head", "no.password.text"),
            "cut_off" | "damaged" => pair("no.damaged.head", "no.damaged.text"),
            "old_xls" | "binary_workbook" => kind("no.kind.old"),
            "other_document" | "not_a_workbook" if ending == "csv" || ending == "txt" => kind("no.kind.csv"),
            "other_document" | "not_a_workbook" => kind("no.kind.other"),
            "too_big" => t.get("cli.too.large").into(),
            _ => pair("no.moved.head", "no.moved.text"),
        },
    };
    let reason = reason.trim_end_matches('.').to_string() + ".";
    t.fill("cli.not", &[("file", file), ("reason", &reason)])
}

/// `check` for programs. Its own small format: the numbers, the limits, and which of them are broken.
fn checked(a: &Answer, talk: &Talk, l: &Limits, over: &[(&'static str, String, String)], scale: f64) -> String {
    let mut j = Json::new();
    j.open('{');
    j.key("format").text("sheet-cost-check/1");
    j.key("within").yes(over.is_empty());
    j.key("over").open('[');
    over.iter().for_each(|o| j.text(o.0));
    j.close(']');
    j.key("cells").int(text::most_cells(a));
    j.key("seconds").num(talk.own.about * scale);
    j.key("bytes").int(a.bytes);
    j.key("columns_of_unknown_time").int(text::unknown_columns(a));
    j.key("limits").open('{');
    if let Some(n) = l.cells {
        j.key("max_cells").int(n);
    }
    if let Some(n) = l.seconds {
        j.key("max_seconds").num(n);
    }
    if let Some(n) = l.bytes {
        j.key("max_size").int(n);
    }
    j.close('}');
    j.key("prices").text(a.basis().word());
    j.close('}');
    j.end()
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
    let locale = surroundings(&["LC_ALL", "LC_MESSAGES", "LANG"]);
    // The language counts for mistakes in the call too, so it is looked for before anything else.
    let wanted = args.windows(2).find(|w| w[0] == "--lang").and_then(|w| language(&w[1]));
    let t = Texts::new(wanted.unwrap_or(if locale.starts_with("ar") { Lang::Arabic } else { Lang::English }));
    let plain = std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty());
    let print = |rows: &[Row]| {
        // Somebody may stop reading in the middle (`| head`): that is no mistake.
        let _ = std::io::stdout().write_all(paint(rows, !plain && std::io::stdout().is_terminal()).as_bytes());
    };
    let complain = |s: &str| {
        let rows: Vec<Row> = text::wrap(&clean(s), "", "").into_iter().map(|l| vec![(l, Tone::Plain)]).collect();
        eprint!("{}", paint(&rows, false));
    };
    let asked = match asked(&args) {
        Ok(a) => a,
        Err(w) => {
            complain(&match w {
                Wrong::Option(s) => t.fill("cli.wrong.option", &[("what", &s)]),
                Wrong::Value(s) => t.fill("cli.wrong.value", &[("what", &s)]),
                Wrong::File => t.get("cli.wrong.file").into(),
                Wrong::Limit => t.get("cli.wrong.limit").into(),
            });
            eprint!("\n{}", paint(&help(&t), false));
            return ExitCode::from(2);
        }
    };
    if asked.version {
        println!("{ME} {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    if asked.help {
        print(&help(&t));
        return ExitCode::SUCCESS;
    }
    let path = asked.file.unwrap_or_default();
    let tables = match Tables::new(asked.prices.as_deref().unwrap_or(PRICES)) {
        Ok(t) => t,
        Err(line) => {
            eprintln!("line {line} of the table of prices is wrong"); // only with --prices, which is no option for people
            return ExitCode::from(2);
        }
    };
    let cores = if asked.cores > 0 { asked.cores } else { std::thread::available_parallelism().map_or(1, |n| n.get() as u32) };
    // Text is for the person at this computer. What a program writes down may go anywhere, so it holds nothing out of the cells unless somebody asks for it.
    let show = asked.show.unwrap_or(if asked.as_json { Show::Bare } else { Show::Formulas });
    let name = clean(std::path::Path::new(&path).file_name().map_or(&path, |n| n.to_str().unwrap_or(&path)));
    let begin = Instant::now();
    let opened = File::open(&path).ok().and_then(|f| f.metadata().ok().filter(|m| m.is_file()).map(|m| Disk(f, m.len())));
    let answer = opened.map(|mut disk| {
        let mut ask = |program| analyse(&mut disk, &tables, &Options { cores, headings: show >= Show::Names, program, unproven: asked.unproven });
        let a = ask(asked.program)?;
        // A file of an old program: is it slow in a new one too?
        let newer = if engine_say::needs_a_second_look(&a, asked.program.is_some()) { ask(Some(Version::Build(u32::MAX))).ok() } else { None };
        let talk = engine_say::talk(&a, &tables, newer.as_ref());
        Ok((a, talk))
    });
    if asked.clock {
        eprintln!("{:.3} s", begin.elapsed().as_secs_f64());
    }
    let (a, talk) = match answer {
        Some(Ok(x)) => x,
        other => {
            let p = other.and_then(|r| r.err());
            if asked.as_json {
                println!("{}", problem(p.unwrap_or(Problem::Read)));
            } else {
                complain(&not_read(&t, &name, p));
            }
            return ExitCode::from(2);
        }
    };

    // An own time belongs to an answer that speaks of slow formulas. For a quick file it can only say that the time comes from somewhere else.
    let (mine, too_long) = match own(&talk.own, asked.wait) {
        Typed::Fits { scale } if matches!(talk.ask.key, "ask.start.slow" | "ask.start.unknown") => (asked.wait.map(|seconds| Mine { scale, seconds }), None),
        Typed::TooLong => (None, asked.wait),
        _ => (None, None),
    };
    let say = Speaker { texts: &t, a: &a, show, own: mine };
    let too_long = too_long.map(|s| say.too_long(&talk.own, s));
    let blocks = cfg!(windows) || surroundings(&["LC_ALL", "LC_CTYPE", "LANG"]).to_ascii_lowercase().replace('-', "").contains("utf8");
    let mut page = Page { say: &say, tables: &tables, blocks, all: asked.all, rows: Vec::new() };
    if asked.check {
        let over = text::broken(&asked.limits, &a, &talk, &say);
        if asked.as_json {
            println!("{}", checked(&a, &talk, &asked.limits, &over, mine.map_or(1.0, |m| m.scale)));
            return ExitCode::from(!over.is_empty() as u8);
        }
        for (_, value, limit) in &over {
            page.text(&clean(&t.fill("cli.over", &[("file", &name), ("value", value), ("limit", limit)])), "", Tone::Strong);
        }
        if over.is_empty() {
            let n = t.count("say.cells", text::most_cells(&a));
            page.text(&clean(&t.fill("cli.good", &[("file", &name), ("n", &n), ("size", &t.size(a.bytes))])), "", Tone::Plain);
        } else {
            page.text(&say.line(&talk.first), "", Tone::Plain);
        }
        let unknown = text::unknown_columns(&a);
        if unknown > 0 && (asked.limits.cells.is_some() || asked.limits.seconds.is_some()) {
            page.text(&t.fill("cli.unknown", &[("n", &t.count("count.columns", unknown))]), "", Tone::Plain);
        }
        print(&page.rows);
        return ExitCode::from(!over.is_empty() as u8);
    }
    if asked.as_json {
        let _ = std::io::stdout().write_all((json(&a, &tables, show, &|j| engine_say::write(&talk, &a, j)) + "\n").as_bytes());
    } else {
        page.answer(&talk, &a, too_long);
        print(&page.rows);
    }
    ExitCode::SUCCESS
}
