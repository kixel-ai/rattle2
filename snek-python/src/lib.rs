//! The runtime that the CPython extension of every crate shares: the classes that hold Rust's values and borrows, and Python's own
//! numbers as Rust takes and gives them. It isn't an API for code of your own: only what `snek ffi --lang python` writes calls it.
//!
//! The extension calls safe Rust directly, with no C ABI between, and only through CPython's stable ABI: the feature `abi3` is for
//! each CPython with a GIL from 3.11 on, and `abi3t` for each from 3.15 on, also those without a GIL. Nothing here is proven.
//!
//! **What a thread may hold.** A thread is *attached* while it may touch Python's objects, for which it has the GIL if there is
//! one. All here runs attached but for the closure of [`detached`]. While attached, this only allocates and frees, and takes the
//! locks of the allocator and of `snek-std`'s pools for that. No thread runs anything but an allocation while it holds one of
//! those, so none ever waits for the GIL meanwhile. A check of a borrow fails rather than waits. What runs a crate's own code,
//! which may wait, is a call, which is the generated code's to detach for, and a drop, for which this detaches itself unless
//! [`Handle::IS_LEAF`] says that it only frees memory.
//!
//! # Safety
//!
//! Each unsafe function needs an attached thread, and objects that stay alive through it, as CPython keeps the arguments of a
//! call. A class is one that this process's module made, and an instance's data is of the type that made it.

#![allow(
    clippy::missing_safety_doc,
    reason = "each unsafe function has one contract, which the crate's documentation states"
)]

#[cfg(all(feature = "abi3", feature = "abi3t"))]
compile_error!("an extension is for one ABI: build `abi3t` with --no-default-features");

mod class;
mod module;
mod plain;
mod take;
mod view;

pub use class::{
    Class, Classes, Fresh, Handle, Spec, borrowed, changing, compared, free, handles, hashed, lent,
    owned, plains, slot, take, value,
};
#[cfg(feature = "abi3t")]
pub use module::Export;
#[cfg(not(feature = "abi3t"))]
pub use module::{Definition, init};
pub use module::{Method, Table, enumeration, exception, executed, rust_error};
pub use plain::{Plain, chosen, index, member};
pub use pyo3_ffi as ffi;
pub use snek_std::{Lend, Lent, LentMut, Loan, Object, Ref, Status, Takes, hash};
pub use take::{arguments, option};
pub use view::{as_mut, copy_bytes, copy_text, len, len_mut, read, sliced, view, view_text, write};

use std::ptr::NonNull;

/// An object that something else keeps alive: an argument, or an item of one.
pub type Obj = *mut ffi::PyObject;

/// A Python exception is set on this thread, for the call to return.
#[derive(Debug)]
pub struct Raised;

pub type Made<T> = Result<T, Raised>;

/// A reference that this owns, given back as it drops.
pub struct Owned(NonNull<ffi::PyObject>);

impl Owned {
    /// What CPython returned as a new reference, or null with an exception set.
    pub unsafe fn new(object: Obj) -> Made<Self> {
        NonNull::new(object).map(Self).ok_or(Raised)
    }

    /// Another reference to an object.
    pub unsafe fn to(object: Obj) -> Self {
        // SAFETY: the caller's contract: the object is alive, so not null.
        unsafe {
            ffi::Py_IncRef(object);
            Self(NonNull::new_unchecked(object))
        }
    }

    pub fn get(&self) -> Obj {
        self.0.as_ptr()
    }

    /// The reference, for CPython to own.
    pub fn give(self) -> Obj {
        let object = self.get();
        std::mem::forget(self);
        object
    }
}

impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: this owns the reference, and only attached code has one of these.
        unsafe { ffi::Py_DecRef(self.get()) }
    }
}

/// What a function returns to CPython.
#[inline(always)]
pub fn called(body: impl FnOnce() -> Made<Owned>) -> Obj {
    body().map_or(std::ptr::null_mut(), Owned::give)
}

/// Run `body` while other threads may run Python. It touches nothing of Python's.
pub unsafe fn detached<T>(body: impl FnOnce() -> T) -> T {
    // SAFETY: the caller's contract: this thread is attached, and `body` doesn't need to be. A panic in it aborts the process at
    // the edge of the C function above.
    unsafe {
        let state = ffi::PyEval_SaveThread();
        let value = body();
        ffi::PyEval_RestoreThread(state);
        value
    }
}

/// Set an exception of the class `kind`.
pub unsafe fn raise(kind: Obj, message: &str) -> Raised {
    // SAFETY: the caller's contract. If the text can't be made, that is the exception.
    unsafe {
        if let Ok(message) = str(message) {
            ffi::PyErr_SetObject(kind, message.get());
        }
    }
    Raised
}

/// The value of a call, or an exception that says which borrow it broke.
#[inline(always)]
pub unsafe fn checked<T>(what: &str, checked: Result<T, Status>) -> Made<T> {
    // SAFETY: the caller's contract.
    checked.map_err(|status| unsafe { refused(what, status) })
}

#[cold]
unsafe fn refused(what: &str, status: Status) -> Raised {
    // Only a value that keeps its lender borrowed has a name.
    let by = match (status.holder(), status) {
        (Some(holder), _) => format!(
            " by what {}() returned: free() that first",
            holder.to_string_lossy()
        ),
        (None, Status::Borrowed | Status::Exclusive) => {
            " by a call of another thread, or by a memoryview: release() that first".into()
        }
        _ => String::new(),
    };
    // SAFETY: the caller's contract.
    unsafe {
        raise(
            module::BORROW_ERROR.object(),
            &format!("{what}(): {}{by}", status.message()),
        )
    }
}

/// Raise the class of an error, with the value that Rust returned as its `error`.
pub unsafe fn fail(class: &Class, error: Made<Owned>) -> Raised {
    let raise = || {
        let error = error?;
        // SAFETY: the caller's contract. `PyErr_SetObject` would take a tuple for the arguments themselves.
        unsafe {
            let arguments = pack([Ok(Owned::to(error.get()))])?;
            let made = Owned::new(ffi::PyObject_CallObject(class.object(), arguments.get()))?;
            if ffi::PyObject_SetAttrString(made.get(), c"error".as_ptr(), error.get()) == 0 {
                ffi::PyErr_SetObject(class.object(), made.get());
            }
        }
        Ok(())
    };
    let _: Made<()> = raise();
    Raised
}

pub unsafe fn none() -> Made<Owned> {
    // SAFETY: the caller's contract; `None` is always alive.
    Ok(unsafe { Owned::to(ffi::Py_None()) })
}

/// Python's own text, which is a copy.
pub unsafe fn str(value: &str) -> Made<Owned> {
    // SAFETY: the caller's contract. A `str` is at most `isize::MAX` bytes.
    unsafe {
        Owned::new(ffi::PyUnicode_FromStringAndSize(
            value.as_ptr().cast(),
            value.len().cast_signed(),
        ))
    }
}

/// A tuple. The first item that fails has it stop.
pub unsafe fn pack(
    values: impl IntoIterator<Item = Made<Owned>, IntoIter: ExactSizeIterator>,
) -> Made<Owned> {
    let values = values.into_iter();
    // SAFETY: the caller's contract. The tuple is this function's own until it returns, and takes each item.
    unsafe {
        let tuple = Owned::new(ffi::PyTuple_New(values.len().cast_signed()))?;
        for (at, it) in (0..).zip(values) {
            if ffi::PyTuple_SetItem(tuple.get(), at, it?.give()) != 0 {
                return Err(Raised);
            }
        }
        Ok(tuple)
    }
}

/// The name of an object's class, for a message.
unsafe fn kind(object: Obj) -> String {
    // SAFETY: the caller's contract.
    unsafe {
        let name = Owned::new(ffi::PyType_GetName(ffi::Py_TYPE(object)));
        let name = name.and_then(|it| take::text(it.get(), "a class's name").map(String::from));
        name.unwrap_or_else(|Raised| {
            ffi::PyErr_Clear();
            "another".into()
        })
    }
}

/// Say that the argument `at` is of another class than it has to be.
#[cold]
pub unsafe fn unexpected(at: &str, expected: &str, object: Obj) -> Raised {
    // SAFETY: the caller's contract.
    unsafe {
        let kind = kind(object);
        raise(
            ffi::PyExc_TypeError,
            &format!("{at} must be {expected}, not {kind}"),
        )
    }
}
