//! The runtime that the CPython extension of every crate shares: Python's values as Rust takes and returns them, and the classes
//! that hold Rust's own. It isn't an API for code of your own: only what `snek ffi --lang python` writes calls it.
//!
//! The extension calls safe Rust directly, with no C ABI between, and only through CPython's stable ABI: the feature `abi3` is for
//! each CPython with a GIL from 3.11 on, and `abi3t` for each from 3.15 on, also those without a GIL. Nothing here is proven.
//!
//! **What a thread may hold.** A thread is *attached* while it may touch Python's objects, for which it has the GIL if there is
//! one. All here runs attached but for the closure of [`detached`]. While attached, this only allocates, and takes the locks of
//! the allocator and of `snek-std`'s pools for that. No thread runs anything but an allocation while it holds one of those, so
//! none ever waits for the GIL meanwhile. A check of a borrow fails rather than waits. What runs a crate's own code, which may
//! wait, is a call, which is the generated code's to detach for, and a drop, for which this detaches itself.

//!
//! # Safety
//!
//! Each unsafe function needs an attached thread, and objects that stay alive through it, as CPython keeps the arguments of a
//! call. A class is one that this process's module made or registered, and an instance's data is of the type that made it.

#![allow(
    clippy::missing_safety_doc,
    reason = "each unsafe function has one contract, which the crate's documentation states"
)]

#[cfg(all(feature = "abi3", feature = "abi3t"))]
compile_error!("an extension is for one ABI: build `abi3t` with --no-default-features");

mod class;
mod module;
mod take;
mod view;

pub use class::{Class, close, handle, handles, of, own, plain, plains, value};
#[cfg(feature = "abi3t")]
pub use module::Export;
#[cfg(not(feature = "abi3t"))]
pub use module::{Definition, init};
pub use module::{Method, Table, contract, define, executed, methods};
pub use pyo3_ffi as ffi;
pub use snek_std::{Object, Status, Takes};
pub use take::{
    Bytes, arguments, boolean, bytes, fields, integer, list, nothing, option, text, tuple,
};
pub use view::{Lent, lent, view};

use std::ptr::NonNull;

/// An object that something else keeps alive: an argument, or a field of one.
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
pub unsafe fn checked<T>(what: &str, checked: Result<T, Status>) -> Made<T> {
    // SAFETY: the caller's contract.
    checked.map_err(|status| unsafe { refused(what, status) })
}

#[cold]
unsafe fn refused(what: &str, status: Status) -> Raised {
    // Only a view that a call returned has a name.
    let by = match status.holder() {
        Some(holder) => format!(
            " by what {}() returned: release() that memoryview first",
            holder.to_string_lossy()
        ),
        None => String::new(),
    };
    // SAFETY: the caller's contract.
    unsafe {
        raise(
            module::BORROW_ERROR.object(),
            &format!("{what}(): {}{by}", status.message()),
        )
    }
}

/// Raise the class of an error, with the value that Rust returned.
pub unsafe fn fail(class: &Class, error: Owned) -> Raised {
    // SAFETY: the caller's contract. `PyErr_SetObject` would take a tuple, as records are, for the arguments themselves.
    unsafe {
        let arguments = match pack([error]) {
            Ok(it) => it,
            Err(raised) => return raised,
        };
        let made = Owned::new(ffi::PyObject_CallObject(class.object(), arguments.get()));
        if let Ok(it) = made {
            ffi::PyErr_SetObject(class.object(), it.get());
        }
    }
    Raised
}

// ---- What Rust returns

pub unsafe fn none() -> Made<Owned> {
    // SAFETY: the caller's contract; `None` is always alive.
    Ok(unsafe { Owned::to(ffi::Py_None()) })
}

pub unsafe fn bool(value: bool) -> Made<Owned> {
    // SAFETY: the caller's contract.
    unsafe { Owned::new(ffi::PyBool_FromLong(value.into())) }
}

pub unsafe fn unsigned(value: u64) -> Made<Owned> {
    // SAFETY: the caller's contract.
    unsafe { Owned::new(ffi::PyLong_FromUnsignedLongLong(value)) }
}

pub unsafe fn signed(value: i64) -> Made<Owned> {
    // SAFETY: the caller's contract.
    unsafe { Owned::new(ffi::PyLong_FromLongLong(value)) }
}

pub unsafe fn str(value: &str) -> Made<Owned> {
    // SAFETY: the caller's contract. A `str` is at most `isize::MAX` bytes.
    unsafe {
        Owned::new(ffi::PyUnicode_FromStringAndSize(
            value.as_ptr().cast(),
            value.len().cast_signed(),
        ))
    }
}

pub unsafe fn optional<T>(value: Option<T>, make: impl FnOnce(T) -> Made<Owned>) -> Made<Owned> {
    match value {
        // SAFETY: the caller's contract.
        None => unsafe { none() },
        Some(it) => make(it),
    }
}

pub unsafe fn items<T>(values: Vec<T>, make: impl Fn(T) -> Made<Owned>) -> Made<Owned> {
    // SAFETY: the caller's contract. The list is this function's own until it returns, and `PyList_SetItem` takes each item.
    unsafe {
        let list = Owned::new(ffi::PyList_New(values.len().cast_signed()))?;
        for (at, it) in (0..).zip(values) {
            if ffi::PyList_SetItem(list.get(), at, make(it)?.give()) != 0 {
                return Err(Raised);
            }
        }
        Ok(list)
    }
}

/// A plain tuple.
pub unsafe fn pack<const N: usize>(values: [Owned; N]) -> Made<Owned> {
    // SAFETY: as for `items`.
    unsafe {
        let tuple = Owned::new(ffi::PyTuple_New(N.cast_signed()))?;
        for (at, it) in (0..).zip(values) {
            if ffi::PyTuple_SetItem(tuple.get(), at, it.give()) != 0 {
                return Err(Raised);
            }
        }
        Ok(tuple)
    }
}

/// An instance of a record's class, or of an enum's variant: a tuple of its fields.
pub unsafe fn record<const N: usize>(class: &Class, values: [Owned; N]) -> Made<Owned> {
    // SAFETY: the caller's contract. `tuple.__new__` makes an instance of a subclass, with a copy of the items of the tuple that is
    // its one argument.
    unsafe {
        let arguments = pack([pack(values)?])?;
        let new = ffi::PyType_GetSlot(&raw mut ffi::PyTuple_Type, ffi::Py_tp_new);
        let new: ffi::newfunc = std::mem::transmute(new);
        Owned::new(new(class.get(), arguments.get(), std::ptr::null_mut()))
    }
}

/// The name of an object's class, for a message.
unsafe fn kind(object: Obj) -> String {
    // SAFETY: the caller's contract.
    unsafe {
        let name = Owned::new(ffi::PyType_GetName(ffi::Py_TYPE(object)));
        let name = name.and_then(|it| text(it.get(), "a class's name").map(String::from));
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
