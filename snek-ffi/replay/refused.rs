//! Why no language gets what `rattle/boundary` lists as refused, as no crate of ours needs it. The refusal names each, and the rest of
//! the crate is the example that every language replays.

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
