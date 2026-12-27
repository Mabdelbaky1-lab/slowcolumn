//! A small reader for the XML in workbooks. It works on the piece of text that is there and asks for more when an element is not complete.
//! It does not build a tree. A document type is refused, so nobody can hide a bomb of nested entities in it.

use crate::inflate::{Flow, Sink};
use crate::source::Problem;
use alloc::vec::Vec;

/// Position of the next byte `c` from `i` on, or the length of `d`. Looks at eight bytes at a time.
#[inline(always)]
pub fn find(d: &[u8], mut i: usize, c: u8) -> usize {
    let k = u64::from_ne_bytes([c; 8]);
    while let Some(w) = d.get(i..i + 8) {
        let x = u64::from_le_bytes([w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7]]) ^ k;
        let y = x.wrapping_sub(0x0101_0101_0101_0101) & !x & 0x8080_8080_8080_8080;
        if y != 0 {
            return i + (y.trailing_zeros() >> 3) as usize;
        }
        i += 8;
    }
    while i < d.len() && d[i] != c {
        i += 1;
    }
    i
}

/// One tag. The name is without the prefix of its namespace; the prefix is there separately.
#[derive(Clone, Copy)]
pub struct Tag<'a> {
    pub prefix: &'a [u8],
    pub name: &'a [u8],
    /// Everything after the name.
    pub rest: &'a [u8],
    pub open: bool,
    pub close: bool,
}

impl<'a> Tag<'a> {
    /// The raw value of an attribute, whatever its prefix is.
    pub fn get(&self, key: &[u8]) -> Option<&'a [u8]> {
        Attrs(self.rest).find(|(k, _)| k.len() >= key.len() && k.ends_with(key) && (k.len() == key.len() || k[k.len() - key.len() - 1] == b':')).map(|x| x.1)
    }
    pub fn number(&self, key: &[u8]) -> Option<u64> {
        whole(self.get(key)?)
    }
    /// `None`: the attribute is not there.
    pub fn yes(&self, key: &[u8]) -> Option<bool> {
        Some(matches!(self.get(key)?, b"1" | b"true" | b"on"))
    }
    pub fn text(&self, key: &[u8]) -> Option<Vec<u8>> {
        let mut o = Vec::new();
        plain(self.get(key)?, &mut o);
        Some(o)
    }
}

pub fn whole(s: &[u8]) -> Option<u64> {
    let s = s.trim_ascii();
    if s.is_empty() || s.len() > 19 {
        return None;
    }
    let mut n = 0u64;
    for &c in s {
        if !c.is_ascii_digit() {
            return None;
        }
        n = n * 10 + (c - b'0') as u64;
    }
    Some(n)
}

/// Name and raw value of each attribute.
pub struct Attrs<'a>(pub &'a [u8]);
impl<'a> Iterator for Attrs<'a> {
    type Item = (&'a [u8], &'a [u8]);
    fn next(&mut self) -> Option<Self::Item> {
        let d = self.0;
        let mut i = 0;
        while i < d.len() && d[i].is_ascii_whitespace() {
            i += 1;
        }
        let s = i;
        while i < d.len() && d[i] != b'=' && !d[i].is_ascii_whitespace() {
            i += 1;
        }
        let name = &d[s..i];
        while i < d.len() && (d[i].is_ascii_whitespace() || d[i] == b'=') {
            i += 1;
        }
        let q = *d.get(i)?;
        if q != b'"' && q != b'\'' {
            return None;
        }
        let e = find(d, i + 1, q);
        if e >= d.len() {
            return None;
        }
        self.0 = &d[e + 1..];
        Some((name, &d[i + 1..e]))
    }
}

/// Replaces `&lt;`, `&#10;` and the like. Unknown entities stay as they are.
pub fn plain(raw: &[u8], out: &mut Vec<u8>) {
    let mut i = 0;
    loop {
        let a = find(raw, i, b'&');
        out.extend_from_slice(&raw[i..a]);
        if a >= raw.len() {
            return;
        }
        let e = (a + 1..raw.len().min(a + 12)).find(|&k| raw[k] == b';');
        let Some(e) = e else {
            out.push(b'&');
            i = a + 1;
            continue;
        };
        let c = match &raw[a + 1..e] {
            b"lt" => Some('<'),
            b"gt" => Some('>'),
            b"amp" => Some('&'),
            b"quot" => Some('"'),
            b"apos" => Some('\''),
            [b'#', b'x' | b'X', h @ ..] => core::str::from_utf8(h).ok().and_then(|h| u32::from_str_radix(h, 16).ok()).and_then(char::from_u32),
            [b'#', n @ ..] => whole(n).and_then(|n| u32::try_from(n).ok()).and_then(char::from_u32),
            _ => None,
        };
        match c {
            Some(c) => out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes()),
            None => out.extend_from_slice(&raw[a..=e]),
        }
        i = e + 1;
    }
}

pub enum Step<'a> {
    /// Text up to the tag, the tag, and where the text goes on.
    Tag(&'a [u8], Tag<'a>, usize),
    /// Text, then a stretch that is not markup.
    Verbatim(&'a [u8], &'a [u8], usize),
    /// Text, then a comment or a processing instruction.
    Skip(&'a [u8], usize),
    /// The piece ends before the next tag is complete.
    More,
}

/// The next tag from `i` on.
#[inline]
pub fn step(d: &[u8], i: usize) -> Result<Step<'_>, Problem> {
    let lt = find(d, i, b'<');
    let text = &d[i..lt];
    let Some(&c) = d.get(lt + 1) else { return Ok(Step::More) };
    if c == b'!' {
        let r = &d[lt + 2..];
        if r.starts_with(b"--") {
            return Ok(match seek(d, lt + 4, b"-->") {
                Some(e) => Step::Skip(text, e + 3),
                None => Step::More,
            });
        }
        if r.starts_with(b"[CDATA[") {
            return Ok(match seek(d, lt + 9, b"]]>") {
                Some(e) => Step::Verbatim(text, &d[lt + 9..e], e + 3),
                None => Step::More,
            });
        }
        return if r.len() < 7 { Ok(Step::More) } else { Err(Problem::Damaged("document_type")) };
    }
    if c == b'?' {
        return Ok(match seek(d, lt + 2, b"?>") {
            Some(e) => Step::Skip(text, e + 2),
            None => Step::More,
        });
    }
    let close = c == b'/';
    let s = lt + 1 + close as usize;
    let mut k = s;
    let mut colon = usize::MAX;
    while k < d.len() && !matches!(d[k], b' ' | b'>' | b'/' | b'\n' | b'\r' | b'\t') {
        if d[k] == b':' && colon == usize::MAX {
            colon = k;
        }
        k += 1;
    }
    let name_end = k;
    loop {
        match d.get(k) {
            None => return Ok(Step::More),
            Some(b'>') => break,
            Some(&q @ (b'"' | b'\'')) => k = find(d, k + 1, q) + 1,
            Some(b'<') => return Err(Problem::Damaged("markup")),
            _ => k += 1,
        }
    }
    let empty = k > name_end && d[k - 1] == b'/';
    let (prefix, name) = if colon < name_end { (&d[s..colon], &d[colon + 1..name_end]) } else { (&d[s..s], &d[s..name_end]) };
    let rest = &d[name_end..if empty { k - 1 } else { k }];
    Ok(Step::Tag(text, Tag { prefix, name, rest, open: !close, close: close || empty }, k + 1))
}

fn seek(d: &[u8], mut i: usize, what: &[u8]) -> Option<usize> {
    loop {
        i = find(d, i, what[0]);
        if i + what.len() > d.len() {
            return None;
        }
        if d[i..].starts_with(what) {
            return Some(i);
        }
        i += 1;
    }
}

/// What a reader of small parts implements.
pub trait Reader {
    fn tag(&mut self, t: Tag) -> Result<Flow, Problem>;
    /// Raw text between two tags; `verbatim` text has no entities.
    fn text(&mut self, _raw: &[u8], _verbatim: bool) {}
}

/// Walks through a part and calls the reader for every tag. For everything but the cells.
pub struct Walk<'r, R: Reader> {
    pub to: &'r mut R,
    begun: bool,
    depth: i32,
}
impl<'r, R: Reader> Walk<'r, R> {
    pub fn new(to: &'r mut R) -> Self {
        Walk { to, begun: false, depth: 0 }
    }
}
impl<R: Reader> Sink for Walk<'_, R> {
    fn take(&mut self, d: &[u8], last: bool) -> Result<Flow, Problem> {
        let mut i = 0;
        if !self.begun {
            i = start(d)?;
            self.begun = true;
        }
        loop {
            let (text, verbatim, next) = match step(d, i)? {
                Step::More => break,
                Step::Skip(t, n) => (t, None, n),
                Step::Verbatim(t, v, n) => (t, Some(v), n),
                Step::Tag(t, tag, n) => {
                    if !t.is_empty() {
                        self.to.text(t, false);
                    }
                    self.depth += tag.open as i32 - tag.close as i32;
                    if self.depth < 0 {
                        return Err(Problem::Damaged("markup"));
                    }
                    match self.to.tag(tag)? {
                        Flow::Enough => return Ok(Flow::Enough),
                        Flow::Used(_) => {}
                    }
                    i = n;
                    continue;
                }
            };
            if !text.is_empty() {
                self.to.text(text, false);
            }
            if let Some(v) = verbatim {
                self.to.text(v, true);
            }
            i = next;
        }
        if last && (self.depth != 0 || !d[i..].iter().all(|c| c.is_ascii_whitespace() || *c == 0)) {
            return Err(Problem::Damaged("markup"));
        }
        Ok(Flow::Used(i))
    }
}

/// Skips the byte order mark. Text in UTF-16 is allowed by the standard but no program is known that writes it.
pub fn start(d: &[u8]) -> Result<usize, Problem> {
    match d {
        [0xEF, 0xBB, 0xBF, ..] => Ok(3),
        [0xFF, 0xFE, ..] | [0xFE, 0xFF, ..] | [b'<', 0, ..] | [0, b'<', ..] => Err(Problem::Damaged("text_coding")),
        _ => Ok(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn entities() {
        let mut o = Vec::new();
        plain(b"a&lt;b&amp;&quot;&#65;&#x42;&bad;&", &mut o);
        assert_eq!(o, b"a<b&\"AB&bad;&");
    }
    #[test]
    fn tags() {
        let Ok(Step::Tag(t, tag, n)) = step(b"xy<x:c r='A>1' s=\"3\" />", 0) else { panic!() };
        assert_eq!((t, tag.prefix, tag.name, n), (&b"xy"[..], &b"x"[..], &b"c"[..], 23));
        assert_eq!(tag.get(b"r"), Some(&b"A>1"[..]));
        assert!(tag.open && tag.close);
        assert!(matches!(step(b"<a b='", 0), Ok(Step::More)));
        assert!(step(b"<!DOCTYPE x>", 0).is_err());
    }
}
