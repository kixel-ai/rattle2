//! Why no language gets what `rattle/boundary` lists as refused, as no crate of ours needs it. The refusal names each, and the rest of
//! the crate is the example that every language replays.

/// Each export that has no C form, and what the refusal says of it.
pub const REFUSED: [(&str, &str); 26] = [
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
    // What only rustc checks of a caller.
    ("boundary::direct::advance", "no rule for `&mut u8` in C"),
    ("boundary::direct::checksum", "no rule for `&[u8; 16]` in C"),
    (
        "boundary::direct::clipped",
        "C has no `core::ops::Range<u32>`",
    ),
    (
        "boundary::direct::first_nonzero",
        "C has no `core::num::NonZero<u32>`",
    ),
    ("boundary::direct::louder", "no rule for `&mut f32` in C"),
    (
        "boundary::direct::mirrored",
        "no rule for `&mut [i16; 16]` in C",
    ),
    (
        "boundary::direct::negated",
        "C has no `core::num::NonZero<i64>`",
    ),
    (
        "boundary::direct::picked",
        "no rule for `&'a [u8; 16]` in C",
    ),
    ("boundary::direct::reduced", "no rule for `&u32` in C"),
    (
        "boundary::direct::row_mut",
        "no rule for `&'a mut [[i16; 4]; 4]` in C",
    ),
    (
        "boundary::direct::strides_number",
        "type Stride: its field `step`: C has no `core::num::NonZero<u16>`",
    ),
    (
        "boundary::direct::with_step",
        "C has no `core::num::NonZero<u16>`",
    ),
    (
        "boundary::direct::impl-Window::number",
        "type Window: its field `range`: C has no `core::ops::Range<u32>`",
    ),
    (
        "boundary::direct::impl-Window::shift",
        "type Window: its field `range`: C has no `core::ops::Range<u32>`",
    ),
    (
        "boundary::unread::letter_number",
        "C has no optional borrow of a plain value",
    ),
];
