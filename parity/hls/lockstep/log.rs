//! Says what the port agreed on. A module of moq-hls's `export`.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt::{Debug, Write as _};
use std::fs::OpenOptions;
use std::io::Write as _;

fn thread() -> String {
    let thread = std::thread::current();
    thread.name().unwrap_or("another thread").to_string()
}

/// Adds a line for `just hls-export-tests` to sum up, with the test that it is of.
pub(crate) fn note(what: &str, count: u64, end: &str) {
    let mut line = String::new();
    writeln!(line, "{what}\t{count}\t{end}\t{}", thread()).expect("text");
    write(&line);
}

fn write(line: &str) {
    // Cargo runs a test in the folder of its crate.
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("../../../lockstep.tsv");
    file.expect("a file")
        .write_all(line.as_bytes())
        .expect("room for a line");
}

/// A panic in a task of the export may be taken for a track that failed, so the log has it too.
#[track_caller]
pub(crate) fn same<T: PartialEq + Debug>(what: &str, real: &T, port: &T) {
    if real != port {
        note(what, 0, "DIFFERENT");
        panic!("{what} differs\nmoq-hls: {real:#?}\nthe port: {port:#?}");
    }
}

#[track_caller]
pub(crate) fn same_text(what: &str, real: &str, port: &[u8]) {
    same(what, &real, &std::str::from_utf8(port).expect("text"));
}

/// What a thread counted, which is a line for each once it ends.
struct Tally {
    thread: String,
    counts: BTreeMap<(&'static str, &'static str), u64>,
}

thread_local! {
    static TALLY: RefCell<Tally> = RefCell::new(Tally {
        thread: thread(),
        counts: BTreeMap::new(),
    });
}

impl Drop for Tally {
    fn drop(&mut self) {
        let mut lines = String::new();
        for ((what, end), count) in &self.counts {
            writeln!(lines, "{what}\t{count}\t{end}\t{}", self.thread).expect("text");
        }
        write(&lines);
    }
}

/// As `note`, for what is asked too often to have a line each.
pub(crate) fn count(what: &'static str, end: &'static str) {
    TALLY.with_borrow_mut(|it| *it.counts.entry((what, end)).or_default() += 1);
}
