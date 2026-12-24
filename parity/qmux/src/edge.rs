//! What the port exports, for its scripts as Rust.

pub(crate) use port::*;

thread_local! {
    /// Each answer of a script, while someone wants them.
    pub(crate) static LOG: std::cell::RefCell<Option<Vec<u64>>> = const { std::cell::RefCell::new(None) };
}

pub(crate) fn log(word: u64) {
    LOG.with_borrow_mut(|log| {
        if let Some(log) = log {
            log.push(word);
        }
    });
}
