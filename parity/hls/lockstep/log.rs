//! Says what the port agreed on. A module of moq-hls's `export`.

use std::fmt::{Debug, Write as _};
use std::fs::OpenOptions;
use std::io::Write as _;

/// Adds a line for `just hls-export-tests` to sum up, with the test that it is of.
pub(crate) fn note(what: &str, count: u64, end: &str) {
    let thread = std::thread::current();
    let mut line = String::new();
    writeln!(
        line,
        "{what}\t{count}\t{end}\t{}",
        thread.name().unwrap_or("another thread")
    )
    .expect("text");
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
