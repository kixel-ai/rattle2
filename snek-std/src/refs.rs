//! Borrows C holds between calls, each one C value, [`Ref`], which every use checks against the one value that lent it. A use
//! holds that value's node shared while it runs, and checks its state, so a borrow whose lender changed through `&mut`, moved
//! out, or dropped fails with [`Status::Outlived`] before the call reads it. A use through a `&mut` loan enters it, and a direct
//! use of the lender, which ends the loan, fails while one is in progress.

use std::ffi::c_void;
use std::ops::Deref;

use super::lend::{LENT_MUT, Lend, Node};
use super::{Status, Ticket, unnamed};

/// [`Ref::epoch_and_kind`] of an owned handle's borrow that is a `&mut T`, as `<T>_as_mut`
/// makes: one without it, as `<T>_as_ref` makes, is a `&T`, which no `&mut` use takes.
pub const OWNED_MUT: u64 = 1;

/// `snek_ref`: a borrow C holds, as a value with nothing to free. `node` names what lent it: null for a borrow of an owned
/// handle, whose `ptr` is the handle itself, as `<T>_as_ref` makes, and whose `epoch_and_kind` is [`OWNED_MUT`] for a
/// `&mut T`, as `<T>_as_mut` makes, else 0; or as a [`Lend`] has it, with the state that it lent at as `epoch_and_kind`. `len`
/// is a `str`'s or a slice's length, 0 for others.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ref {
    pub ptr: *const c_void,
    pub len: usize,
    pub node: *const c_void,
    pub epoch_and_kind: u64,
}

// As `snek/std.h` lays out `snek_ref`, whose epoch is 64 bits on every target, aligned as C aligns
// a `uint64_t` there: to 4 on i686.
const _: () = assert!(
    std::mem::offset_of!(Ref, epoch_and_kind)
        == (3 * size_of::<usize>()).next_multiple_of(align_of::<u64>())
);

/// `snek_bytes_ref`: a borrowed byte slice.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BytesRef {
    pub raw: Ref,
}

/// `snek_str_ref`: a [`Ref`] of a `str`, whose bytes are UTF-8. Only `<prefix>_str_as_ref`,
/// which checks them once, and a `_ref` function returning a `&str` make one, so C's types
/// keep a `&[u8]` borrow from passing as a `&str`, and a use checks no bytes again.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StrRef {
    pub bytes: BytesRef,
}

impl Ref {
    /// `None` of an `Option<&T>` a `_ref` function returns: a null `ptr`, which no use takes.
    pub fn none() -> Self {
        Self {
            ptr: std::ptr::null(),
            len: 0,
            node: std::ptr::null(),
            epoch_and_kind: 0,
        }
    }

    /// A borrow of `ptr`, `len` long, lent from `lend`. Its referent is `Sync`.
    pub fn new(ptr: *const c_void, len: usize, lend: Lend) -> Self {
        Self {
            ptr,
            len,
            node: lend.node.cast(),
            epoch_and_kind: lend.state,
        }
    }

    /// Whether this borrows an owned handle, `ptr`, which a use checks as the handle.
    pub fn is_owned(self) -> bool {
        self.node.is_null()
    }

    /// Whether this borrows an owned handle as `&mut T`, as `<T>_as_mut` makes.
    pub fn is_owned_mut(self) -> bool {
        self.is_owned() && self.epoch_and_kind & OWNED_MUT != 0
    }

    /// Hold the value that lent this borrow, for a shared use of what it leads to.
    ///
    /// # Safety
    /// This is a borrow Rust made, not an owned handle's, and no use races the free of the value
    /// that lent it.
    pub unsafe fn hold(self) -> Result<Held, Status> {
        let lend = Lend {
            node: self.node.cast(),
            state: self.epoch_and_kind,
        };
        let Some(node) = lend.node() else {
            return Ok(Held { lend, ticket: None });
        };
        // A use after the value's free fails here, before it takes the lock of the next one.
        if !node.stands(lend.state) {
            return Err(Status::Outlived);
        }
        // One moved out meanwhile is gone, as its state says once it is checked.
        let ticket = node.acquire().map_err(|status| match status {
            Status::Moved => Status::Outlived,
            status => status,
        })?;
        let checked = match lend.state & LENT_MUT != 0 {
            true => node.enter(lend.state).map_err(unnamed),
            false if node.stands(lend.state) => Ok(()),
            false => Err(Status::Outlived),
        };
        checked.inspect_err(|_| node.release(ticket))?;
        Ok(Held {
            lend,
            ticket: Some((node, ticket)),
        })
    }
}

/// What one use of a borrow holds, given back as it drops: nothing for a `'static` one.
pub struct Held {
    lend: Lend,
    ticket: Option<(&'static Node, Ticket)>,
}

impl Drop for Held {
    fn drop(&mut self) {
        if let Some((node, ticket)) = self.ticket {
            if self.lend.state & LENT_MUT != 0 {
                node.leave();
            }
            node.release(ticket);
        }
    }
}

/// A call's shared borrow of what a [`Ref`] that Rust lent leads to.
pub struct Lent<'a, T: ?Sized> {
    held: Held,
    value: &'a T,
}

impl<'a, T: ?Sized> Lent<'a, T> {
    /// # Safety
    /// As for [`Ref::hold`], and `value` is where `r` leads, a `T` that any thread may share.
    pub(super) unsafe fn of(r: Ref, value: *const T) -> Result<Self, Status> {
        // SAFETY: the caller's contract.
        let held = unsafe { r.hold() }?;
        // SAFETY: held, its lender stands, so the value does.
        let value = unsafe { &*value };
        Ok(Self { held, value })
    }

    /// A part of the value, or the same as another type.
    pub(super) fn map<U: ?Sized>(self, part: impl FnOnce(&'a T) -> &'a U) -> Lent<'a, U> {
        Lent {
            value: part(self.value),
            held: self.held,
        }
    }

    /// What a borrow that this call returns, lent from the value, names: the same lender, as a `&T` is `Copy`.
    pub fn lends(&self) -> Lend {
        self.held.lend
    }
}

impl<T: ?Sized> Deref for Lent<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.value
    }
}
