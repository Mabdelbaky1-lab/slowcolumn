//! Everything around the cells: the list of sheets, names, tables, links to other workbooks, the settings for the calculation, and what the parts of the container are.

use crate::formula::Sheets;
use crate::inflate::{unpack, Flow, Meter, Sink};
use crate::sheet::{rect, Rect};
use crate::source::{Problem, Source};
use crate::xml::{plain, Reader, Tag, Walk};
use crate::zip::Zip;
use alloc::{collections::BTreeMap, format, string::String, vec, vec::Vec};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SheetKind {
    Cells,
    /// A sheet that is only a chart, an old dialog, or an old macro sheet.
    Other,
}

pub struct SheetInfo {
    pub name: String,
    pub part: Option<usize>,
    pub kind: SheetKind,
    pub hidden: bool,
    /// Hidden in a way that the menu "Unhide" does not show.
    pub very_hidden: bool,
    rel: Vec<u8>,
}

pub struct Name {
    pub scope: Option<u16>,
    pub text: Vec<u8>,
}

pub struct Table {
    pub sheet: u16,
    pub area: Rect,
    pub header: u32,
    pub totals: u32,
    pub columns: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LinkKind {
    Web,
    Network,
    Disk,
    SameFolder,
    /// A running program (DDE or OLE).
    Program,
    Unknown,
}
impl LinkKind {
    pub fn word(&self) -> &'static str {
        match self {
            LinkKind::Web => "web",
            LinkKind::Network => "network",
            LinkKind::Disk => "disk",
            LinkKind::SameFolder => "same_folder",
            LinkKind::Program => "program",
            LinkKind::Unknown => "unknown",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mode {
    #[default]
    Automatic,
    /// Automatic except what-if tables.
    NoTables,
    Manual,
}

/// The settings that travel with the workbook.
#[derive(Clone, Debug, Default)]
pub struct Calc {
    pub mode: Mode,
    /// Which version of the calculation the last program had. 0: not in the file.
    pub engine: u32,
    /// Calculate everything when the file opens.
    pub full_on_load: bool,
    /// Calculate everything at every change.
    pub force_full: bool,
    pub iterate: bool,
    pub iterations: u32,
    pub one_thread: bool,
    pub threads: Option<u32>,
    pub rounded: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Writer {
    ExcelWindows,
    ExcelMac,
    ExcelWeb,
    /// It says that it is Excel, but not on which system.
    Excel,
    LibreOffice,
    GoogleSheets,
    Library,
    Other,
    #[default]
    Unknown,
}
impl Writer {
    pub fn word(&self) -> &'static str {
        match self {
            Writer::ExcelWindows => "excel_windows",
            Writer::ExcelMac => "excel_mac",
            Writer::ExcelWeb => "excel_web",
            Writer::Excel => "excel",
            Writer::LibreOffice => "libreoffice",
            Writer::GoogleSheets => "google_sheets",
            Writer::Library => "library",
            Writer::Other => "other",
            Writer::Unknown => "unknown",
        }
    }
}

/// Which program calculates the workbook. It decides whether an index is used for searches and for sums with conditions.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Version {
    /// The build number of the program for Windows, for example 16130.
    Build(u32),
    /// Microsoft 365 for the Mac. Its number is a date, so no file says it: a person chooses it. What it does was measured, see prices.tsv.
    Mac,
    /// Older than the first builds that have an index.
    Old,
    NotKnown,
}

#[derive(Default)]
pub struct Styles {
    pub cell_formats: u64,
    pub named: u64,
    pub conditional: u64,
    pub number_formats: u64,
}

#[derive(Default)]
pub struct Book {
    pub sheets: Vec<SheetInfo>,
    by_name: BTreeMap<String, u16>,
    pub names: BTreeMap<(String, u16), Name>,
    pub names_all: u64,
    pub names_dead: u64,
    pub names_hidden: u64,
    /// Names that point nowhere and that the list of names does not show.
    pub names_dead_hidden: u64,
    pub tables: BTreeMap<String, Table>,
    pub links: Vec<LinkKind>,
    pub calc: Calc,
    /// The number that the program wrote into the file. It means something else in each program: see `version`.
    pub build: u32,
    pub edited: u32,
    pub writer: Writer,
    pub strict: bool,
    pub shared_editing: bool,
    /// Nobody can add or move sheets without a password.
    pub locked: bool,
    pub dynamic: Vec<bool>,
    pub styles: Styles,
    pub drawings: u64,
    pub drawings_hidden: u64,
    pub comments: u64,
    pub strings: (u64, u64),
    /// The part with the shared texts.
    pub texts: Option<usize>,
    pub connections: u64,
    pub refresh_on_open: u64,
    pub power_query: bool,
    pub macros: bool,
    /// When it was saved last, as `2026-12-27T10:00:00Z`. Empty: not in the file, or written in another way.
    pub saved: String,
}

/// Names without a sheet of their own.
pub const EVERYWHERE: u16 = u16::MAX;

impl Book {
    /// The program that saved the file last. Its number has to be translated: the one for Windows adds 10,000 to its build,
    /// the one for the Mac writes 10,000 + month x 100 + day, and the year is missing.
    pub fn version(&self) -> Version {
        match (self.writer, self.edited, self.build) {
            (Writer::ExcelWindows, 7.., 10_001..) => Version::Build(self.build - 10_000),
            // First editions of 2016 and everything before them
            (Writer::ExcelWindows | Writer::ExcelMac, 1..=6, 1..) => Version::Old,
            _ => Version::NotKnown,
        }
    }
}

impl Sheets for Book {
    fn sheet(&self, name: &[u8]) -> Option<u16> {
        let s = String::from_utf8_lossy(name).replace("''", "'").to_lowercase();
        self.by_name.get(&s).copied()
    }
}

fn lower(d: &[u8]) -> String {
    String::from_utf8_lossy(d).to_lowercase()
}

/// Reads one part with a small reader.
fn walk<R: Reader>(src: &mut dyn Source, zip: &Zip, part: usize, meter: &mut Meter, to: &mut R) -> Result<(), Problem> {
    let place = zip.place(src, part)?;
    unpack(src, place, &mut Walk::new(to), meter)
}

/// The first bytes of a part, for parts that nobody has to read completely.
struct Head {
    text: Vec<u8>,
    most: usize,
}
impl Sink for Head {
    fn take(&mut self, d: &[u8], _last: bool) -> Result<Flow, Problem> {
        let n = d.len().min(self.most - self.text.len());
        self.text.extend_from_slice(&d[..n]);
        Ok(if self.text.len() >= self.most { Flow::Enough } else { Flow::Used(d.len()) })
    }
}
fn head(src: &mut dyn Source, zip: &Zip, part: usize, most: usize, meter: &mut Meter) -> Vec<u8> {
    let mut h = Head { text: Vec::new(), most };
    let Ok(place) = zip.place(src, part) else { return Vec::new() };
    let _ = unpack(src, place, &mut h, meter);
    h.text
}

struct Rel {
    id: Vec<u8>,
    kind: String,
    target: String,
    outside: bool,
}
#[derive(Default)]
struct Rels(Vec<Rel>);
impl Reader for Rels {
    fn tag(&mut self, t: Tag) -> Result<Flow, Problem> {
        if t.name == b"Relationship" && t.open {
            let kind = lower(t.get(b"Type").unwrap_or(b""));
            self.0.push(Rel {
                id: t.text(b"Id").unwrap_or_default(),
                kind: kind.rsplit('/').next().unwrap_or("").into(),
                target: String::from_utf8_lossy(&t.text(b"Target").unwrap_or_default()).into(),
                outside: t.get(b"TargetMode").is_some_and(|m| m.eq_ignore_ascii_case(b"External")),
            });
        }
        Ok(Flow::Used(0))
    }
}

/// The full name of a target that is written relative to the part it belongs to.
fn target_name(of: &str, target: &str) -> String {
    let t = target.replace('\\', "/");
    let mut path: Vec<&str> = if t.starts_with('/') { vec![] } else { of.split('/').collect::<Vec<_>>().split_last().map_or(vec![], |x| x.1.to_vec()) };
    for p in t.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                path.pop();
            }
            p => path.push(p),
        }
    }
    path.join("/").replace("%20", " ")
}
fn rels_of(src: &mut dyn Source, zip: &Zip, part: &str, meter: &mut Meter) -> Result<Vec<Rel>, Problem> {
    let (dir, file) = part.rsplit_once('/').unwrap_or(("", part));
    let name = if dir.is_empty() { format!("_rels/{file}.rels") } else { format!("{dir}/_rels/{file}.rels") };
    let mut r = Rels::default();
    if let Some(p) = zip.find(&name) {
        walk(src, zip, p, meter, &mut r)?;
    }
    Ok(r.0)
}

#[derive(Default)]
struct BookXml {
    book: Book,
    links: Vec<Vec<u8>>,
    name: Option<(String, u16, bool)>,
    text: Vec<u8>,
    root: bool,
}
impl Reader for BookXml {
    fn tag(&mut self, t: Tag) -> Result<Flow, Problem> {
        let b = &mut self.book;
        if !self.root {
            self.root = true;
            if t.name != b"workbook" {
                return Err(Problem::OtherDocument);
            }
            b.strict = crate::xml::Attrs(t.rest).any(|(_, v)| v.starts_with(b"http://purl.oclc.org/ooxml/"));
        }
        match (t.name, t.open) {
            (b"sheet", true) => {
                if b.sheets.len() >= 10_000 {
                    return Err(Problem::TooBig("sheets"));
                }
                let name: String = String::from_utf8_lossy(&t.text(b"name").unwrap_or_default()).into();
                b.by_name.entry(name.to_lowercase()).or_insert(b.sheets.len() as u16);
                b.sheets.push(SheetInfo {
                    name,
                    part: None,
                    kind: SheetKind::Other,
                    hidden: t.get(b"state").is_some_and(|s| s != b"visible"),
                    very_hidden: t.get(b"state") == Some(b"veryHidden"),
                    rel: t.text(b"id").unwrap_or_default(),
                });
            }
            (b"externalReference", true) => self.links.push(t.text(b"id").unwrap_or_default()),
            (b"definedName", true) => {
                let scope = t.number(b"localSheetId").map_or(EVERYWHERE, |n| n.min(EVERYWHERE as u64 - 1) as u16);
                self.name = Some((lower(&t.text(b"name").unwrap_or_default()), scope, t.yes(b"hidden") == Some(true)));
                self.text.clear();
            }
            (b"definedName", false) => {
                if let Some((name, scope, hidden)) = self.name.take() {
                    b.names_all += 1;
                    b.names_hidden += hidden as u64;
                    // Only names that are nothing but a lost place. One with a function or several places can still work somewhere.
                    let dead = self.text.windows(5).any(|w| w == b"#REF!") && !self.text.iter().any(|c| matches!(c, b'(' | b',' | b';'));
                    b.names_dead += dead as u64;
                    b.names_dead_hidden += (dead && hidden) as u64;
                    if self.text.len() <= 65_536 {
                        b.names.insert((name, scope), Name { scope: (scope != EVERYWHERE).then_some(scope), text: self.text.clone() });
                    }
                }
            }
            (b"fileVersion", true) => {
                b.build = t.number(b"rupBuild").unwrap_or(0) as u32;
                b.edited = t.number(b"lastEdited").unwrap_or(0) as u32;
                if t.get(b"appName") == Some(b"xl") {
                    b.writer = Writer::Excel;
                } else if t.get(b"appName").is_some_and(|a| a.eq_ignore_ascii_case(b"calc")) {
                    b.writer = Writer::LibreOffice;
                }
            }
            (b"workbookProtection", true) => b.locked |= t.yes(b"lockStructure") == Some(true),
            (b"calcPr", true) => {
                let c = &mut b.calc;
                c.mode = match t.get(b"calcMode") {
                    Some(b"manual") => Mode::Manual,
                    Some(b"autoNoTable") => Mode::NoTables,
                    _ => Mode::Automatic,
                };
                c.engine = t.number(b"calcId").unwrap_or(0) as u32;
                c.full_on_load = t.yes(b"fullCalcOnLoad") == Some(true);
                c.force_full = t.yes(b"forceFullCalc") == Some(true);
                c.iterate = t.yes(b"iterate") == Some(true);
                // The program itself allows at most 32,767 rounds.
                c.iterations = t.number(b"iterateCount").unwrap_or(100).min(32_767) as u32;
                c.one_thread = t.yes(b"concurrentCalc") == Some(false);
                c.threads = t.number(b"concurrentManualCount").map(|n| n as u32);
                c.rounded = t.yes(b"fullPrecision") == Some(false);
            }
            _ => {}
        }
        Ok(Flow::Used(0))
    }
    fn text(&mut self, raw: &[u8], verbatim: bool) {
        if self.name.is_some() {
            if verbatim {
                self.text.extend_from_slice(raw)
            } else {
                plain(raw, &mut self.text)
            }
        }
    }
}

#[derive(Default)]
struct TableXml {
    name: String,
    table: Option<Table>,
}
impl Reader for TableXml {
    fn tag(&mut self, t: Tag) -> Result<Flow, Problem> {
        if t.name == b"table" && t.open {
            self.name = lower(&t.text(b"displayName").or_else(|| t.text(b"name")).unwrap_or_default());
            if let Some(area) = t.get(b"ref").and_then(rect) {
                self.table = Some(Table {
                    sheet: 0,
                    area,
                    header: t.number(b"headerRowCount").unwrap_or(1).min(area.rows()) as u32,
                    totals: t.number(b"totalsRowCount").unwrap_or(0).min(area.rows()) as u32,
                    columns: vec![],
                });
            }
        } else if t.name == b"tableColumn" && t.open {
            if let Some(x) = &mut self.table {
                x.columns.push(column_key(&t.text(b"name").unwrap_or_default()));
            }
        }
        Ok(Flow::Used(0))
    }
}
/// Headings with a line break are written as `_x000a_` in the table and as a real break in formulas.
pub fn column_key(d: &[u8]) -> String {
    lower(d).replace("_x000a_", "\n").replace("_x000d_", "\r").replace("\r\n", "\n")
}

/// Which numbers of the attribute `cm` mean "this formula spills".
#[derive(Default)]
struct MetaXml {
    types: Vec<bool>,
    inside: bool,
    first: Option<bool>,
    out: Vec<bool>,
}
impl Reader for MetaXml {
    fn tag(&mut self, t: Tag) -> Result<Flow, Problem> {
        match (t.name, t.open) {
            (b"metadataType", true) => self.types.push(t.get(b"name") == Some(b"XLDAPR")),
            (b"cellMetadata", o) => self.inside = o && !t.close,
            (b"bk", true) if self.inside => self.first = None,
            (b"rc", true) if self.inside => {
                let k = t.number(b"t").and_then(|k| usize::try_from(k).ok()).unwrap_or(0);
                let d = k >= 1 && self.types.get(k - 1).copied().unwrap_or(false);
                self.first = Some(self.first.unwrap_or(false) || d);
            }
            _ => {}
        }
        if t.name == b"bk" && t.close && self.inside {
            if self.out.is_empty() {
                self.out.push(false);
            }
            self.out.push(self.first.unwrap_or(false));
        }
        Ok(Flow::Used(0))
    }
}

/// Counts elements by name.
struct Count<'a> {
    names: &'a [&'a [u8]],
    n: Vec<u64>,
    inside: &'static [u8],
    section: bool,
}
impl Reader for Count<'_> {
    fn tag(&mut self, t: Tag) -> Result<Flow, Problem> {
        if !self.inside.is_empty() && t.name == self.inside {
            self.section = t.open && !t.close;
        }
        if t.open {
            for (k, n) in self.names.iter().zip(&mut self.n) {
                if t.name == *k && (*k != b"xf" || self.section) {
                    *n += 1;
                }
            }
        }
        Ok(Flow::Used(0))
    }
}
fn count(src: &mut dyn Source, zip: &Zip, part: usize, meter: &mut Meter, names: &[&[u8]], inside: &'static [u8]) -> Result<Vec<u64>, Problem> {
    let mut c = Count { names, n: vec![0; names.len()], inside, section: false };
    walk(src, zip, part, meter, &mut c)?;
    Ok(c.n)
}

/// Counts pictures, shapes and charts on a sheet, and those that nobody can see.
#[derive(Default)]
struct Drawings {
    all: u64,
    hidden: u64,
    new: bool,
}
impl Reader for Drawings {
    fn tag(&mut self, t: Tag) -> Result<Flow, Problem> {
        match t.name {
            b"twoCellAnchor" | b"oneCellAnchor" | b"absoluteAnchor" if t.open => {
                self.all += 1;
                self.new = true;
            }
            // The first one belongs to the whole drawing, the next ones to its members.
            b"cNvPr" if t.open && self.new => {
                self.hidden += (t.yes(b"hidden") == Some(true)) as u64;
                self.new = false;
            }
            _ => {}
        }
        Ok(Flow::Used(0))
    }
}

/// Fetches a few texts out of the shared list.
struct Texts<'a> {
    wanted: &'a [u32],
    out: BTreeMap<u32, String>,
    n: u32,
    raw: Vec<u8>,
    inside: bool,
    reading: bool,
}
impl Reader for Texts<'_> {
    fn tag(&mut self, t: Tag) -> Result<Flow, Problem> {
        match (t.name, t.open) {
            (b"si", true) => {
                self.raw.clear();
                self.reading = self.wanted.get(self.out.len()) == Some(&self.n);
            }
            (b"t", true) => self.inside = self.reading && !t.close,
            (b"t", false) => self.inside = false,
            // The reading aid for Japanese is not part of the text.
            (b"rPh", o) => self.reading = !o && self.wanted.get(self.out.len()) == Some(&self.n),
            _ => {}
        }
        if t.name == b"si" && t.close {
            if self.wanted.get(self.out.len()) == Some(&self.n) {
                self.out.insert(self.n, String::from_utf8_lossy(&self.raw).chars().take(120).collect());
                if self.out.len() == self.wanted.len() {
                    return Ok(Flow::Enough);
                }
            }
            self.n += 1;
        }
        Ok(Flow::Used(0))
    }
    fn text(&mut self, raw: &[u8], verbatim: bool) {
        if self.inside && self.raw.len() < 1000 {
            if verbatim {
                self.raw.extend_from_slice(raw)
            } else {
                plain(raw, &mut self.raw)
            }
        }
    }
}
/// The texts with these numbers. The numbers have to be in order, each only once.
pub fn texts(src: &mut dyn Source, zip: &Zip, part: usize, wanted: &[u32], meter: &mut Meter) -> Result<BTreeMap<u32, String>, Problem> {
    let mut t = Texts { wanted, out: BTreeMap::new(), n: 0, raw: Vec::new(), inside: false, reading: false };
    if !wanted.is_empty() {
        walk(src, zip, part, meter, &mut t)?;
    }
    Ok(t.out)
}

struct App {
    field: u8,
    program: Vec<u8>,
}
impl Reader for App {
    fn tag(&mut self, t: Tag) -> Result<Flow, Problem> {
        self.field = (t.name == b"Application" && t.open) as u8;
        Ok(Flow::Used(0))
    }
    fn text(&mut self, raw: &[u8], _v: bool) {
        if self.field == 1 {
            self.program.extend_from_slice(raw);
        }
    }
}

/// The time of the last saving. Everything else in this part is about people and is not kept.
#[derive(Default)]
struct Saved {
    inside: bool,
    text: Vec<u8>,
}
impl Reader for Saved {
    fn tag(&mut self, t: Tag) -> Result<Flow, Problem> {
        self.inside = t.name == b"modified" && t.open && !t.close;
        Ok(Flow::Used(0))
    }
    fn text(&mut self, raw: &[u8], _v: bool) {
        if self.inside && self.text.len() < 64 {
            self.text.extend_from_slice(raw);
        }
    }
}
/// `2026-12-27T10:00:00Z` and nothing else, so that no word of a person can come through here.
fn time(d: &[u8]) -> Option<String> {
    let form = d.len() == 20 && d.iter().zip(b"0000-00-00T00:00:00Z").all(|(c, f)| if *f == b'0' { c.is_ascii_digit() } else { c == f });
    if !form {
        return None;
    }
    let n = |i: usize| (d[i] - b'0') as u32 * 10 + (d[i + 1] - b'0') as u32;
    let (year, month, day) = (n(0) * 100 + n(2), n(5), n(8));
    let days = match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => 0,
    };
    ((1..=days).contains(&day) && n(11) < 24 && n(14) < 60 && n(17) < 60).then(|| String::from_utf8_lossy(d).into())
}

fn link_kind(target: &str) -> LinkKind {
    let t = target.to_lowercase();
    let t = t.strip_prefix("file:///").or_else(|| t.strip_prefix("file:")).unwrap_or(&t);
    if t.starts_with("http:") || t.starts_with("https:") {
        LinkKind::Web
    } else if t.starts_with("\\\\") || t.starts_with("//") {
        LinkKind::Network
    } else if t.as_bytes().get(1) == Some(&b':') || t.starts_with('/') || t.starts_with("users/") {
        LinkKind::Disk
    } else if t.is_empty() {
        LinkKind::Unknown
    } else {
        LinkKind::SameFolder
    }
}

/// Where the workbook part is. Also says what kind of document it is when it is not a workbook that can be read.
fn main_part(src: &mut dyn Source, zip: &Zip, meter: &mut Meter) -> Result<usize, Problem> {
    let mut r = Rels::default();
    if let Some(p) = zip.find("_rels/.rels") {
        walk(src, zip, p, meter, &mut r)?;
    }
    let named = r.0.iter().find(|r| r.kind == "officedocument" && !r.outside).map(|r| target_name("", &r.target));
    let part = named.and_then(|n| zip.find(&n)).or_else(|| zip.find("xl/workbook.xml")).or_else(|| zip.find("xl/workbook.bin"));
    match part {
        Some(p) if zip.parts[p].key.ends_with(".bin") => Err(Problem::BinaryWorkbook),
        Some(p) => Ok(p),
        None if zip.find("encryptedpackage").is_some() => Err(Problem::Password),
        None => Err(Problem::OtherDocument),
    }
}

/// Reads everything but the cells. Gives back the workbook and the parts that hold the cells.
pub fn read(src: &mut dyn Source, zip: &Zip, meter: &mut Meter) -> Result<Book, Problem> {
    let main = main_part(src, zip, meter)?;
    let main_name = zip.parts[main].name.clone();
    let mut x = BookXml::default();
    walk(src, zip, main, meter, &mut x)?;
    let (mut b, link_ids) = (x.book, x.links);
    if b.sheets.is_empty() {
        return Err(Problem::Damaged("no_sheets"));
    }
    let rels = rels_of(src, zip, &main_name, meter)?;
    let part_of = |r: &Rel| zip.find(&target_name(&main_name, &r.target));
    for s in &mut b.sheets {
        let Some(r) = rels.iter().find(|r| r.id == s.rel) else { return Err(Problem::Damaged("sheet_list")) };
        s.kind = if r.kind == "worksheet" { SheetKind::Cells } else { SheetKind::Other };
        s.part = part_of(r);
        if s.part.is_none() && s.kind == SheetKind::Cells {
            return Err(Problem::Damaged("sheet_missing"));
        }
    }
    for id in &link_ids {
        let mut kind = LinkKind::Unknown;
        if let Some(p) = rels.iter().find(|r| &r.id == id).and_then(part_of) {
            let r = rels_of(src, zip, &zip.parts[p].name, meter)?;
            kind = match r.first() {
                Some(r) => link_kind(&r.target),
                None => LinkKind::Program,
            };
        }
        b.links.push(kind);
    }
    if let Some(p) = rels.iter().find(|r| r.kind == "sheetmetadata").and_then(part_of) {
        let mut m = MetaXml::default();
        walk(src, zip, p, meter, &mut m)?;
        b.dynamic = m.out;
    }
    for i in 0..b.sheets.len() {
        let (Some(p), SheetKind::Cells) = (b.sheets[i].part, b.sheets[i].kind) else { continue };
        let name = zip.parts[p].name.clone();
        for r in rels_of(src, zip, &name, meter)? {
            let Some(q) = zip.find(&target_name(&name, &r.target)).filter(|_| !r.outside) else { continue };
            match r.kind.as_str() {
                "table" => {
                    let mut t = TableXml::default();
                    walk(src, zip, q, meter, &mut t)?;
                    if let Some(mut x) = t.table {
                        x.sheet = i as u16;
                        b.tables.insert(t.name, x);
                    }
                }
                "drawing" => {
                    let mut d = Drawings::default();
                    walk(src, zip, q, meter, &mut d)?;
                    b.drawings += d.all;
                    b.drawings_hidden += d.hidden;
                }
                "comments" => b.comments += count(src, zip, q, meter, &[b"comment"], b"")?[0],
                _ => {}
            }
        }
    }
    // Some programs forget the entry in the list; the usual name helps then.
    if let Some(p) = rels.iter().find(|r| r.kind == "styles").and_then(part_of).or_else(|| zip.find("xl/styles.xml")) {
        let n = count(src, zip, p, meter, &[b"xf", b"cellStyle", b"dxf", b"numFmt"], b"cellXfs")?;
        b.styles = Styles { cell_formats: n[0], named: n[1], conditional: n[2], number_formats: n[3] };
    }
    b.texts = rels.iter().find(|r| r.kind == "sharedstrings").and_then(part_of).or_else(|| zip.find("xl/sharedStrings.xml"));
    if let Some(p) = b.texts {
        let h = head(src, zip, p, 2048, meter);
        let number = |k: &[u8]| {
            h.windows(k.len()).position(|w| w == k).map_or(0, |i| h[i + k.len()..].iter().take_while(|c| c.is_ascii_digit()).fold(0u64, |n, c| n.saturating_mul(10).saturating_add((c - b'0') as u64)))
        };
        b.strings = (number(b" count=\""), number(b" uniqueCount=\""));
    }
    if let Some(p) = zip.find("docProps/app.xml") {
        let mut a = App { field: 0, program: vec![] };
        if walk(src, zip, p, meter, &mut a).is_ok() {
            let a = lower(&a.program);
            if a.starts_with("libreoffice") || a.starts_with("openoffice") {
                b.writer = Writer::LibreOffice;
            } else if a.contains("excel") {
                // Some libraries claim to be Excel. They give themselves away by the version of the calculation that they copy.
                b.writer = match () {
                    _ if a.contains("macintosh") => Writer::ExcelMac,
                    _ if a.contains("online") => Writer::ExcelWeb,
                    _ if matches!(b.calc.engine, 0 | 124519) => Writer::Library,
                    _ if a == "microsoft excel" => Writer::ExcelWindows,
                    _ => Writer::Excel,
                };
            } else if !a.is_empty() {
                b.writer = Writer::Other;
            }
        }
    }
    let core = rels_of(src, zip, "", meter)?.iter().find(|r| r.kind == "core-properties" && !r.outside).and_then(|r| zip.find(&target_name("", &r.target)));
    if let Some(p) = core.or_else(|| zip.find("docProps/core.xml")) {
        let mut s = Saved::default();
        if walk(src, zip, p, meter, &mut s).is_ok() {
            b.saved = time(&s.text).unwrap_or_default();
        }
    }
    for i in 0..zip.parts.len() {
        let k = zip.parts[i].key.as_str();
        b.macros |= k.ends_with("vbaproject.bin");
        b.shared_editing |= k.starts_with("xl/revisions/");
        if k == "xl/connections.xml" {
            let h = head(src, zip, i, 1 << 20, meter);
            b.connections = h.windows(12).filter(|w| w == b"<connection ").count() as u64;
            b.refresh_on_open += h.windows(17).filter(|w| w == b"refreshOnLoad=\"1\"").count() as u64;
        } else if k.starts_with("xl/pivotcache/pivotcachedefinition") || k.starts_with("xl/querytables/") {
            b.refresh_on_open += head(src, zip, i, 2048, meter).windows(17).any(|w| w == b"refreshOnLoad=\"1\"") as u64;
        } else if k.starts_with("customxml/item") && !k.contains("props") {
            // This part is written with two bytes for each letter.
            let h: Vec<u8> = head(src, zip, i, 1024, meter).into_iter().filter(|&c| c != 0).collect();
            b.power_query |= h.windows(10).any(|w| w == b"DataMashup");
        }
    }
    Ok(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions() {
        let v = |writer, edited, build| Book { writer, edited, build, ..Book::default() }.version();
        // Windows: the number in the file is the build and 10,000
        assert_eq!(v(Writer::ExcelWindows, 7, 30729), Version::Build(20729));
        assert_eq!(v(Writer::ExcelWindows, 7, 20827), Version::Build(10827));
        assert_eq!(v(Writer::ExcelWindows, 6, 14420), Version::Old);
        assert_eq!(v(Writer::ExcelWindows, 4, 9302), Version::Old);
        assert_eq!(v(Writer::ExcelWindows, 7, 9999), Version::NotKnown);
        // Mac: 10,000, the month and the day. The year is missing, so nothing is known.
        assert_eq!(v(Writer::ExcelMac, 7, 11219), Version::NotKnown);
        assert_eq!(v(Writer::ExcelMac, 5, 28809), Version::Old);
        for w in [Writer::GoogleSheets, Writer::LibreOffice, Writer::Library, Writer::Excel, Writer::Unknown] {
            assert_eq!(v(w, 7, 30729), Version::NotKnown);
        }
    }
}
