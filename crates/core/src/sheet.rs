//! Reads one sheet from beginning to end and keeps only what the counting needs: which rows are filled, where which formula stands,
//! and how much text is there for cells that hold nothing.

use crate::formula::moves;
use crate::groups::{Groups, How};
use crate::inflate::{unpack, Flow, Meter, Place, Sink};
use crate::rows::Rows;
use crate::source::{Problem, Source};
use crate::xml::{find, plain, start, step, whole, Step, Tag};
use alloc::{string::String, vec, vec::Vec};

const LAST_ROW: u32 = 1_048_576;
const LAST_COL: u32 = 16_384;

/// The same formula in rows under each other.
#[derive(Clone, Copy, Debug)]
pub struct Run {
    pub a: u32,
    pub b: u32,
    pub group: u32,
    /// How many of them showed an empty text when the file was saved.
    pub blank: u32,
}

/// A text that could be the heading of a column.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum Head {
    #[default]
    None,
    /// Its number in the list of shared texts.
    Shared(u32),
    Own(String),
}

#[derive(Default)]
pub struct Column {
    /// The first text of the column and its row; and the last text before the first formula.
    pub first_text: (u32, Head),
    pub above: (u32, Head),
    pub filled: Rows,
    /// Cells that carry a format and nothing else.
    pub ghost: Rows,
    pub runs: Vec<Run>,
    pub numbers: u32,
    pub texts: u32,
    pub errors: u32,
    pub formulas: u32,
    /// Cells whose text holds `*`, `?` or `~`, and formulas without a stored result: used as a search word they could be a pattern.
    pub wild: u32,
    /// Formulas whose result is a text, or that carry no result: to compare such texts can need far longer than typed ones.
    pub made: u32,
    /// Formulas whose text is missing in the file.
    pub lost: u32,
    messy: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub c0: u32,
    pub r0: u32,
    pub c1: u32,
    pub r1: u32,
}
impl Rect {
    pub fn rows(&self) -> u64 {
        (self.r1 - self.r0 + 1) as u64
    }
    pub fn cells(&self) -> u64 {
        (self.c1 - self.c0 + 1) as u64 * (self.r1 - self.r0 + 1) as u64
    }
}

/// An array formula fills these cells. Only the first one holds the formula.
#[derive(Clone, Copy, Debug)]
pub struct Fill {
    pub area: Rect,
    pub group: u32,
}

/// A what-if table: the program calculates the workbook once for each of its cells.
#[derive(Clone, Copy, Debug)]
pub struct WhatIf {
    pub area: Rect,
    pub inputs: [Option<(u32, u32)>; 2],
}

#[derive(Clone, Debug)]
pub struct Rule {
    pub areas: Vec<Rect>,
    /// `expression`, `cellIs`, `duplicateValues` ...: one of the words that the format knows, or "other".
    pub kind: &'static str,
    pub formulas: Vec<u32>,
    /// Everything else that makes it another rule: the colour, the operator, the text, "stop here". Rules without a formula (bars, scales, signs) have
    /// their content somewhere else, so none of them is ever called a copy.
    pub look: u64,
    /// `lessThan` and so on: one of the words that the format knows, or nothing.
    pub operator: &'static str,
    /// Rules with a smaller number work first.
    pub priority: u64,
    /// Several areas, and the first one is not in the corner of all: from which cell the formula counts is then not known.
    pub adrift: bool,
}

#[derive(Default)]
pub struct Cells {
    /// Index 0 is column A.
    pub columns: Vec<Column>,
    pub cells: u64,
    pub formulas: u64,
    /// Formulas without a stored result: they were never calculated.
    pub no_result: u64,
    /// Formulas that could not be connected with their text.
    pub lost: u64,
    pub fills: Vec<Fill>,
    pub what_ifs: Vec<WhatIf>,
    pub rules: Vec<Rule>,
    pub ghosts: u64,
    pub ghost_bytes: u64,
    /// Rows that hold no cell at all, only a height or a format.
    pub bare_rows: u64,
    /// Text in the file after the last row with content, and what it takes in the packed file.
    pub tail_bytes: u64,
    pub tail_packed: u64,
    /// Written from right to left.
    pub rtl: bool,
    /// Saved in the view with pages, which asks the printer.
    pub page_view: bool,
    pub text_bytes: u64,
    pub validations: u64,
    pub links: u64,
    pub merged: u64,
    pub controls: u64,
    pub always_full: bool,
    pub calc_off: bool,
    /// Cells or rows that were not in order.
    pub disorder: u64,
}

impl Cells {
    /// The last row and column that hold something.
    pub fn last(&self) -> (u32, u32) {
        let c = self.columns.iter().rposition(|c| !c.filled.spans.is_empty()).map_or(0, |c| c as u32 + 1);
        (c, self.columns.iter().map(|c| c.filled.last()).max().unwrap_or(0))
    }
    /// The same with cells that only carry a format: this is what the program calls the used range.
    pub fn used(&self) -> (u32, u32) {
        let c = self.columns.iter().rposition(|c| !c.filled.spans.is_empty() || !c.ghost.spans.is_empty()).map_or(0, |c| c as u32 + 1);
        (c, self.columns.iter().map(|c| c.filled.last().max(c.ghost.last())).max().unwrap_or(0))
    }
}

/// `dynamic` says for each number of the attribute `cm` whether it marks a formula that spills.
pub fn read(src: &mut dyn Source, place: Place, meter: &mut Meter, sheet: u16, dynamic: &[bool], patterns: &[u64], groups: &mut Groups) -> Result<Cells, Problem> {
    let mut s = Scan::new(sheet, dynamic, groups);
    s.patterns = patterns;
    unpack(src, place, &mut s, meter)?;
    s.finish()
}

/// Goes through the sheet once more, only for the values of a few columns.
pub fn look(src: &mut dyn Source, place: Place, meter: &mut Meter, to: &mut crate::look::Taker) -> Result<(), Problem> {
    let mut groups = Groups::default();
    let mut s = Scan::new(0, &[], &mut groups);
    s.taker = Some(to);
    unpack(src, place, &mut s, meter)
}

#[derive(PartialEq, Clone, Copy)]
enum Within {
    Start,
    Around,
    Data,
}

struct Scan<'a, 'b> {
    /// Only for the second look: then nothing but values is taken.
    taker: Option<&'a mut crate::look::Taker<'b>>,
    out: Cells,
    groups: &'a mut Groups,
    dynamic: &'a [bool],
    /// One bit for each shared text: does it hold `*`, `?` or `~`?
    patterns: &'a [u64],
    sheet: u16,
    /// Some programs write `<x:c>` instead of `<c>`.
    prefix: Vec<u8>,
    place: Within,
    row: u32,
    col: u32,
    row_cells: u32,
    row_filled: bool,
    row_from: u64,
    shared: Vec<u32>,
    late: Vec<(u32, u32, u32)>,
    text: Vec<u8>,
    inline: String,
    /// Bytes before the current piece.
    base: u64,
    filled_to: u64,
    data_end: u64,
    /// How many packed bytes stand behind how much text.
    marks: Vec<(u64, u64)>,
    rule: Option<Rule>,
    rule_text: Option<Vec<u8>>,
    areas: Vec<Rect>,
    depth: i32,
    /// Rules in the newer part of the file, whose area comes after the rule.
    new_rules: Vec<(Rule, Vec<Vec<u8>>)>,
    /// The formulas of the rule that is being read.
    rule_texts: Vec<Vec<u8>>,
}

impl<'a, 'b> Scan<'a, 'b> {
    fn new(sheet: u16, dynamic: &'a [bool], groups: &'a mut Groups) -> Self {
        Scan {
            taker: None,
            out: Cells::default(),
            groups,
            dynamic,
            patterns: &[],
            sheet,
            prefix: Vec::new(),
            place: Within::Start,
            row: 0,
            col: 0,
            row_cells: 0,
            row_filled: false,
            row_from: 0,
            shared: Vec::new(),
            late: Vec::new(),
            text: Vec::new(),
            inline: String::new(),
            base: 0,
            filled_to: 0,
            data_end: 0,
            marks: Vec::new(),
            rule: None,
            rule_text: None,
            areas: Vec::new(),
            depth: 0,
            new_rules: Vec::new(),
            rule_texts: Vec::new(),
        }
    }
}

const MARKUP: Problem = Problem::Damaged("markup");
const ADDRESS: Problem = Problem::Damaged("cell_address");
const NONE: u32 = u32::MAX;

/// `B12` as (2, 12)
#[inline(always)]
fn cell_name(s: &[u8]) -> Option<(u32, u32)> {
    let (mut c, mut r, mut i) = (0u32, 0u32, 0);
    while i < s.len() && s[i].is_ascii_alphabetic() && i < 4 {
        c = c * 26 + (s[i] & 31) as u32;
        i += 1;
    }
    let from = i;
    while i < s.len() && s[i].is_ascii_digit() && i < from + 8 {
        r = r * 10 + (s[i] - b'0') as u32;
        i += 1;
    }
    (i == s.len() && from > 0 && c <= LAST_COL && (1..=LAST_ROW).contains(&r)).then_some((c, r))
}
pub fn rect(s: &[u8]) -> Option<Rect> {
    let mut e = s.split(|&c| c == b':');
    let clean = |x: &[u8]| -> Vec<u8> { x.iter().copied().filter(|&c| c != b'$').collect() };
    let one = |x: &[u8], last: bool| -> Option<(u32, u32)> {
        let x = clean(x);
        if let Some(p) = cell_name(&x) {
            return Some(p);
        }
        // whole columns or rows
        if !x.is_empty() && x.iter().all(|c| c.is_ascii_alphabetic()) && x.len() <= 3 {
            let c = x.iter().fold(0, |c, &l| c * 26 + (l & 31) as u32);
            return (c <= LAST_COL).then_some((c, if last { LAST_ROW } else { 1 }));
        }
        let r = whole(&x)?;
        (r >= 1 && r <= LAST_ROW as u64).then_some((if last { LAST_COL } else { 1 }, r as u32))
    };
    let a = one(e.next()?, false)?;
    let b = match e.next() {
        Some(b) => one(b, true)?,
        None => a,
    };
    Some(Rect { c0: a.0.min(b.0), r0: a.1.min(b.1), c1: a.0.max(b.0), r1: a.1.max(b.1) })
}

/// Goes through the attributes behind a tag name. Gives back where the tag ends and whether it is empty. `None`: the piece ends too early.
#[inline(always)]
fn attributes<'d>(d: &'d [u8], mut i: usize, mut each: impl FnMut(&'d [u8], &'d [u8])) -> Option<Result<(usize, bool), Problem>> {
    loop {
        match *d.get(i)? {
            b' ' | b'\n' | b'\r' | b'\t' => i += 1,
            b'>' => return Some(Ok((i + 1, false))),
            b'/' => return Some(if *d.get(i + 1)? == b'>' { Ok((i + 2, true)) } else { Err(MARKUP) }),
            _ => {
                let s = i;
                while !matches!(*d.get(i)?, b'=' | b' ' | b'>' | b'/' | b'<') {
                    i += 1;
                }
                let name = &d[s..i];
                while matches!(*d.get(i)?, b'=' | b' ') {
                    i += 1;
                }
                let q = d[i];
                if q != b'"' && q != b'\'' {
                    return Some(Err(MARKUP));
                }
                let v = i + 1;
                i = v;
                while *d.get(i)? != q {
                    i += 1;
                }
                each(name, &d[v..i]);
                i += 1;
            }
        }
    }
}

impl Sink for Scan<'_, '_> {
    fn packed(&mut self, bytes: u64) {
        self.marks.push((self.base, bytes));
    }
    fn take(&mut self, d: &[u8], last: bool) -> Result<Flow, Problem> {
        let mut i = 0;
        if self.place == Within::Start {
            i = start(d)?;
            self.place = Within::Around;
        }
        loop {
            let before = i;
            if self.place == Within::Data {
                i = self.data(d, i)?;
            }
            if self.place == Within::Around {
                i = self.around(d, i)?;
                if self.place == Within::Data {
                    continue;
                }
            }
            if i == before || self.place == Within::Around {
                break;
            }
        }
        if last && (self.place != Within::Around || self.depth != 0) {
            return Err(MARKUP);
        }
        self.base += i as u64;
        Ok(Flow::Used(i))
    }
}

impl Scan<'_, '_> {
    /// Everything inside `<sheetData>`. Gives back how far it came; an element that is not complete is read again later.
    fn data(&mut self, d: &[u8], mut i: usize) -> Result<usize, Problem> {
        let p = self.prefix.len();
        loop {
            let lt = find(d, i, b'<');
            let n = lt + 1 + p;
            let (Some(&c), Some(&e)) = (d.get(n), d.get(n + 1)) else { return Ok(lt.min(d.len())) };
            let ends = |e: u8| matches!(e, b' ' | b'>' | b'/' | b'\n' | b'\r' | b'\t');
            if p > 0 && d[lt + 1..n] != self.prefix[..] {
                // a closing tag or something foreign
                match self.other(d, lt)? {
                    Some(x) => i = x,
                    None => return Ok(lt),
                }
                if self.place != Within::Data {
                    return Ok(i);
                }
                continue;
            }
            if c == b'c' && ends(e) {
                match self.cell(d, n + 1, lt) {
                    None => return Ok(lt),
                    Some(r) => i = r?,
                }
            } else if c == b'r' && d.get(n..n + 3) == Some(b"row") && d.get(n + 3).is_some_and(|&e| ends(e)) {
                let mut r = None;
                let Some(end) = attributes(d, n + 3, |k, v| {
                    if k == b"r" {
                        r = Some(whole(v));
                    }
                }) else {
                    return Ok(lt);
                };
                let (next, empty) = end?;
                self.close_row(lt);
                let row = match r {
                    None => self.row + 1,
                    Some(Some(r)) if r >= 1 && r <= LAST_ROW as u64 => r as u32,
                    _ => return Err(ADDRESS),
                };
                if row > LAST_ROW {
                    return Err(ADDRESS);
                }
                self.out.disorder += (row <= self.row) as u64;
                (self.row, self.col, self.row_cells, self.row_filled) = (row, 0, 0, false);
                self.row_from = self.base + lt as u64;
                i = next;
                if empty {
                    self.out.bare_rows += 1;
                }
            } else {
                match self.other(d, lt)? {
                    Some(x) => i = x,
                    None => return Ok(lt),
                }
                if self.place != Within::Data {
                    return Ok(i);
                }
            }
        }
    }
    fn close_row(&mut self, at: usize) {
        if self.row_filled {
            self.filled_to = self.base + at as u64;
            self.row_filled = false;
        }
    }
    /// Closing tags, comments and elements that nobody expects between the cells.
    fn other(&mut self, d: &[u8], lt: usize) -> Result<Option<usize>, Problem> {
        Ok(match step(d, lt)? {
            Step::More => None,
            Step::Skip(_, n) | Step::Verbatim(_, _, n) => Some(n),
            Step::Tag(_, t, n) => {
                if t.close && !t.open {
                    if t.name == b"sheetData" {
                        self.close_row(lt);
                        self.data_end = self.base + lt as u64;
                        self.place = Within::Around;
                        self.depth -= 1;
                    } else if t.name == b"row" {
                        if self.row_cells == 0 {
                            self.out.bare_rows += 1;
                        }
                        self.close_row(n);
                    }
                    Some(n)
                } else {
                    self.skip(d, lt)?
                }
            }
        })
    }
    /// Jumps over an element with everything in it.
    fn skip(&self, d: &[u8], mut i: usize) -> Result<Option<usize>, Problem> {
        let mut depth = 0;
        loop {
            i = match step(d, i)? {
                Step::More => return Ok(None),
                Step::Skip(_, n) | Step::Verbatim(_, _, n) => n,
                Step::Tag(_, t, n) => {
                    depth += t.open as i32 - t.close as i32;
                    n
                }
            };
            if depth <= 0 {
                return Ok(Some(i));
            }
        }
    }

    /// One cell. `i` stands behind `<c`, `from` on the `<`. `None`: the piece ends before the cell does.
    #[inline(always)]
    fn cell(&mut self, d: &[u8], i: usize, from: usize) -> Option<Result<usize, Problem>> {
        let (mut name, mut kind, mut mark): (&[u8], &[u8], &[u8]) = (&[], &[], &[]);
        let (mut i, empty) = match attributes(d, i, |k, v| match k {
            b"r" => name = v,
            b"t" => kind = v,
            b"cm" => mark = v,
            _ => {}
        })? {
            Ok(x) => x,
            Err(e) => return Some(Err(e)),
        };
        let (col, row) = if name.is_empty() {
            (self.col + 1, self.row.max(1))
        } else {
            match cell_name(name) {
                Some(p) => p,
                None => return Some(Err(ADDRESS)),
            }
        };
        if col > LAST_COL {
            return Some(Err(ADDRESS));
        }
        let mut filled = false;
        let mut value: Option<&[u8]> = None;
        let mut formula = false;
        let mut f = Form::default();
        if !empty {
            loop {
                i = find(d, i, b'<');
                let tag_at = i;
                if d.get(i..i + 3)? == b"<v>" {
                    let e = find(d, i + 3, b'<');
                    value = Some(&d[i + 3..e]);
                    if d.get(e..e + 4)? != b"</v>" {
                        return Some(Err(MARKUP));
                    }
                    i = e + 4;
                    continue;
                }
                let (tag, next) = match step(d, i) {
                    Ok(Step::Tag(_, t, n)) => (t, n),
                    Ok(Step::Skip(_, n) | Step::Verbatim(_, _, n)) => {
                        i = n;
                        continue;
                    }
                    Ok(Step::More) => return None,
                    Err(e) => return Some(Err(e)),
                };
                i = next;
                if !tag.open {
                    if tag.name == b"c" {
                        break;
                    }
                    return Some(Err(MARKUP));
                }
                match tag.name {
                    b"f" => {
                        formula = true;
                        f = Form::of(&tag);
                        if !tag.close {
                            i = match self.gather(d, i, b"f")? {
                                Ok(x) => x,
                                Err(e) => return Some(Err(e)),
                            };
                        } else {
                            self.text.clear();
                        }
                    }
                    b"v" => {
                        value = Some(&[]);
                        if !tag.close {
                            let e = find(d, i, b'<');
                            value = Some(d.get(i..e)?);
                            let n = match step(d, e) {
                                Ok(Step::Tag(_, t, n)) if t.name == b"v" && !t.open => n,
                                Ok(Step::More) => return None,
                                _ => return Some(Err(MARKUP)),
                            };
                            i = n;
                        }
                    }
                    name => {
                        let own = name == b"is" && !tag.close;
                        filled |= own;
                        if own {
                            self.inline.clear();
                            if self.taker.is_some() {
                                self.inline = all_words(d, next);
                            } else if row < 100 {
                                self.inline = first_words(d, next);
                            }
                        }
                        if !tag.close {
                            i = match self.skip(d, tag_at) {
                                Ok(Some(n)) => n,
                                Ok(None) => return None,
                                Err(e) => return Some(Err(e)),
                            };
                        }
                    }
                }
            }
        }
        // Here the cell is complete. Only now something is stored, because an incomplete cell is read twice.
        let r = self.store(col, row, kind, mark, filled, value, formula.then_some(f), (i - from) as u64);
        Some(r.map(|_| i))
    }

    /// The text of an element up to its closing tag, without entities, into `self.text`.
    fn gather(&mut self, d: &[u8], mut i: usize, name: &[u8]) -> Option<Result<usize, Problem>> {
        self.text.clear();
        loop {
            match step(d, i) {
                Ok(Step::More) => return None,
                Ok(Step::Skip(t, n)) => {
                    plain(t, &mut self.text);
                    i = n;
                }
                Ok(Step::Verbatim(t, v, n)) => {
                    plain(t, &mut self.text);
                    self.text.extend_from_slice(v);
                    i = n;
                }
                Ok(Step::Tag(t, tag, n)) => {
                    plain(t, &mut self.text);
                    return Some(if tag.name == name && !tag.open { Ok(n) } else { Err(MARKUP) });
                }
                Err(e) => return Some(Err(e)),
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    #[inline(always)]
    fn store(&mut self, col: u32, row: u32, kind: &[u8], mark: &[u8], inline: bool, value: Option<&[u8]>, f: Option<Form>, bytes: u64) -> Result<(), Problem> {
        if let Some(t) = &mut self.taker {
            self.col = col;
            t.take(col, row, kind, value, inline.then_some(&self.inline), f.is_some());
            return Ok(());
        }
        self.out.disorder += (row != self.row || col <= self.col) as u64;
        self.col = col;
        self.row_cells += 1;
        let c = col as usize - 1;
        if self.out.columns.len() <= c {
            self.out.columns.resize_with(c + 1, Column::default);
        }
        let text = matches!(kind, b"s" | b"str" | b"inlineStr");
        let filled = f.is_some() || inline || value.is_some_and(|v| !v.is_empty() || kind == b"str");
        if !filled {
            self.out.ghosts += 1;
            self.out.ghost_bytes += bytes;
            self.out.columns[c].ghost.push(row);
            return Ok(());
        }
        self.row_filled = true;
        self.out.cells += 1;
        let column = &mut self.out.columns[c];
        column.filled.push(row);
        if text {
            column.texts += 1;
            let sign = |t: &[u8]| t.iter().any(|c| matches!(c, b'*' | b'?' | b'~')) || t.windows(2).any(|w| w == b"&#");
            column.wild += match kind {
                b"s" => value.and_then(whole).is_some_and(|n| self.patterns.get((n / 64) as usize).is_some_and(|w| w >> (n % 64) & 1 == 1)),
                b"str" => value.is_some_and(sign),
                _ => sign(self.inline.as_bytes()),
            } as u32;
            if column.formulas == 0 && f.is_none() && (column.texts == 1 || column.texts < 64 || column.above.0 + 1 == row) {
                let head = match kind {
                    b"s" => value.and_then(whole).map_or(Head::None, |n| Head::Shared(n as u32)),
                    b"str" => Head::Own(short(value.unwrap_or(b""))),
                    _ => Head::Own(core::mem::take(&mut self.inline)),
                };
                if column.texts == 1 {
                    column.first_text = (row, head.clone());
                }
                column.above = (row, head);
            }
        } else if kind == b"e" {
            column.errors += 1;
        } else {
            column.numbers += 1;
        }
        let Some(f) = f else { return Ok(()) };
        if f.kind == Kind::WhatIf {
            // Its "formula" has no text. Its cells are results of the whole model.
            let area = f.area.unwrap_or(Rect { c0: col, r0: row, c1: col, r1: row });
            self.out.what_ifs.push(WhatIf { area, inputs: f.inputs });
            return Ok(());
        }
        self.out.formulas += 1;
        self.out.no_result += value.is_none() as u64;
        column.wild += value.is_none() as u32;
        column.made += (text || value.is_none()) as u32;
        column.formulas += 1;
        let blank = (kind == b"str" && value.is_none_or(|v| v.is_empty())) as u32;
        let near = column.runs.last().map(|r| r.group).filter(|&g| g != NONE);
        let group = match f.kind {
            Kind::Shared if self.text.is_empty() => {
                let g = f.shared.and_then(|si| self.shared.get(si as usize)).copied().unwrap_or(NONE);
                if g == NONE {
                    self.late.push((f.shared.unwrap_or(NONE), col, row));
                }
                g
            }
            Kind::WhatIf => return Ok(()),
            _ => {
                let spills = whole(mark).and_then(|m| self.dynamic.get(usize::try_from(m).ok()?)).copied().unwrap_or(false);
                let how = match f.kind {
                    Kind::Array if spills => How::Dynamic,
                    Kind::Array => How::Array,
                    _ => How::Plain,
                };
                let g = self.groups.number(&self.text, self.sheet, col, row, how, near)?;
                if let (Kind::Shared, Some(si)) = (f.kind, f.shared) {
                    let si = si as usize;
                    if si < 4_000_000 {
                        if self.shared.len() <= si {
                            self.shared.resize(si + 1, NONE);
                        }
                        self.shared[si] = g;
                    }
                }
                if let (Kind::Array, Some(area)) = (f.kind, f.area) {
                    if area.cells() > 1 || spills {
                        self.out.fills.push(Fill { area, group: g });
                    }
                }
                g
            }
        };
        if f.marked && group != NONE {
            self.groups.all[group as usize].marked = true;
        }
        match column.runs.last_mut() {
            Some(r) if r.group == group && r.b + 1 == row && group != NONE => {
                r.b = row;
                r.blank += blank;
            }
            l => {
                column.messy |= l.is_some_and(|l| l.b >= row);
                column.runs.push(Run { a: row, b: row, group, blank });
            }
        }
        Ok(())
    }

    /// Everything outside the cells: rules, links, checks, controls.
    fn around(&mut self, d: &[u8], mut i: usize) -> Result<usize, Problem> {
        loop {
            match step(d, i)? {
                Step::More => return Ok(i),
                Step::Skip(t, n) => {
                    self.words(t, false);
                    i = n;
                }
                Step::Verbatim(t, v, n) => {
                    self.words(t, false);
                    self.words(v, true);
                    i = n;
                }
                Step::Tag(t, tag, n) => {
                    self.words(t, false);
                    self.depth += tag.open as i32 - tag.close as i32;
                    if self.depth < 0 {
                        return Err(MARKUP);
                    }
                    i = n;
                    self.outside_tag(&tag)?;
                    if tag.name == b"sheetData" && tag.open && !tag.close {
                        self.prefix = if tag.prefix.is_empty() { Vec::new() } else { [tag.prefix, b":"].concat() };
                        self.place = Within::Data;
                        self.filled_to = self.base + n as u64;
                        return Ok(i);
                    }
                }
            }
        }
    }
    fn words(&mut self, t: &[u8], verbatim: bool) {
        if let Some(o) = &mut self.rule_text {
            if verbatim {
                o.extend_from_slice(t);
            } else {
                plain(t, o);
            }
        }
    }
    fn areas_of(v: &[u8]) -> Vec<Rect> {
        v.split(|c| c.is_ascii_whitespace()).filter_map(rect).collect()
    }
    fn outside_tag(&mut self, t: &Tag) -> Result<(), Problem> {
        // The newer kind of rule holds its colours inside itself.
        if let (Some(r), true, false) = (&mut self.rule, t.open, matches!(t.name, b"formula" | b"f" | b"cfRule" | b"sqref")) {
            r.look = mix(mix(r.look, t.name), t.rest);
        }
        match (t.name, t.open) {
            (b"conditionalFormatting", true) => self.areas = t.get(b"sqref").map(Self::areas_of).unwrap_or_default(),
            (b"conditionalFormatting", false) => {
                for (mut r, texts) in core::mem::take(&mut self.new_rules) {
                    r.areas = self.areas.clone();
                    self.add_rule(r, &texts)?;
                }
            }
            (b"cfRule", true) => {
                let kind = KINDS.iter().find(|k| Some(k.as_bytes()) == t.get(b"type")).copied().unwrap_or("other");
                let mut look = 0xcbf2_9ce4_8422_2325u64;
                for key in [&b"dxfId"[..], b"operator", b"text", b"timePeriod", b"rank", b"percent", b"bottom", b"aboveAverage", b"equalAverage", b"stdDev", b"stopIfTrue"] {
                    look = mix(look, t.get(key).unwrap_or(b"-"));
                }
                let operator = OPERATORS.iter().find(|k| Some(k.as_bytes()) == t.get(b"operator")).copied().unwrap_or("");
                self.rule = Some(Rule { areas: self.areas.clone(), kind, formulas: vec![], look, operator, priority: t.number(b"priority").unwrap_or(u64::MAX), adrift: false });
                self.rule_texts.clear();
                if t.close {
                    self.end_rule(t)?;
                }
            }
            (b"cfRule", false) => self.end_rule(t)?,
            (b"formula", true) | (b"f", true) if self.rule.is_some() && !t.close => self.rule_text = Some(Vec::new()),
            (b"formula", false) | (b"f", false) if self.rule.is_some() => {
                self.rule_texts.extend(self.rule_text.take());
            }
            (b"sqref", true) if !t.close => self.rule_text = Some(Vec::new()),
            (b"sqref", false) => {
                if let Some(v) = self.rule_text.take() {
                    self.areas = Self::areas_of(&v);
                }
            }
            (b"sheetView", true) => {
                self.out.rtl |= t.yes(b"rightToLeft") == Some(true);
                self.out.page_view |= t.get(b"view").is_some_and(|v| v != b"normal");
            }
            (b"dataValidation", true) => self.out.validations += 1,
            (b"hyperlink", true) => self.out.links += 1,
            (b"mergeCell", true) => self.out.merged += 1,
            (b"control" | b"oleObject", true) => self.out.controls += 1,
            (b"sheetCalcPr", true) => self.out.always_full |= t.yes(b"fullCalcOnLoad") == Some(true),
            (b"sheetPr", true) => self.out.calc_off |= t.yes(b"enableFormatConditionsCalculation") == Some(false),
            _ => {}
        }
        Ok(())
    }
    fn end_rule(&mut self, t: &Tag) -> Result<(), Problem> {
        let texts = core::mem::take(&mut self.rule_texts);
        match self.rule.take() {
            Some(r) if t.prefix.is_empty() || !r.areas.is_empty() => self.add_rule(r, &texts),
            Some(r) => {
                self.new_rules.push((r, texts));
                Ok(())
            }
            None => Ok(()),
        }
    }
    /// Its area has to be known first: the formula counts from there.
    fn add_rule(&mut self, mut r: Rule, texts: &[Vec<u8>]) -> Result<(), Problem> {
        let (col, row) = r.areas.first().map_or((1, 1), |a| (a.c0, a.r0));
        r.adrift = r.areas.iter().any(|a| a.c0 < col || a.r0 < row) && texts.iter().any(|t| moves(t));
        for t in texts {
            r.formulas.push(self.groups.number(t, self.sheet, col, row, How::Rule, None)?);
        }
        self.out.rules.push(r);
        Ok(())
    }

    fn finish(mut self) -> Result<Cells, Problem> {
        let mut o = self.out;
        o.text_bytes = self.base;
        o.tail_bytes = self.data_end.saturating_sub(self.filled_to);
        // Between two marks the packing is taken as even.
        let at = |text: u64| -> f64 {
            let i = self.marks.partition_point(|m| m.0 <= text).clamp(1, self.marks.len().max(2) - 1);
            match (self.marks.get(i - 1), self.marks.get(i)) {
                (Some(a), Some(b)) if b.0 > a.0 => a.1 as f64 + (b.1 - a.1) as f64 * (text.clamp(a.0, b.0) - a.0) as f64 / (b.0 - a.0) as f64,
                (Some(a), _) => a.1 as f64 * text as f64 / a.0.max(1) as f64,
                _ => 0.0,
            }
        };
        o.tail_packed = if o.tail_bytes > 0 { (at(self.data_end) - at(self.filled_to)).max(0.0) as u64 } else { 0 };
        // The text of a shared formula can stand after its copies. When it is missing completely, the formula is not known.
        self.late.sort_unstable();
        let mut unknown = self.late.iter().map(|&(si, col, row)| (col, row, self.shared.get(si as usize).copied().unwrap_or(NONE))).collect::<Vec<_>>();
        unknown.sort_unstable();
        for (c, column) in o.columns.iter_mut().enumerate() {
            let from = unknown.partition_point(|u| u.0 < c as u32 + 1);
            let mine = &unknown[from..from + unknown[from..].partition_point(|u| u.0 == c as u32 + 1)];
            if mine.is_empty() {
                continue;
            }
            for r in column.runs.iter_mut().filter(|r| r.group == NONE) {
                if let Ok(k) = mine.binary_search_by_key(&r.a, |u| u.1) {
                    r.group = mine[k].2;
                }
                column.lost += (r.group == NONE) as u32;
            }
            o.lost += column.lost as u64;
        }
        for c in &mut o.columns {
            c.filled.finish();
            c.ghost.finish();
            c.runs.retain(|r| r.group != NONE);
            if c.messy {
                c.runs.sort_by_key(|r| r.a);
                let mut end = 0;
                for r in &mut c.runs {
                    r.a = r.a.max(end + 1);
                    end = end.max(r.b);
                }
                c.runs.retain(|r| r.a <= r.b);
            }
            c.formulas = c.runs.iter().map(|r| r.b - r.a + 1).sum();
        }
        Ok(o)
    }
}

/// At most 120 signs of a text, without entities.
fn short(raw: &[u8]) -> String {
    let mut v = Vec::new();
    plain(&raw[..raw.len().min(600)], &mut v);
    String::from_utf8_lossy(&v).chars().take(120).collect()
}
/// The first text inside `<is>`.
/// The whole text of a cell that holds its text itself.
fn all_words(d: &[u8], mut i: usize) -> String {
    let (mut inside, mut o) = (false, Vec::new());
    while let Ok(s) = step(d, i) {
        match s {
            Step::Tag(t, tag, n) => {
                if inside {
                    plain(t, &mut o);
                }
                if tag.name == b"is" && !tag.open {
                    break;
                }
                inside = tag.name == b"t" && tag.open && !tag.close;
                i = n;
            }
            Step::Skip(_, n) => i = n,
            Step::Verbatim(_, v, n) => {
                if inside {
                    o.extend_from_slice(v);
                }
                i = n;
            }
            Step::More => break,
        }
    }
    String::from_utf8_lossy(&o).into_owned()
}
fn first_words(d: &[u8], mut i: usize) -> String {
    let mut inside = false;
    while let Ok(s) = step(d, i) {
        match s {
            Step::Tag(t, tag, n) => {
                if inside {
                    return short(t);
                }
                if tag.name == b"is" {
                    break;
                }
                inside = tag.name == b"t" && tag.open && !tag.close;
                i = n;
            }
            Step::Skip(_, n) | Step::Verbatim(_, _, n) => i = n,
            Step::More => break,
        }
    }
    String::new()
}

const OPERATORS: [&str; 8] = ["lessThan", "lessThanOrEqual", "equal", "notEqual", "greaterThanOrEqual", "greaterThan", "between", "notBetween"];
fn mix(h: u64, word: &[u8]) -> u64 {
    word.iter().chain(b"|").fold(h, |h, c| (h ^ *c as u64).wrapping_mul(0x0100_0000_01b3))
}
const KINDS: [&str; 18] = [
    "expression",
    "cellIs",
    "colorScale",
    "dataBar",
    "iconSet",
    "top10",
    "uniqueValues",
    "duplicateValues",
    "containsText",
    "notContainsText",
    "beginsWith",
    "endsWith",
    "containsBlanks",
    "notContainsBlanks",
    "containsErrors",
    "notContainsErrors",
    "timePeriod",
    "aboveAverage",
];

#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Kind {
    #[default]
    Plain,
    Shared,
    Array,
    WhatIf,
}

#[derive(Default)]
struct Form {
    kind: Kind,
    shared: Option<u32>,
    area: Option<Rect>,
    inputs: [Option<(u32, u32)>; 2],
    marked: bool,
}
impl Form {
    #[inline]
    fn of(t: &Tag) -> Form {
        let mut f = Form::default();
        if t.rest.is_empty() {
            return f;
        }
        for (k, v) in crate::xml::Attrs(t.rest) {
            match k {
                b"t" => {
                    f.kind = match v {
                        b"shared" => Kind::Shared,
                        b"array" => Kind::Array,
                        b"dataTable" => Kind::WhatIf,
                        _ => Kind::Plain,
                    }
                }
                b"si" => f.shared = whole(v).and_then(|n| u32::try_from(n).ok()),
                b"ref" => f.area = rect(v),
                b"ca" => f.marked = v == b"1" || v == b"true",
                b"r1" => f.inputs[0] = cell_name(v),
                b"r2" => f.inputs[1] = cell_name(v),
                _ => {}
            }
        }
        f
    }
}
