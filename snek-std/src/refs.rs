//! Borrows that the other side holds between calls, each one C value, [`Ref`], which every use checks against the one value that
//! lent it. A use holds that value's node shared while it runs, and checks its state, so a borrow whose lender changed through
//! `&mut`, moved out, or dropped fails with [`Status::Outlived`] before the call reads it. A use through a `&mut` loan enters it,
//! and a direct use of the lender, which ends the loan, fails while one is in progress.

use std::ffi::c_void;
use std::ops::{Deref, DerefMut};

use super::lend::{LENT_MUT, Lend, Node, USER, USERS};
use super::{Status, Ticket, address, fail, unnamed};

/// A borrow, as a value with nothing to free. `node` names what lent it: null for a borrow of an owned handle, whose `ptr` is
/// the handle itself, as `<T>_as_ref` makes; or as a [`Lend`] has it, with the state that it lent at as `epoch`. `len` is a
/// `str`'s or a slice's length, 0 for others. A null `ptr` is `None`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ref {
    pub ptr: *const c_void,
    pub len: usize,
    pub node: *const c_void,
    pub epoch: u64,
}

impl Ref {
    pub const NONE: Self = Self {
        ptr: std::ptr::null(),
        len: 0,
        node: std::ptr::null(),
        epoch: 0,
    };

    /// A borrow of an owned handle.
    pub fn owned(handle: *const c_void) -> Self {
        Self {
            ptr: handle,
            ..Self::NONE
        }
    }

    /// A borrow of a value, lent from `lend`. A `&` or a `&mut` becomes the pointer that this takes, and ends with that, so that
    /// `lend` can come from the value's own lender.
    pub fn new<T>(value: *const T, lend: Lend) -> Self {
        Self {
            ptr: value.cast(),
            len: 0,
            node: lend.node.cast(),
            epoch: lend.state,
        }
    }

    pub fn slice<T>(items: *const [T], lend: Lend) -> Self {
        Self {
            ptr: address(items).cast(),
            len: items.len(),
            node: lend.node.cast(),
            epoch: lend.state,
        }
    }

    /// The other side may write through this one.
    pub fn slice_mut<T>(items: *mut [T], lend: Lend) -> Self {
        Self::slice(items.cast_const(), lend)
    }

    pub fn text(text: *const str, lend: Lend) -> Self {
        Self::slice(text as *const [u8], lend)
    }

    /// Text that the caller has, and keeps where it is, or `None` if it isn't UTF-8.
    ///
    /// # Safety
    /// `ptr` points at `len` readable bytes.
    pub unsafe fn view(ptr: *const u8, len: usize) -> Option<Self> {
        let bytes = match len {
            0 => &[],
            // SAFETY: the caller's contract.
            len => unsafe { std::slice::from_raw_parts(ptr, len) },
        };
        let text = std::str::from_utf8(bytes).ok()?;
        Some(Self::text(text, Lend::STATIC))
    }

    pub fn is_none(self) -> bool {
        self.ptr.is_null()
    }

    /// Whether this borrows an owned handle, `ptr`, which a use checks as the handle.
    pub fn is_owned(self) -> bool {
        self.node.is_null()
    }

    /// Hold the value that lent this borrow, for a use of what it leads to: a shared one, or with [`USERS`] the only one of a
    /// `&mut`.
    ///
    /// # Safety
    /// This is a borrow Rust made, not an owned handle's, and no use races the free of the value
    /// that lent it.
    unsafe fn hold(self, users: u64) -> Result<Held, Status> {
        let lend = Lend {
            node: self.node.cast(),
            state: self.epoch,
        };
        let Some(node) = lend.node() else {
            return Ok(Held {
                lend,
                users,
                ticket: None,
            });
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
            true => node.enter(lend.state, users).map_err(unnamed),
            false if node.stands(lend.state) => Ok(()),
            false => Err(Status::Outlived),
        };
        checked.inspect_err(|_| node.release(ticket))?;
        Ok(Held {
            lend,
            users,
            ticket: Some((node, ticket)),
        })
    }

    /// The length and the start of a slice, or an abort if this isn't a borrow of one.
    fn parts<T>(self, what: &str) -> (*const T, usize) {
        if self.is_none() || self.is_owned() {
            fail(what, "a borrow is null, or none that Rust or a view made");
        }
        match self.len {
            // Where a caller's empty one points needs no alignment.
            0 => (std::ptr::NonNull::dangling().as_ptr(), 0),
            len => (self.ptr.cast(), len),
        }
    }
}

/// What one use of a borrow holds, given back as it drops: nothing for a `'static` one.
struct Held {
    lend: Lend,
    users: u64,
    ticket: Option<(&'static Node, Ticket)>,
}

impl Drop for Held {
    fn drop(&mut self) {
        if let Some((node, ticket)) = self.ticket {
            if self.lend.state & LENT_MUT != 0 {
                node.leave(self.users);
            }
            node.release(ticket);
        }
    }
}

/// Hold what lent a borrow until [`release`], for the other side to read what it leads to in place, or with `is_mut` to change what
/// a `&mut` loan leads to, which one holder at a time does. Meanwhile a call that would end the borrow fails.
///
/// # Safety
/// As [`Ref::hold`], of the borrow that has this `node` and `epoch`. The value that lent it isn't freed before the release.
pub unsafe fn hold(
    node: *const c_void,
    epoch: u64,
    is_mut: bool,
    what: &str,
) -> Result<usize, Status> {
    let r = Ref {
        node,
        epoch,
        ..Ref::NONE
    };
    if r.is_owned() || is_mut && node != Lend::STATIC.node.cast() && epoch & LENT_MUT == 0 {
        fail(what, "a borrow that can't be held like this");
    }
    // SAFETY: the caller's contract.
    let held = unsafe { r.hold(if is_mut { USERS } else { USER }) }?;
    let held = std::mem::ManuallyDrop::new(held);
    Ok(held.ticket.map_or(0, |(_, ticket)| ticket.0))
}

/// End a [`hold`], on any thread.
///
/// # Safety
/// `ticket` is what that gave for the same arguments, and it ends once.
pub unsafe fn release(node: *const c_void, epoch: u64, is_mut: bool, ticket: usize) {
    let lend = Lend {
        node: node.cast(),
        state: epoch,
    };
    drop(Held {
        lend,
        users: if is_mut { USERS } else { USER },
        ticket: lend.node().map(|node| (node, Ticket(ticket))),
    });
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
        let held = unsafe { r.hold(USER) }?;
        // SAFETY: held, its lender stands, so the value does.
        let value = unsafe { &*value };
        Ok(Self { held, value })
    }

    /// What a borrow that this call returns, lent from the value, names: the same lender, as a `&T` is `Copy`.
    pub fn lends(&self) -> Lend {
        self.held.lend
    }
}

impl<T> Lent<'_, [T]> {
    /// Borrow a slice for a call.
    ///
    /// # Safety
    /// `r` is a borrow that Rust lent of a `[T]`, or a view of the caller's, whose items stay as they are until the call returns.
    pub unsafe fn slice(r: Ref, what: &str) -> Result<Self, Status> {
        let (ptr, len) = r.parts(what);
        // SAFETY: the caller's contract.
        unsafe { Self::of(r, std::ptr::slice_from_raw_parts(ptr, len)) }
    }
}

impl Lent<'_, str> {
    /// Borrow text for a call, checked to be UTF-8 as it was made, not here.
    ///
    /// # Safety
    /// As [`Lent::slice`], and [`Ref::view`] made a view, which checked it.
    pub unsafe fn text(r: Ref, what: &str) -> Result<Self, Status> {
        let (ptr, len) = r.parts::<u8>(what);
        // SAFETY: the caller's contract. A `str` is laid out as its bytes.
        unsafe { Self::of(r, std::ptr::slice_from_raw_parts(ptr, len) as *const str) }
    }
}

impl<T: ?Sized> Deref for Lent<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.value
    }
}

/// A call's exclusive borrow of a slice that a `&mut` loan or a view of the caller's leads to.
pub struct LentMut<'a, T> {
    held: Held,
    value: &'a mut [T],
}

impl<T> LentMut<'_, T> {
    /// # Safety
    /// As [`Lent::slice`], and it was lent as a `&mut`, or nothing else uses the caller's items until the call returns.
    pub unsafe fn slice(r: Ref, what: &str) -> Result<Self, Status> {
        let (ptr, len) = r.parts::<T>(what);
        if r.node != Lend::STATIC.node.cast() && r.epoch & LENT_MUT == 0 {
            fail(what, "a shared borrow is used as a `&mut`");
        }
        // SAFETY: the caller's contract.
        let held = unsafe { r.hold(USERS) }?;
        // SAFETY: held, its lender stands, and no other use of the loan runs.
        let value = unsafe { std::slice::from_raw_parts_mut(ptr.cast_mut(), len) };
        Ok(Self { held, value })
    }

    /// What a borrow that this call returns, lent from the slice, names.
    pub fn lends(&self) -> Lend {
        self.held.lend
    }
}

impl<T> Deref for LentMut<'_, T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        self.value
    }
}

impl<T> DerefMut for LentMut<'_, T> {
    fn deref_mut(&mut self) -> &mut [T] {
        self.value
    }
}
