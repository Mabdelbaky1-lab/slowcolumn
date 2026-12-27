//! What does this workbook cost? The engine reads the file piece by piece and answers from the file alone.
//! It has no dependencies and no unsafe code, and it is built without the standard library: it has no way to open a file or a connection.
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]
extern crate alloc;

pub mod answer;
pub mod better;
pub mod book;
pub mod count;
pub mod crc;
pub mod formula;
pub mod groups;
pub mod inflate;
pub mod look;
pub mod plan;
pub mod recalc;
pub mod report;
pub mod rows;
pub mod rules;
pub mod sheet;
pub mod source;
pub mod table;
pub mod xml;
pub mod zip;
