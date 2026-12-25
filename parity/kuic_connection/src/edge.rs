//! What the port exports, for its scripts as Rust.

pub(crate) use port::*;

/// Each answer of a script, and from where on they are of what.
#[derive(Default)]
pub(crate) struct Log {
    pub(crate) words: Vec<u64>,
    pub(crate) marks: Vec<(usize, &'static str)>,
}

thread_local! {
    /// While someone wants them.
    pub(crate) static LOG: std::cell::RefCell<Option<Log>> = const { std::cell::RefCell::new(None) };
}

fn with_log(note: impl FnOnce(&mut Log)) {
    LOG.with_borrow_mut(|log| {
        if let Some(log) = log {
            note(log);
        }
    });
}

pub(crate) fn log(word: u64) {
    with_log(|log| log.words.push(word));
}

pub(crate) fn mark(name: &'static str) {
    with_log(|log| log.marks.push((log.words.len(), name)));
}
