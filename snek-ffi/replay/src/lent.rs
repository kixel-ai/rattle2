//! A small library written by hand, for what borrows in ways that no proven crate does yet. `lent.json` is its `Api`, as the
//! collector would have it.

use std::cell::Cell;

/// Bytes that others borrow.
pub struct Page(Vec<u8>);

/// It borrows from a page, and a call that takes it ends its handle's loan.
#[derive(Clone)]
pub struct Tail<'a>(&'a [u8]);

/// It isn't `Sync`, so one call at a time uses it, though its page may be lent to many.
pub struct Tally {
    count: Cell<u32>,
    page: Page,
}

/// It has padding, and crosses by value.
#[derive(Clone, Copy)]
pub struct Mark(u32, bool);

/// It borrows a list.
pub struct Marks<'a>(&'a [Mark]);

impl Page {
    pub fn new(bytes: &[u8]) -> Self {
        Self(bytes.to_vec())
    }

    /// An `Option` of what borrows. The glue has a local with the name of the parameter.
    pub fn tail(&self, own: u32) -> Option<Tail<'_>> {
        Some(Tail(self.0.get(own as usize..)?))
    }

    pub fn bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn push(&mut self, byte: u8) {
        self.0.push(byte);
    }
}

impl Tail<'_> {
    pub fn rest(&self) -> &[u8] {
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

/// Reads the tail's bytes after it called `a0`, which may free every handle that C has. The glue has the tail in a local of that
/// name.
pub fn sum_after(tail: Tail<'_>, a0: &mut dyn FnMut()) -> u64 {
    a0();
    tail.0.iter().map(|it| u64::from(*it)).sum()
}
