//! The words themselves, for the terminal. The page has the same table inside.

use crate::Line;
use engine_core::answer::Answer;
use engine_core::report::Show;
use std::collections::HashMap;

const TABLE: &str = include_str!("../../../texts.csv");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    English,
    Arabic,
}
pub struct Texts {
    all: HashMap<String, String>,
}
impl Texts {
    pub fn new(lang: Lang) -> Texts {
        let place = if lang == Lang::Arabic { 2 } else { 1 };
        Texts { all: rows(TABLE).skip(1).map(|mut r| (std::mem::take(&mut r[0]), std::mem::take(&mut r[place]))).collect() }
    }
    /// STAND-IN until package 2: the sentence with its holes still open. Nobody may show it.
    pub fn line(&self, l: &Line, _: &Answer, _: Show) -> String {
        self.all[l.key].clone()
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
    }
}
