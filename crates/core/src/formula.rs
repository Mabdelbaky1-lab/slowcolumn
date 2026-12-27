//! Reads formulas. Three steps: words and signs (`Lexer`), a key that is the same for a formula and its copy one row lower (`key`),
//! and a flat list of nodes (`parse`). Nothing is guessed: what does not follow the rules is refused, and the column is then "not known".

use alloc::{string::String, vec::Vec};

pub const LAST_ROW: i32 = 1_048_576;
pub const LAST_COL: i32 = 16_384;
const DEEPEST: u32 = 200;

/// One corner of an area. Fixed (`$`): the number itself. Not fixed: the distance from the cell that holds the formula.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct End {
    pub c: i32,
    pub r: i32,
    pub c_fix: bool,
    pub r_fix: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tok<'a> {
    Stop,
    Space,
    Num(&'a [u8]),
    /// A text without the outer quotes.
    Text(&'a [u8]),
    Error(&'a [u8]),
    Cell(End),
    /// `A:C` or `2:5`
    Cols(End, End),
    Rows(End, End),
    /// A name, a function or a table: the next sign decides.
    Word(&'a [u8]),
    /// What stands in front of `!`, without quotes.
    Sheet(&'a [u8]),
    /// What stands between `[` and `]`.
    Bracket(&'a [u8]),
    /// `+ - * / ^ & =` and `l g n` for `<= >= <>`
    Op(u8),
    Less,
    Greater,
    Open,
    Close,
    BraceOpen,
    BraceClose,
    Comma,
    Semicolon,
    Colon,
    Percent,
    Hash,
    At,
    Bad,
}

pub struct Lexer<'a> {
    pub d: &'a [u8],
    pub i: usize,
    col: i32,
    row: i32,
    /// The last token ended a value, directly before this position.
    after_value: bool,
}

#[inline(always)]
fn word_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'.' || c >= 0x80 || c == b'\\' || c == b'?'
}

const ERRORS: [&[u8]; 18] = [
    b"#NULL!",
    b"#DIV/0!",
    b"#VALUE!",
    b"#REF!",
    b"#NAME?",
    b"#NUM!",
    b"#N/A",
    b"#GETTING_DATA",
    b"#SPILL!",
    b"#CALC!",
    b"#FIELD!",
    b"#BLOCKED!",
    b"#CONNECT!",
    b"#UNKNOWN!",
    b"#PYTHON!",
    b"#BUSY!",
    b"#EXTERNAL!",
    b"#TIMEOUT!",
];

impl<'a> Lexer<'a> {
    pub fn new(d: &'a [u8], col: i32, row: i32) -> Self {
        Lexer { d, i: 0, col, row, after_value: false }
    }
    #[inline(always)]
    fn at(&self, i: usize) -> u8 {
        self.d.get(i).copied().unwrap_or(0)
    }
    /// Letters of a column from `i` on: number and next position.
    #[inline(always)]
    fn letters(&self, mut i: usize) -> Option<(i32, usize)> {
        let (s, mut c) = (i, 0i32);
        while i < s + 4 && self.at(i).is_ascii_alphabetic() {
            c = c * 26 + (self.at(i) & 31) as i32;
            i += 1;
        }
        (i > s && i <= s + 3 && c <= LAST_COL).then_some((c, i))
    }
    #[inline(always)]
    fn digits(&self, mut i: usize) -> Option<(i32, usize)> {
        let (s, mut r) = (i, 0i32);
        while i < s + 8 && self.at(i).is_ascii_digit() {
            r = r * 10 + (self.at(i) - b'0') as i32;
            i += 1;
        }
        (i > s && i <= s + 7 && self.at(s) != b'0' && r <= LAST_ROW).then_some((r, i))
    }
    fn end(&self, c: i32, r: i32, c_fix: bool, r_fix: bool) -> End {
        End { c: if c_fix { c } else { c - self.col }, r: if r_fix { r } else { r - self.row }, c_fix, r_fix }
    }
    /// A cell, or a pair of columns or rows. `None`: something else begins here.
    #[inline]
    fn place(&self, s: usize) -> Option<(Tok<'a>, usize)> {
        let d1 = self.at(s) == b'$';
        let i = s + d1 as usize;
        if let Some((c, i)) = self.letters(i) {
            let d2 = self.at(i) == b'$';
            if let Some((r, i)) = self.digits(i + d2 as usize) {
                let n = self.at(i);
                if !word_byte(n) && n != b'(' && n != b'!' && n != b'[' {
                    return Some((Tok::Cell(self.end(c, r, d1, d2)), i));
                }
                return None;
            }
            if self.at(i) == b':' {
                let d3 = self.at(i + 1) == b'$';
                if let Some((c2, i)) = self.letters(i + 1 + d3 as usize) {
                    let n = self.at(i);
                    if !word_byte(n) && n != b'(' && n != b'!' && n != b'[' && n != b'$' {
                        return Some((Tok::Cols(self.end(c, 1, d1, true), self.end(c2, LAST_ROW, d3, true)), i));
                    }
                }
            }
            return None;
        }
        if let Some((r, i)) = self.digits(i) {
            if self.at(i) == b':' {
                let d3 = self.at(i + 1) == b'$';
                if let Some((r2, i)) = self.digits(i + 1 + d3 as usize) {
                    if !word_byte(self.at(i)) && self.at(i) != b'!' {
                        return Some((Tok::Rows(self.end(1, r, true, d1), self.end(LAST_COL, r2, true, d3)), i));
                    }
                }
            }
        }
        None
    }

    /// The next word.
    #[inline]
    pub fn token(&mut self) -> Tok<'a> {
        let s = self.i;
        let Some(&c) = self.d.get(s) else { return Tok::Stop };
        let touching = self.after_value;
        self.after_value = false;
        self.i = s + 1;
        match c {
            b'A'..=b'Z' | b'a'..=b'z' | b'$' | b'0'..=b'9' | b'_' | b'\\' | b'.' | 0x80..=0xFF => {
                if let Some((t, i)) = self.place(s) {
                    self.i = i;
                    self.after_value = true;
                    return t;
                }
                if c.is_ascii_digit() || (c == b'.' && self.at(s + 1).is_ascii_digit()) {
                    return self.number(s);
                }
                if c == b'$' {
                    return Tok::Bad;
                }
                self.word(s)
            }
            b' ' | b'\t' | b'\n' | b'\r' => {
                while matches!(self.at(self.i), b' ' | b'\t' | b'\n' | b'\r') {
                    self.i += 1;
                }
                Tok::Space
            }
            b'"' => {
                let mut i = s + 1;
                loop {
                    i = crate::xml::find(self.d, i, b'"');
                    if i >= self.d.len() {
                        return Tok::Bad;
                    }
                    if self.at(i + 1) == b'"' {
                        i += 2;
                        continue;
                    }
                    self.i = i + 1;
                    return Tok::Text(&self.d[s + 1..i]);
                }
            }
            b'\'' => {
                let mut i = s + 1;
                loop {
                    i = crate::xml::find(self.d, i, b'\'');
                    if i >= self.d.len() {
                        return Tok::Bad;
                    }
                    if self.at(i + 1) == b'\'' {
                        i += 2;
                        continue;
                    }
                    if self.at(i + 1) != b'!' {
                        return Tok::Bad;
                    }
                    self.i = i + 2;
                    return Tok::Sheet(&self.d[s + 1..i]);
                }
            }
            b'[' => {
                let mut depth = 1;
                let mut i = s + 1;
                while depth > 0 {
                    match self.d.get(i) {
                        None => return Tok::Bad,
                        Some(b'\'') if touching => i += 1, // inside a table reference this sign protects the next one
                        Some(b'[') => depth += 1,
                        Some(b']') => depth -= 1,
                        _ => {}
                    }
                    i += 1;
                }
                if !touching {
                    // `[1]Sheet!A1` or `[1]!Name`: another workbook
                    let mut k = i;
                    while word_byte(self.at(k)) || matches!(self.at(k), b':' | b' ' | b'-') {
                        k += 1;
                    }
                    if self.at(k) == b'!' {
                        self.i = k + 1;
                        return Tok::Sheet(&self.d[s..k]);
                    }
                }
                self.i = i;
                self.after_value = true;
                Tok::Bracket(&self.d[s + 1..i - 1])
            }
            b'#' => {
                if touching && !self.at(s + 1).is_ascii_alphabetic() {
                    self.after_value = true;
                    return Tok::Hash;
                }
                match ERRORS.iter().find(|e| self.d[s..].starts_with(e)) {
                    Some(e) => {
                        self.i = s + e.len();
                        Tok::Error(e)
                    }
                    None => Tok::Bad,
                }
            }
            b'+' | b'-' | b'*' | b'/' | b'^' | b'&' | b'=' => Tok::Op(c),
            b'<' | b'>' => {
                let n = self.at(s + 1);
                let two = match (c, n) {
                    (b'<', b'=') => b'l',
                    (b'>', b'=') => b'g',
                    (b'<', b'>') => b'n',
                    _ => return if c == b'<' { Tok::Less } else { Tok::Greater },
                };
                self.i = s + 2;
                Tok::Op(two)
            }
            b'(' => Tok::Open,
            b')' => {
                self.after_value = true;
                Tok::Close
            }
            b'{' => Tok::BraceOpen,
            b'}' => Tok::BraceClose,
            b',' => Tok::Comma,
            b';' => Tok::Semicolon,
            b':' => Tok::Colon,
            b'%' => Tok::Percent,
            b'@' => Tok::At,
            _ => Tok::Bad,
        }
    }
    fn number(&mut self, s: usize) -> Tok<'a> {
        let mut i = s;
        while self.at(i).is_ascii_digit() {
            i += 1;
        }
        if self.at(i) == b'.' {
            i += 1;
            while self.at(i).is_ascii_digit() {
                i += 1;
            }
        }
        if matches!(self.at(i), b'e' | b'E') {
            let k = i + 1 + matches!(self.at(i + 1), b'+' | b'-') as usize;
            if self.at(k).is_ascii_digit() {
                i = k;
                while self.at(i).is_ascii_digit() {
                    i += 1;
                }
            }
        }
        // `2020data!A1`: a sheet whose name begins with a digit, written without quotes by some programs
        let mut k = i;
        while word_byte(self.at(k)) {
            k += 1;
        }
        if self.at(k) == b'!' {
            self.i = k + 1;
            return Tok::Sheet(&self.d[s..k]);
        }
        if k > i {
            return Tok::Bad;
        }
        self.i = i;
        Tok::Num(&self.d[s..i])
    }
    fn word(&mut self, s: usize) -> Tok<'a> {
        let mut i = s;
        while word_byte(self.at(i)) {
            i += 1;
        }
        if self.at(i) == b'!' {
            self.i = i + 1;
            return Tok::Sheet(&self.d[s..i]);
        }
        if self.at(i) == b':' {
            // `Jan:Dec!A1`: a stack of sheets
            let mut k = i + 1;
            while word_byte(self.at(k)) {
                k += 1;
            }
            if k > i + 1 && self.at(k) == b'!' {
                self.i = k + 1;
                return Tok::Sheet(&self.d[s..k]);
            }
        }
        self.i = i;
        self.after_value = true;
        Tok::Word(&self.d[s..i])
    }
}

fn number_into(v: i32, out: &mut Vec<u8>) {
    let mut z = ((v << 1) ^ (v >> 31)) as u32;
    while z >= 128 {
        out.push(z as u8 | 128);
        z >>= 7;
    }
    out.push(z as u8);
}

/// Writes the formula with distances in place of not fixed references. Two cells with the same key hold the same formula in the sense of
/// "copied down". Different formulas never get the same key, because every other sign is copied as it is.
/// `false`: a sign that the lexer does not know; the key is then only good for the identical text.
pub fn key(text: &[u8], col: i32, row: i32, out: &mut Vec<u8>) -> bool {
    let mut l = Lexer::new(text, col, row);
    loop {
        let from = l.i;
        let (mark, a, b) = match l.token() {
            Tok::Stop => return true,
            Tok::Bad => {
                out.extend_from_slice(&text[from..]);
                out.push(2);
                return false;
            }
            Tok::Cell(a) => (4u8, a, None),
            Tok::Cols(a, b) => (5, a, Some(b)),
            Tok::Rows(a, b) => (6, a, Some(b)),
            _ => {
                out.extend_from_slice(&text[from..l.i]);
                continue;
            }
        };
        out.push(1);
        out.push(mark << 4 | (a.c_fix as u8) | (a.r_fix as u8) << 1 | b.map_or(0, |b| (b.c_fix as u8) << 2 | (b.r_fix as u8) << 3));
        number_into(a.c, out);
        number_into(a.r, out);
        if let Some(b) = b {
            number_into(b.c, out);
            number_into(b.r, out);
        }
    }
}

/// Does it look at another cell when it is copied? `true` also for a formula that nobody can read.
pub fn moves(text: &[u8]) -> bool {
    let mut l = Lexer::new(text, 1, 1);
    loop {
        match l.token() {
            Tok::Stop => return false,
            Tok::Bad => return true,
            Tok::Cell(a) if !(a.c_fix && a.r_fix) => return true,
            Tok::Cols(a, b) if !(a.c_fix && b.c_fix) => return true,
            Tok::Rows(a, b) if !(a.r_fix && b.r_fix) => return true,
            _ => {}
        }
    }
}

/// A formula as Excel shows it. In the file newer functions and the names inside LAMBDA carry a prefix (`_xlfn.MAP`, `_xlpm.x`), `A1#` is written as
/// `_xlfn.ANCHORARRAY(A1)` and `@` as `_xlfn.SINGLE(...)`. Nobody has ever seen these words in a cell, and whoever pastes them may get #NAME?.
pub fn shown(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    // For each open bracket: what has to stand in place of the closing one.
    let mut open: Vec<&str> = Vec::new();
    let (mut rest, mut inside) = (text, None);
    while let Some(c) = rest.chars().next() {
        if inside.is_none() && !out.ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '.') {
            if let Some(r) = rest.strip_prefix("_xlfn.ANCHORARRAY(") {
                open.push("#");
                rest = r;
                continue;
            }
            if let Some(r) = rest.strip_prefix("_xlfn.SINGLE(") {
                open.push("");
                out.push('@');
                rest = r;
                continue;
            }
            if let Some(r) = ["_xlfn._xlws.", "_xlfn.", "_xlpm.", "_xlws."].iter().find_map(|p| rest.strip_prefix(p)) {
                rest = r;
                continue;
            }
        }
        rest = &rest[c.len_utf8()..];
        match (inside, c) {
            (Some(q), c) if q == c => inside = None,
            (None, '"' | '\'') => inside = Some(c),
            (None, '(') => open.push(")"),
            (None, ')') => {
                out.push_str(open.pop().unwrap_or(")"));
                continue;
            }
            _ => {}
        }
        out.push(c);
    }
    out
}

/// The same formula, copied from one cell to another one. `None`: a reference would leave the sheet.
pub fn copied(text: &[u8], from: (u32, u32), to: (u32, u32)) -> Option<Vec<u8>> {
    let mut l = Lexer::new(text, from.0 as i32, from.1 as i32);
    let mut out = Vec::with_capacity(text.len() + 8);
    loop {
        let at = l.i;
        let t = l.token();
        let mut end = |e: End, col: bool, row: bool| -> Option<()> {
            let (c, r) = (if e.c_fix { e.c } else { e.c + to.0 as i32 }, if e.r_fix { e.r } else { e.r + to.1 as i32 });
            if !(1..=LAST_COL).contains(&c) || !(1..=LAST_ROW).contains(&r) {
                return None;
            }
            if col {
                out.extend_from_slice(if e.c_fix { b"$" } else { b"" });
                out.extend_from_slice(column_name(c as u32).as_bytes());
            }
            if row {
                out.extend_from_slice(if e.r_fix { b"$" } else { b"" });
                out.extend_from_slice(alloc::format!("{r}").as_bytes());
            }
            Some(())
        };
        match t {
            Tok::Stop => return Some(out),
            Tok::Bad => return None,
            Tok::Cell(e) => end(e, true, true)?,
            Tok::Cols(a, b) => {
                end(a, true, false)?;
                out.push(b':');
                let mut end = |e: End| {
                    out.extend_from_slice(if e.c_fix { b"$" } else { b"" });
                    let c = if e.c_fix { e.c } else { e.c + to.0 as i32 };
                    (1..=LAST_COL).contains(&c).then(|| out.extend_from_slice(column_name(c as u32).as_bytes()))
                };
                end(b)?;
            }
            Tok::Rows(a, b) => {
                end(a, false, true)?;
                out.push(b':');
                let r = if b.r_fix { b.r } else { b.r + to.1 as i32 };
                if !(1..=LAST_ROW).contains(&r) {
                    return None;
                }
                out.extend_from_slice(if b.r_fix { b"$" } else { b"" });
                out.extend_from_slice(alloc::format!("{r}").as_bytes());
            }
            _ => out.extend_from_slice(&text[at..l.i]),
        }
    }
}

/// On which sheet an area lies.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Where {
    Here,
    Sheet(u16),
    /// A stack of sheets, first and last.
    Sheets(u16, u16),
    /// Another workbook.
    Outside(u16),
    /// `#REF!` or a sheet that does not exist.
    Lost,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    Cell,
    Area,
    Cols,
    Rows,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Area {
    pub on: Where,
    pub a: End,
    pub b: End,
    pub shape: Shape,
}

/// Index of a node. Parts of a formula always come before the thing that they are part of.
pub type N = u32;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Node {
    Num(f64),
    /// A text: index into `words`. Two quotes stand for one.
    Text(u32),
    Bool(bool),
    Error,
    /// An argument that was left out.
    Missing,
    Area(Area),
    /// A name: index into `words`. The second value is the sheet in front of it.
    Word(u32, Where),
    /// A part of a table: the word is the table, the second one what stands in the brackets.
    Table(u32, u32),
    /// Sign in front or `%` behind.
    One(u8, N),
    Two(u8, N, N),
    /// Function (index into `words`), first argument in `list`, number of arguments. `Where` is set for functions of other workbooks.
    Call(u32, u32, u32, Where),
    /// The result of something is called like a function.
    Apply(N, u32, u32),
    /// `{1,2;3,4}` with so many values
    Constant(u32),
    /// `:` between things that are only known during the calculation, for example `A1:INDEX(...)`
    Range(N, N),
    Union(N, N),
    Meet(N, N),
    Spill(N),
    /// `@`: only one cell of an area
    Single(N),
}

#[derive(Default)]
pub struct Formula {
    pub nodes: Vec<Node>,
    pub list: Vec<N>,
    /// Names as they stand in the formula.
    pub words: Vec<Vec<u8>>,
    /// For each node: from where to where it stands in the text, with its brackets.
    pub spans: Vec<(u32, u32)>,
}

impl Formula {
    /// `100`, `-5%`, `TODAY()-30`, `DATE(2026,1,31)`: never a text, never an error, whatever stands in the cells.
    pub fn surely_a_number(&self, n: N) -> bool {
        match self.nodes[n as usize] {
            Node::Num(_) => true,
            Node::One(_, x) => self.surely_a_number(x),
            Node::Two(b'+' | b'-' | b'*', x, y) => self.surely_a_number(x) && self.surely_a_number(y),
            Node::Call(w, first, count, Where::Here) => {
                let args = &self.list[first as usize..(first + count) as usize];
                match self.words[w as usize].to_ascii_uppercase().as_slice() {
                    b"TODAY" | b"NOW" => args.is_empty(),
                    b"DATE" => args.len() == 3 && args.iter().all(|a| self.surely_a_number(*a)),
                    _ => false,
                }
            }
            _ => false,
        }
    }
}

/// Why a formula could not be read. Fixed words, never text out of the file.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refusal {
    Sign,
    Order,
    Deep,
    Empty,
}

/// What the parser has to know about the workbook.
pub trait Sheets {
    /// The number of the sheet with this name. The name is as in the file, `''` stands for one quote.
    fn sheet(&self, name: &[u8]) -> Option<u16>;
}

pub fn parse(text: &[u8], col: i32, row: i32, sheets: &dyn Sheets, f: &mut Formula) -> Result<N, Refusal> {
    f.nodes.clear();
    f.list.clear();
    f.words.clear();
    f.spans.clear();
    let mut p = Parser { l: Lexer::new(text, col, row), t: Tok::Stop, from: 0, end: 0, spaced: false, sheets, f, deep: 0 };
    p.step();
    if p.t == Tok::Op(b'=') {
        p.step(); // some programs write the equals sign into the file
    }
    if p.t == Tok::Stop {
        return Err(Refusal::Empty);
    }
    let n = p.expr(0)?;
    if p.t == Tok::Stop {
        Ok(n)
    } else {
        Err(if p.t == Tok::Bad { Refusal::Sign } else { Refusal::Order })
    }
}

struct Parser<'a, 'b> {
    l: Lexer<'a>,
    t: Tok<'a>,
    /// Where the current token begins, and where the one before it ended.
    from: usize,
    end: usize,
    /// Blanks stood in front of the current token.
    spaced: bool,
    sheets: &'b dyn Sheets,
    f: &'b mut Formula,
    deep: u32,
}

impl<'a> Parser<'a, '_> {
    fn step(&mut self) {
        self.spaced = false;
        (self.end, self.from) = (self.l.i, self.l.i);
        self.t = self.l.token();
        if self.t == Tok::Space {
            self.spaced = true;
            self.from = self.l.i;
            self.t = self.l.token();
        }
    }
    fn add(&mut self, n: Node) -> N {
        self.f.nodes.push(n);
        self.f.spans.push((0, 0));
        self.f.nodes.len() as N - 1
    }
    fn word(&mut self, w: &[u8]) -> u32 {
        // Formulas have few different words; a search is quicker than a table.
        if let Some(i) = self.f.words.iter().position(|x| x == w) {
            return i as u32;
        }
        self.f.words.push(w.to_vec());
        self.f.words.len() as u32 - 1
    }
    fn wrong(&self) -> Refusal {
        if self.t == Tok::Bad {
            Refusal::Sign
        } else {
            Refusal::Order
        }
    }
    /// Can this node be a reference? Only then a blank is the sign for "the cells that both have".
    fn refers(&self, n: N) -> bool {
        matches!(self.f.nodes[n as usize], Node::Area(_) | Node::Word(..) | Node::Table(..) | Node::Call(..) | Node::Range(..) | Node::Union(..) | Node::Meet(..) | Node::Spill(_))
    }

    fn expr(&mut self, least: u8) -> Result<N, Refusal> {
        self.deep += 1;
        if self.deep > DEEPEST {
            return Err(Refusal::Deep);
        }
        let begin = self.from as u32;
        let mut left = match self.t {
            Tok::Op(s @ (b'-' | b'+')) => {
                self.step();
                let x = self.expr(6)?;
                self.add(Node::One(s, x))
            }
            Tok::At => {
                self.step();
                let x = self.expr(7)?;
                self.add(Node::Single(x))
            }
            _ => self.value()?,
        };
        loop {
            self.f.spans[left as usize] = (begin, self.end as u32);
            let (level, op) = match self.t {
                Tok::Percent => {
                    self.step();
                    left = self.add(Node::One(b'%', left));
                    continue;
                }
                Tok::Hash => {
                    self.step();
                    left = self.add(Node::Spill(left));
                    continue;
                }
                Tok::Colon => (9, b':'),
                Tok::Op(o @ (b'*' | b'/')) => (4, o),
                Tok::Op(o @ (b'+' | b'-')) => (3, o),
                Tok::Op(b'^') => (5, b'^'),
                Tok::Op(b'&') => (2, b'&'),
                Tok::Op(o @ (b'=' | b'l' | b'g' | b'n')) => (1, o),
                Tok::Less => (1, b'<'),
                Tok::Greater => (1, b'>'),
                Tok::Cell(_) | Tok::Cols(..) | Tok::Rows(..) | Tok::Word(_) | Tok::Sheet(_) | Tok::Open if self.spaced && self.refers(left) => (8, b' '),
                _ => break,
            };
            if level < least {
                break;
            }
            if op != b' ' {
                self.step();
            }
            let right = self.expr(level + 1)?;
            left = match op {
                b':' => match (self.f.nodes[left as usize], self.f.nodes[right as usize]) {
                    // The usual case: two cells make one area.
                    (Node::Area(x), Node::Area(y)) if x.shape == Shape::Cell && y.shape == Shape::Cell && right == left + 1 && (y.on == Where::Here || y.on == x.on) => {
                        self.f.nodes.truncate(left as usize);
                        self.f.spans.truncate(left as usize);
                        self.add(Node::Area(Area { on: x.on, a: x.a, b: y.a, shape: Shape::Area }))
                    }
                    _ => self.add(Node::Range(left, right)),
                },
                b' ' => self.add(Node::Meet(left, right)),
                _ => self.add(Node::Two(op, left, right)),
            };
        }
        self.deep -= 1;
        Ok(left)
    }

    fn value(&mut self) -> Result<N, Refusal> {
        let t = self.t;
        match t {
            Tok::Num(s) => {
                self.step();
                let v = core::str::from_utf8(s).ok().and_then(|s| s.parse().ok()).unwrap_or(f64::NAN);
                Ok(self.add(Node::Num(v)))
            }
            Tok::Text(s) => {
                self.step();
                let w = self.word(s);
                Ok(self.add(Node::Text(w)))
            }
            Tok::Error(_) => {
                self.step();
                Ok(self.add(Node::Error))
            }
            Tok::Cell(_) | Tok::Cols(..) | Tok::Rows(..) => self.area(Where::Here),
            Tok::Sheet(s) => {
                self.step();
                let on = self.sheet(s);
                match self.t {
                    Tok::Cell(_) | Tok::Cols(..) | Tok::Rows(..) => self.area(on),
                    Tok::Error(_) => {
                        self.step();
                        Ok(self.add(Node::Error))
                    }
                    Tok::Word(w) => self.named(w, on),
                    _ => Err(self.wrong()),
                }
            }
            Tok::Word(w) => self.named(w, Where::Here),
            Tok::Open => {
                self.step();
                let mut n = self.expr(0)?;
                while self.t == Tok::Comma {
                    self.step();
                    let m = self.expr(0)?;
                    n = self.add(Node::Union(n, m));
                }
                self.expect(Tok::Close)?;
                if self.t == Tok::Open && !self.spaced {
                    return self.apply(n);
                }
                Ok(n)
            }
            Tok::BraceOpen => {
                self.step();
                let mut count = 0;
                loop {
                    if let Tok::Op(b'-' | b'+') = self.t {
                        self.step();
                    }
                    match self.t {
                        Tok::Num(_) | Tok::Text(_) | Tok::Error(_) | Tok::Word(b"TRUE" | b"FALSE") => count += 1,
                        _ => return Err(self.wrong()),
                    }
                    self.step();
                    match self.t {
                        Tok::Comma | Tok::Semicolon => self.step(),
                        Tok::BraceClose => break,
                        _ => return Err(self.wrong()),
                    }
                }
                self.step();
                Ok(self.add(Node::Constant(count)))
            }
            _ => Err(self.wrong()),
        }
    }
    fn expect(&mut self, t: Tok) -> Result<(), Refusal> {
        if self.t != t {
            return Err(self.wrong());
        }
        self.step();
        Ok(())
    }
    fn area(&mut self, on: Where) -> Result<N, Refusal> {
        let n = match self.t {
            Tok::Cell(a) => Area { on, a, b: a, shape: Shape::Cell },
            Tok::Cols(a, b) => Area { on, a, b, shape: Shape::Cols },
            Tok::Rows(a, b) => Area { on, a, b, shape: Shape::Rows },
            _ => return Err(self.wrong()),
        };
        self.step();
        Ok(self.add(Node::Area(n)))
    }
    fn sheet(&self, s: &[u8]) -> Where {
        let mut s = s;
        if s.first() == Some(&b'[') {
            let Some(e) = s.iter().position(|&c| c == b']') else { return Where::Lost };
            // Normally a number. Some programs write the name of the file; which one it is does not matter for the counting.
            return Where::Outside(crate::xml::whole(&s[1..e]).and_then(|n| u16::try_from(n).ok()).unwrap_or(0));
        }
        if let Some(e) = s.iter().rposition(|&c| c == b']') {
            // 'C:\folder\[book.xlsx]Sheet1'
            if s[..e].contains(&b'[') {
                return Where::Outside(0);
            }
            s = &s[e + 1..];
        }
        if let Some(i) = self.sheets.sheet(s) {
            return Where::Sheet(i);
        }
        if let Some(k) = s.iter().position(|&c| c == b':') {
            if let (Some(a), Some(b)) = (self.sheets.sheet(&s[..k]), self.sheets.sheet(&s[k + 1..])) {
                return Where::Sheets(a.min(b), a.max(b));
            }
        }
        Where::Lost
    }
    fn named(&mut self, w: &'a [u8], on: Where) -> Result<N, Refusal> {
        self.step();
        match self.t {
            Tok::Open if !self.spaced => {
                let (first, count) = self.arguments()?;
                let w = self.word(w);
                let n = self.add(Node::Call(w, first, count, on));
                if self.t == Tok::Open && !self.spaced {
                    self.apply(n)
                } else {
                    Ok(n)
                }
            }
            Tok::Bracket(b) if !self.spaced => {
                self.step();
                let (w, b) = (self.word(w), self.word(b));
                Ok(self.add(Node::Table(w, b)))
            }
            _ if on == Where::Here && w.eq_ignore_ascii_case(b"TRUE") => Ok(self.add(Node::Bool(true))),
            _ if on == Where::Here && w.eq_ignore_ascii_case(b"FALSE") => Ok(self.add(Node::Bool(false))),
            _ => {
                let w = self.word(w);
                Ok(self.add(Node::Word(w, on)))
            }
        }
    }
    fn apply(&mut self, f: N) -> Result<N, Refusal> {
        let (first, count) = self.arguments()?;
        Ok(self.add(Node::Apply(f, first, count)))
    }
    /// Reads `(a, b, c)`. The arguments of nested calls come first in the list, so they are collected here before they are stored.
    fn arguments(&mut self) -> Result<(u32, u32), Refusal> {
        self.step();
        let mut args: Vec<N> = Vec::new();
        loop {
            match self.t {
                Tok::Close => {
                    if !args.is_empty() {
                        let n = self.add(Node::Missing);
                        args.push(n);
                    }
                    break;
                }
                Tok::Comma => {
                    let n = self.add(Node::Missing);
                    args.push(n);
                    self.step();
                }
                _ => {
                    let n = self.expr(0)?;
                    args.push(n);
                    match self.t {
                        Tok::Comma => self.step(),
                        Tok::Close => break,
                        _ => return Err(self.wrong()),
                    }
                }
            }
        }
        self.step();
        let first = self.f.list.len() as u32;
        self.f.list.extend_from_slice(&args);
        Ok((first, args.len() as u32))
    }
}

/// The letters of a column: 1 is A.
pub fn column_name(mut c: u32) -> String {
    let mut s = Vec::new();
    while c > 0 {
        c -= 1;
        s.push(b'A' + (c % 26) as u8);
        c /= 26;
    }
    s.reverse();
    String::from_utf8(s).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::format;
    struct Two;
    impl Sheets for Two {
        fn sheet(&self, name: &[u8]) -> Option<u16> {
            [&b"Orders"[..], b"Old list", b"It''s", b"2020", b"Jan", b"Dec"].iter().position(|x| x.eq_ignore_ascii_case(name)).map(|x| x as u16)
        }
    }
    fn same(a: &str, at: (i32, i32), b: &str, bt: (i32, i32)) -> bool {
        let (mut x, mut y) = (Vec::new(), Vec::new());
        key(a.as_bytes(), at.0, at.1, &mut x);
        key(b.as_bytes(), bt.0, bt.1, &mut y);
        x == y
    }
    #[test]
    fn copies_have_one_key() {
        assert!(same("SUM($F$2:F2)", (9, 2), "SUM($F$2:F3)", (9, 3)));
        assert!(same("A2&\"A2\"", (2, 2), "A9&\"A2\"", (2, 9)));
        assert!(!same("A2&\"A2\"", (2, 2), "A9&\"A9\"", (2, 9)));
        assert!(same("SUM(2:2)+LOG10(B2)", (1, 5), "SUM(3:3)+LOG10(B3)", (1, 6)));
        assert!(same("'A1'!B2+Q1!C2", (1, 2), "'A1'!B3+Q1!C3", (1, 3)));
        assert!(!same("$A$1", (1, 1), "$A$2", (1, 2)));
        assert!(same("T1[[#This Row],[a']b]]*2", (1, 1), "T1[[#This Row],[a']b]]*2", (1, 2)));
    }
    fn show(f: &Formula, n: N) -> String {
        match f.nodes[n as usize] {
            Node::Num(v) => format!("{v}"),
            Node::Text(w) => String::from(if f.words[w as usize].is_empty() { "\"\"" } else { "\"t\"" }),
            Node::Bool(b) => format!("{b}"),
            Node::Error => "#".into(),
            Node::Missing => "_".into(),
            Node::Area(a) => format!("{:?}{:?}", a.on, a.shape),
            Node::Word(w, _) => String::from_utf8_lossy(&f.words[w as usize]).into(),
            Node::Table(w, b) => format!("{}<{}>", String::from_utf8_lossy(&f.words[w as usize]), String::from_utf8_lossy(&f.words[b as usize])),
            Node::One(o, x) => format!("({}{})", o as char, show(f, x)),
            Node::Two(o, x, y) => format!("({} {} {})", show(f, x), o as char, show(f, y)),
            Node::Call(w, a, c, _) => format!("{}({})", String::from_utf8_lossy(&f.words[w as usize]), (a..a + c).map(|i| show(f, f.list[i as usize])).collect::<Vec<_>>().join(",")),
            Node::Apply(x, a, c) => format!("{}({})", show(f, x), (a..a + c).map(|i| show(f, f.list[i as usize])).collect::<Vec<_>>().join(",")),
            Node::Constant(k) => format!("{{{k}}}"),
            Node::Range(x, y) => format!("[{}:{}]", show(f, x), show(f, y)),
            Node::Union(x, y) => format!("[{},{}]", show(f, x), show(f, y)),
            Node::Meet(x, y) => format!("[{} {}]", show(f, x), show(f, y)),
            Node::Spill(x) => format!("{}#", show(f, x)),
            Node::Single(x) => format!("@{}", show(f, x)),
        }
    }
    fn read(s: &str) -> String {
        let mut f = Formula::default();
        match parse(s.as_bytes(), 5, 10, &Two, &mut f) {
            Ok(n) => show(&f, n),
            Err(e) => format!("{e:?}"),
        }
    }
    #[test]
    fn copies_and_places() {
        let copy = |t: &str, a, b| copied(t.as_bytes(), a, b).map(|v| String::from_utf8(v).unwrap_or_default());
        assert_eq!(copy("SUM($F$2:F2)*'A1'!B:C+Q1!2:$3&\"A1\"", (9, 2), (10, 5)).as_deref(), Some("SUM($F$2:G5)*'A1'!C:D+Q1!5:$3&\"A1\""));
        assert_eq!(copy("A1", (2, 2), (1, 1)), None);
        let t = "IF( ISNA(VLOOKUP(A2,$B:$C,2,0)) , (1+2)*3 ,A$1:B2)";
        let mut f = Formula::default();
        let n = parse(t.as_bytes(), 5, 2, &Two, &mut f).unwrap();
        let at = |n: N| &t[f.spans[n as usize].0 as usize..f.spans[n as usize].1 as usize];
        let Node::Call(_, first, count, _) = f.nodes[n as usize] else { panic!() };
        assert_eq!(at(n), t);
        assert_eq!((first..first + count).map(|i| at(f.list[i as usize])).collect::<Vec<_>>(), ["ISNA(VLOOKUP(A2,$B:$C,2,0))", "(1+2)*3", "A$1:B2"]);
        let Node::Two(b'*', x, y) = f.nodes[f.list[first as usize + 1] as usize] else { panic!() };
        assert_eq!([at(x), at(y)], ["(1+2)", "3"]);
    }
    #[test]
    fn structure() {
        assert_eq!(read("1+2*3^4&\"x\"=5"), "(((1 + (2 * (3 ^ 4))) & \"t\") = 5)");
        assert_eq!(read("-2^2"), "((-2) ^ 2)");
        assert_eq!(read("50%*2"), "((%50) * 2)");
        assert_eq!(read("IF(A1,,2)"), "IF(HereCell,_,2)");
        assert_eq!(read("F(1,)"), "F(1,_)");
        assert_eq!(read("NOW()"), "NOW()");
        assert_eq!(read("SUM(A1:B2,Orders!C:C,'Old list'!3:4)"), "SUM(HereArea,Sheet(0)Cols,Sheet(1)Rows)");
        assert_eq!(read("SUM(Jan:Dec!A1)"), "SUM(Sheets(4, 5)Cell)");
        assert_eq!(read("'It''s'!A1+'2020'!A1+2020!A1"), "((Sheet(2)Cell + Sheet(3)Cell) + Sheet(3)Cell)");
        assert_eq!(read("[1]Sheet1!A1+'[2]a b'!$A:$C+[3]!name"), "((Outside(1)Cell + Outside(2)Cols) + name)");
        assert_eq!(read("Nowhere!A1"), "LostCell");
        assert_eq!(read("Orders!#REF!+#N/A"), "(# + #)");
        assert_eq!(read("A1:INDEX(A:A,5)"), "[HereCell:INDEX(HereCols,5)]");
        assert_eq!(read("SUM((A1:A5,C1:C5))"), "SUM([HereArea,HereArea])");
        assert_eq!(read("SUM(A1:C5 B2:D9)"), "SUM([HereArea HereArea])");
        assert_eq!(read("A1# + 1"), "(HereCell# + 1)");
        assert_eq!(read("@A1:A5"), "@HereArea");
        assert_eq!(read("SUM({1,2;-3,TRUE})"), "SUM({4})");
        assert_eq!(read("Sales[[#This Row],[a]]*tax"), "(Sales<[#This Row],[a]> * tax)");
        assert_eq!(read("_xlfn.LET(_xlpm.x,1,_xlpm.x+1)"), "_xlfn.LET(_xlpm.x,1,(_xlpm.x + 1))");
        assert_eq!(read("LAMBDA(x,x+1)(5)"), "LAMBDA(x,(x + 1))(5)");
        assert_eq!(read("LOG10(5)+XFE1+A1048577"), "((LOG10(5) + XFE1) + A1048577)");
        assert_eq!(read("مبيعات*2"), "(مبيعات * 2)");
    }
    #[test]
    fn as_people_see_it() {
        for (file, screen) in [
            ("_xlfn.LET(_xlpm.x,1,_xlpm.x+1)", "LET(x,1,x+1)"),
            ("SUM(_xlfn._xlws.FILTER(A1:A9,_xlfn.ANCHORARRAY(B1)>(1+2)))", "SUM(FILTER(A1:A9,B1#>(1+2)))"),
            ("_xlfn.SINGLE(A1:A5)*2", "@A1:A5*2"),
            ("\"_xlfn.LET(\"&'_xlfn.a'!A1&my_xlfn.x", "\"_xlfn.LET(\"&'_xlfn.a'!A1&my_xlfn.x"),
            ("SUM(A1)", "SUM(A1)"),
            ("COUNTIF(مبيعات,\")\")", "COUNTIF(مبيعات,\")\")"),
        ] {
            assert_eq!(shown(file), screen);
        }
    }
    #[test]
    fn refuses() {
        for s in ["", "1+", "SUM(", "SUM(1", "1 2", "\"open", "'x'A1", "a b c)", "{1,A1}", "1+*2", "A1:", "$5", "|", "cmd|'/c x'!A1", "((1)"] {
            assert!(matches!(read(s).as_str(), "Sign" | "Order" | "Empty"), "{s}: {}", read(s));
        }
        let deep = alloc::string::String::from("(").repeat(5000) + "1";
        assert_eq!(read(&deep), "Deep");
        let long = (0..4000).map(|_| "A1").collect::<Vec<_>>().join("+");
        assert!(read(&long).len() > 100);
    }
}
