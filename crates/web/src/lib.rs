//! The engine for a browser worker. The page gives the bytes of the file when the engine asks for them, and gets one text back: the answer as JSON.
//! Nothing else goes in or out. The two functions under `extern` are all that the engine can call, and neither of them can send anything.
extern crate alloc;

mod watched;

/// Did the browser refuse more memory? Then the page can say so, instead of "something went wrong".
static FULL: AtomicBool = AtomicBool::new(false);

use alloc::{string::String, vec::Vec};
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, Ordering};
use engine_core::answer::{analyse, Options};
use engine_core::book::Version;
use engine_core::report::{json, problem, Show};
use engine_core::source::{Problem, Source};
use engine_core::table::{Tables, PRICES};

#[link(wasm_import_module = "page")]
extern "C" {
    /// Fills `bytes` bytes at `to` with the bytes of the file from `at` on. 0: done.
    fn file_bytes(at: f64, to: *mut u8, bytes: usize) -> u32;
    /// So much of the work is done, from 0 to 1. The page gives back 0 to stop.
    fn go_on(part: f64) -> u32;
}

/// What stays in memory between two calls. A worker is one thread, so nobody else can look at it.
struct Room(UnsafeCell<(Vec<u8>, String)>);
unsafe impl Sync for Room {}
static ROOM: Room = Room(UnsafeCell::new((Vec::new(), String::new())));

struct Page(u64);
impl Source for Page {
    fn size(&self) -> u64 {
        self.0
    }
    fn read_at(&mut self, at: u64, out: &mut [u8]) -> Result<(), Problem> {
        if at.checked_add(out.len() as u64).is_none_or(|x| x > self.0) {
            return Err(Problem::CutOff);
        }
        // SAFETY: the page writes exactly `out.len()` bytes to `out`, which stays borrowed until the call returns.
        match unsafe { file_bytes(at as f64, out.as_mut_ptr(), out.len()) } {
            0 => Ok(()),
            _ => Err(Problem::Read),
        }
    }
    fn go_on(&mut self, part: f64) -> bool {
        // SAFETY: only a number goes over.
        unsafe { go_on(part) != 0 }
    }
}

/// Room for another table of prices. The page writes the text there before it asks. 0 bytes: the table that is built in.
#[no_mangle]
pub extern "C" fn prices(bytes: u32) -> *mut u8 {
    // SAFETY: one thread, and no other function of this module is running.
    let room = unsafe { &mut *ROOM.0.get() };
    room.0 = alloc::vec![0; bytes as usize];
    room.0.as_mut_ptr()
}

/// The question. `size`: bytes of the file. `show`: 0 numbers only, 1 names, 2 formulas. `cores`: of this computer.
/// `program`: 0 the one that saved the file, 1 not known, 2 an old one, 3 the newest one, else its build number.
/// Gives back 0 for an answer, 1 when the file cannot be read, 2 when the table of prices is wrong. The text stands at `answer`.
#[no_mangle]
pub extern "C" fn ask(size: f64, show: u32, cores: u32, program: u32) -> u32 {
    // SAFETY: as above.
    let room = unsafe { &mut *ROOM.0.get() };
    let own = core::mem::take(&mut room.0);
    room.1 = String::new();
    let table = if own.is_empty() { Some(PRICES) } else { core::str::from_utf8(&own).ok() };
    let Some(tables) = table.and_then(|t| Tables::new(t).ok()) else { return 2 };
    let show = [Show::Bare, Show::Names, Show::Formulas][show.min(2) as usize];
    let program = match program {
        0 => None,
        1 => Some(Version::NotKnown),
        2 => Some(Version::Old),
        3 => Some(Version::Build(u32::MAX)),
        4 => Some(Version::Mac),
        n => Some(Version::Build(n)),
    };
    let ask = |program| analyse(&mut Page(size as u64), &tables, &Options { cores: cores.max(1), headings: show >= Show::Names, program, unproven: cfg!(feature = "proofs") });
    let (text, code) = match ask(program) {
        Ok(a) => {
            // A file of an old program: is it slow in a new one too?
            let newer = if engine_say::needs_a_second_look(&a, program.is_some()) { ask(Some(Version::Build(u32::MAX))).ok() } else { None };
            let talk = engine_say::talk(&a, &tables, newer.as_ref());
            (json(&a, &tables, show, &|j| engine_say::write(&talk, &a, j)), 0)
        }
        Err(p) => (problem(p), 1),
    };
    room.1 = text;
    code
}

/// Where the answer stands: UTF-8, `answer_bytes` long.
#[no_mangle]
pub extern "C" fn answer() -> *const u8 {
    // SAFETY: as above.
    unsafe { &*ROOM.0.get() }.1.as_ptr()
}
#[no_mangle]
pub extern "C" fn answer_bytes() -> u32 {
    // SAFETY: as above.
    unsafe { &*ROOM.0.get() }.1.len() as u32
}
/// After a stop in the middle: 1 when the browser had no more memory to give.
#[no_mangle]
pub extern "C" fn memory_is_full() -> u32 {
    FULL.load(Ordering::Relaxed) as u32
}
