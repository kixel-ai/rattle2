//! A small library written by hand, for what borrows in ways that no proven crate does yet. `lent.json` is its `Api`, as the
//! collector would have it.

use std::cell::Cell;

/// Bytes that others borrow.
pub struct Page(Vec<u8>);

/// It is `Copy` and borrows, so a call takes a copy out of its handle, which still has the loan.
#[derive(Clone, Copy)]
pub struct Word<'a>(&'a [u8]);

/// It isn't `Copy`, so a call that takes it ends its handle's loan.
pub struct Tail<'a>(&'a [u8]);

/// It isn't `Sync`, so one call at a time uses it, though its page may be lent to many.
pub struct Tally {
    count: Cell<u32>,
    page: Page,
}

/// C only has a handle of it, as it has padding, and a call takes a copy.
#[derive(Clone, Copy)]
pub struct Mark(u32, bool);

/// It borrows a list of what C has handles of.
pub struct Marks<'a>(&'a [Mark]);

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

    pub fn bytes(&self) -> &[u8] {
        &self.0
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

impl Tally {
    pub fn new(page: Page) -> Self {
        let count = Cell::new(0);
        Self { count, page }
    }

    /// Counts the call after it called `then`, which no other call of this may overlap.
    pub fn add(&self, then: &mut dyn FnMut()) -> u32 {
        let before = self.count.get();
        then();
        self.count.set(before + 1);
        before + 1
    }

    pub fn page(&self) -> &Page {
        &self.page
    }

    /// The page, with nothing in it.
    pub fn renewed(&mut self) -> &Page {
        self.page.0.clear();
        &self.page
    }
}

impl Mark {
    pub fn new(number: u32) -> Self {
        Self(number, number == 0)
    }
}

impl<'a> Marks<'a> {
    pub fn of(marks: &'a [Mark]) -> Self {
        Self(marks)
    }

    pub fn sum(&self) -> u32 {
        self.0.iter().map(|it| it.0 + u32::from(it.1)).sum()
    }
}

/// Reads the word's bytes after it called `then`, which may free every handle that C has.
pub fn sum_after(word: Word<'_>, then: &mut dyn FnMut()) -> u64 {
    then();
    word.0.iter().map(|it| u64::from(*it)).sum()
}
