//! Says what the port agreed on. A module of moq-hls's `export`.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt::{Debug, Write as _};
use std::fs::OpenOptions;
use std::io::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread::{available_parallelism, scope};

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

/// Says which broadcast it was, as the output of all threads is mixed.
struct Seed(u64);

impl Drop for Seed {
    fn drop(&mut self) {
        if std::thread::panicking() {
            println!("SEED={} STREAMS=1 has this failure", self.0);
        }
    }
}

/// Runs the random broadcasts from the number `SEED` on, `STREAMS` of them, over all threads that this host has.
pub(crate) fn broadcasts(run: impl Fn(u64) + Sync) {
    let number =
        |name, other| std::env::var(name).map_or(other, |it| it.parse().expect("a number"));
    let next = AtomicU64::new(number("SEED", 0));
    let end = next.load(Ordering::Relaxed) + number("STREAMS", 100);
    let threads = available_parallelism().map_or(1, |it| it.get());
    scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let seed = Seed(next.fetch_add(1, Ordering::Relaxed));
                    if seed.0 >= end {
                        return;
                    }
                    run(seed.0);
                }
            });
        }
    });
}
