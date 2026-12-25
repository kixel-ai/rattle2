//! What `rattle/boundary` exports that no language gets, as no crate of ours needs it. The refusal names each, and the rest of the
//! crate is the example that every language replays.

use snek_ffi::{Library, read_without};
use std::path::Path;

/// Each export that has no C form, and what the refusal says of it.
pub const REFUSED: [(&str, &str); 11] = [
    (
        "boundary::owned::impl-Loan::new",
        "type Loan: it isn't `Send`",
    ),
    (
        "boundary::owned::impl-Loan::notes",
        "type Loan: it isn't `Send`",
    ),
    (
        "boundary::owned::impl-Shared::new",
        "type Shared: it isn't `Send`",
    ),
    (
        "boundary::owned::impl-Shared::again",
        "type Shared: it isn't `Send`",
    ),
    (
        "boundary::owned::impl-Shared::add",
        "type Shared: it isn't `Send`",
    ),
    ("boundary::aliases::longest", "its result borrows from both"),
    ("boundary::owned::longer", "its result borrows from both"),
    ("boundary::crossing::part", "its result borrows from both"),
    (
        "boundary::values::impl-Shelf::note",
        "it borrows Journal as a `&mut`",
    ),
    (
        "boundary::crossing::after_mut",
        "it borrows Vec_Acked as a `&mut`",
    ),
    (
        "boundary::values::last_mut",
        "it borrows a plain value as a `&mut`",
    ),
];

/// This has a C form, but only counts what a `Loan` dropped.
const UNUSED: &str = "boundary::owned::returned";

/// Each export that no language gets.
pub fn left_out() -> impl Iterator<Item = &'static str> {
    REFUSED.iter().map(|it| it.0).chain([UNUSED])
}

/// `rattle/boundary`, which `folder` is, without all of those but `put_back`.
pub fn boundary(folder: &Path, put_back: Option<&str>) -> Result<Library, String> {
    let left_out: Vec<&str> = left_out().filter(|it| Some(*it) != put_back).collect();
    read_without(folder, &left_out)
}
