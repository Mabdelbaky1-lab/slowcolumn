//! Where the bytes come from, and what can go wrong.
//! The engine never opens a file itself: the caller gives it a window on the bytes, and it asks for small pieces.

/// Everything that stops the reading. Each has a fixed code, so that pages in every language can explain it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Problem {
    /// Not a zip container and not an old Office container.
    NotAWorkbook,
    /// An Office container that holds an encrypted package: the file has a password.
    Password,
    /// The old binary format from before 2007.
    OldXls,
    /// A zip container without a workbook, or with another kind of document.
    OtherDocument,
    /// A binary workbook. Its sizes can be read, its formulas not yet.
    BinaryWorkbook,
    /// The end of the file is missing.
    CutOff,
    /// The file breaks its own rules at this place.
    Damaged(&'static str),
    /// More than the engine takes on. Protects the browser, for example against zip bombs.
    TooBig(&'static str),
    /// The person pressed Stop.
    Stopped,
    /// The caller could not deliver the bytes.
    Read,
}

impl Problem {
    pub fn code(&self) -> &'static str {
        match self {
            Problem::NotAWorkbook => "not_a_workbook",
            Problem::Password => "password",
            Problem::OldXls => "old_xls",
            Problem::OtherDocument => "other_document",
            Problem::BinaryWorkbook => "binary_workbook",
            Problem::CutOff => "cut_off",
            Problem::Damaged(_) => "damaged",
            Problem::TooBig(_) => "too_big",
            Problem::Stopped => "stopped",
            Problem::Read => "read_failed",
        }
    }
    /// Where it happened: a fixed word, never text out of the file.
    pub fn place(&self) -> &'static str {
        match self {
            Problem::Damaged(p) | Problem::TooBig(p) => p,
            _ => "",
        }
    }
}

/// A window on the bytes of the file.
pub trait Source {
    fn size(&self) -> u64;
    /// Fills `out` completely with the bytes from `at` on, or fails.
    fn read_at(&mut self, at: u64, out: &mut [u8]) -> Result<(), Problem>;
    /// Called now and then with the part of the work that is done, from 0 to 1. It never goes back. `false` stops the engine.
    fn go_on(&mut self, _part: f64) -> bool {
        true
    }
}

/// Bytes that are already in memory: for tests and small files.
pub struct Bytes<'a>(pub &'a [u8]);

impl Source for Bytes<'_> {
    fn size(&self) -> u64 {
        self.0.len() as u64
    }
    fn read_at(&mut self, at: u64, out: &mut [u8]) -> Result<(), Problem> {
        let from = usize::try_from(at).map_err(|_| Problem::CutOff)?;
        let to = from.checked_add(out.len()).ok_or(Problem::CutOff)?;
        out.copy_from_slice(self.0.get(from..to).ok_or(Problem::CutOff)?);
        Ok(())
    }
}
