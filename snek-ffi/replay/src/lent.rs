//! A small library written by hand, for what borrows in ways that no proven crate does yet. `lent.json` is its `Api`, as the
//! collector would have it.

/// Bytes that others borrow.
pub struct Page(Vec<u8>);

/// It is `Copy` and borrows, so a call takes a copy out of its handle, which still has the loan.
#[derive(Clone, Copy)]
pub struct Word<'a>(&'a [u8]);

/// It isn't `Copy`, so a call that takes it ends its handle's loan.
pub struct Tail<'a>(&'a [u8]);

impl Page {
    pub fn new(bytes: &[u8]) -> Self {
        Self(bytes.to_vec())
    }

    /// An `Option` of what borrows.
    pub fn word(&self, from: u32) -> Option<Word<'_>> {
        Some(Word(self.0.get(from as usize..)?))
    }

    pub fn tail(&self, from: u32) -> Option<Tail<'_>> {
        Some(Tail(self.0.get(from as usize..)?))
    }

    pub fn push(&mut self, byte: u8) {
        self.0.push(byte);
    }
}

impl<'a> Word<'a> {
    pub fn bytes(&self) -> &[u8] {
        self.0
    }
}

impl<'a> Tail<'a> {
    pub fn rest(&self) -> &[u8] {
        self.0
    }

    /// What it returns outlives the handle that it takes.
    pub fn finish(self) -> &'a [u8] {
        self.0
    }
}

/// Reads the word's bytes after it called `then`, which may free every handle that C has.
pub fn sum_after(word: Word<'_>, then: &mut dyn FnMut()) -> u64 {
    then();
    word.0.iter().map(|it| u64::from(*it)).sum()
}
