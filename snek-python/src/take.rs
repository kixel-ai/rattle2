//! What Rust takes: Python's arguments as Rust's values.

use crate::view::ours;
use crate::{Made, Obj, Owned, Raised, ffi, raise, unexpected};

/// The arguments of a call by position and by name, each given once.
#[inline(always)]
pub unsafe fn arguments<const N: usize>(
    what: &str,
    names: &[&str; N],
    given: *const Obj,
    count: ffi::Py_ssize_t,
    keywords: Obj,
) -> Made<[Obj; N]> {
    if keywords.is_null() && count.cast_unsigned() == N {
        // SAFETY: the caller's contract: CPython passes `count` arguments. It may pass none as a null pointer.
        return Ok(std::array::from_fn(|n| unsafe { *given.add(n) }));
    }
    // SAFETY: as above.
    unsafe { named(what, names, given, count, keywords) }
}

#[cold]
unsafe fn named<const N: usize>(
    what: &str,
    names: &[&str; N],
    given: *const Obj,
    count: ffi::Py_ssize_t,
    keywords: Obj,
) -> Made<[Obj; N]> {
    let count = count.cast_unsigned();
    // SAFETY: the caller's contract. The values of `keywords`, a tuple of names, follow the `count` that come by position.
    unsafe {
        let wrong =
            |message: String| Err(raise(ffi::PyExc_TypeError, &format!("{what}() {message}")));
        if count > N {
            return wrong(format!("takes {N} arguments, not {count}"));
        }
        let mut found: [Obj; N] = std::array::from_fn(|n| {
            if n < count {
                *given.add(n)
            } else {
                std::ptr::null_mut()
            }
        });
        let more = match keywords.is_null() {
            true => 0,
            false => ffi::PyTuple_Size(keywords),
        };
        for n in 0..more {
            let name = text(ffi::PyTuple_GetItem(keywords, n), "a keyword")?;
            let Some(at) = names.iter().position(|it| *it == name) else {
                return wrong(format!("has no argument '{name}'"));
            };
            if !found[at].is_null() {
                return wrong(format!("got the argument '{name}' twice"));
            }
            found[at] = *given.add(count + n.cast_unsigned());
        }
        match found.iter().position(|it| it.is_null()) {
            Some(at) => wrong(format!("lacks the argument '{}'", names[at])),
            None => Ok(found),
        }
    }
}

pub unsafe fn nothing(object: Obj, at: &str) -> Made<()> {
    // SAFETY: the caller's contract.
    unsafe {
        match object == ffi::Py_None() {
            true => Ok(()),
            false => Err(unexpected(at, "None", object)),
        }
    }
}

pub unsafe fn boolean(object: Obj, at: &str) -> Made<bool> {
    // SAFETY: the caller's contract.
    unsafe {
        match object {
            it if it == ffi::Py_True() => Ok(true),
            it if it == ffi::Py_False() => Ok(false),
            _ => Err(unexpected(at, "bool", object)),
        }
    }
}

/// An integer that fits `T`, of an `int` or what has `__index__`.
pub unsafe fn integer<T: TryFrom<i64> + TryFrom<u64>>(object: Obj, at: &str) -> Made<T> {
    // SAFETY: the caller's contract.
    unsafe {
        if ffi::PyLong_Check(object) == 0 {
            if ffi::PyIndex_Check(object) == 0 {
                return Err(unexpected(at, "int", object));
            }
            let index = Owned::new(ffi::PyNumber_Index(object))?;
            return integer(index.get(), at);
        }
        let mut overflow = 0;
        let value = ffi::PyLong_AsLongLongAndOverflow(object, &mut overflow);
        let value = match overflow {
            0 => T::try_from(value).ok(),
            1 => {
                let value = ffi::PyLong_AsUnsignedLongLong(object);
                if value == u64::MAX && !ffi::PyErr_Occurred().is_null() {
                    ffi::PyErr_Clear();
                    None
                } else {
                    T::try_from(value).ok()
                }
            }
            _ => None,
        };
        value.ok_or_else(|| {
            let kind = std::any::type_name::<T>();
            raise(
                ffi::PyExc_OverflowError,
                &format!("{at} doesn't fit {kind}"),
            )
        })
    }
}

/// The text of a `str`, which keeps it as UTF-8 for as long as it lives. One with half of a surrogate pair has none.
pub unsafe fn text<'a>(object: Obj, at: &str) -> Made<&'a str> {
    // SAFETY: the caller's contract: the object outlives what this returns. CPython gives valid UTF-8.
    unsafe {
        if ffi::PyUnicode_Check(object) == 0 {
            return Err(unexpected(at, "str", object));
        }
        let mut len = 0;
        let start = ffi::PyUnicode_AsUTF8AndSize(object, &mut len);
        if start.is_null() {
            return Err(Raised);
        }
        let bytes = std::slice::from_raw_parts(start.cast::<u8>(), len.cast_unsigned());
        Ok(std::str::from_utf8_unchecked(bytes))
    }
}

/// Bytes that stay as they are while Rust reads them: those of a `bytes` or of a `memoryview` that [`crate::view`] made are read
/// in place, and those of any other buffer, which another thread may write to, are copied first.
pub struct Bytes<'a> {
    bytes: &'a [u8],
    /// What keeps them, unless the argument itself does.
    _keep: Option<Owned>,
}

impl Bytes<'_> {
    pub unsafe fn read(object: Obj, at: &str) -> Made<Self> {
        // SAFETY: the caller's contract: the object outlives the call. What `_keep` has is alive for as long as this is.
        unsafe {
            if ffi::PyBytes_Check(object) != 0 {
                return Self::of(object, None);
            }
            if let Some((bytes, keep)) = ours(object) {
                return Ok(Self {
                    bytes: &*bytes,
                    _keep: Some(keep),
                });
            }
            // This would also take a list of numbers.
            if ffi::PyObject_CheckBuffer(object) == 0 {
                return Err(unexpected(at, "bytes, bytearray or memoryview", object));
            }
            let copy = Owned::new(ffi::PyBytes_FromObject(object))?;
            Self::of(copy.get(), Some(copy))
        }
    }

    unsafe fn of(object: Obj, keep: Option<Owned>) -> Made<Self> {
        let (mut start, mut len) = (std::ptr::null_mut(), 0);
        // SAFETY: the caller's contract: a `bytes`, which never changes.
        unsafe {
            if ffi::PyBytes_AsStringAndSize(object, &mut start, &mut len) != 0 {
                return Err(Raised);
            }
            Ok(Self {
                bytes: std::slice::from_raw_parts(start.cast(), len.cast_unsigned()),
                _keep: keep,
            })
        }
    }

    pub fn get(&self) -> &[u8] {
        self.bytes
    }
}

/// Bytes for Rust to own.
pub unsafe fn bytes(object: Obj, at: &str) -> Made<Vec<u8>> {
    // SAFETY: the caller's contract.
    Ok(unsafe { Bytes::read(object, at) }?.get().to_vec())
}

pub unsafe fn option<T>(object: Obj, take: impl FnOnce(Obj) -> Made<T>) -> Made<Option<T>> {
    // SAFETY: the caller's contract.
    match object == unsafe { ffi::Py_None() } {
        true => Ok(None),
        false => take(object).map(Some),
    }
}

/// The items of a `list` or a `tuple`. A `str` is a sequence too, but never what a caller means here.
pub unsafe fn list<T>(object: Obj, at: &str, take: impl Fn(Obj) -> Made<T>) -> Made<Vec<T>> {
    // SAFETY: the caller's contract. A tuple keeps its items, and `items` is one that another thread can't change.
    unsafe {
        let copy = match (ffi::PyTuple_Check(object), ffi::PyList_Check(object)) {
            (0, 0) => return Err(unexpected(at, "a list or a tuple", object)),
            (0, _) => Some(Owned::new(ffi::PySequence_Tuple(object))?),
            _ => None,
        };
        let items = copy.as_ref().map_or(object, Owned::get);
        let count = ffi::PyTuple_Size(items);
        let mut out = Vec::with_capacity(count.cast_unsigned());
        for n in 0..count {
            out.push(take(ffi::PyTuple_GetItem(items, n))?);
        }
        Ok(out)
    }
}

/// The items of a tuple of `N`, which it keeps.
pub unsafe fn tuple<const N: usize>(object: Obj, at: &str) -> Made<[Obj; N]> {
    // SAFETY: the caller's contract.
    unsafe {
        if ffi::PyTuple_Check(object) == 0 || ffi::PyTuple_Size(object).cast_unsigned() != N {
            return Err(unexpected(at, &format!("a tuple of {N}"), object));
        }
        Ok(std::array::from_fn(|n| {
            ffi::PyTuple_GetItem(object, n.cast_signed())
        }))
    }
}

/// The fields of a record or a variant, whose class the caller has checked. Only `tuple.__new__` can give it another number.
pub unsafe fn fields<const N: usize>(object: Obj, at: &str) -> Made<[Obj; N]> {
    // SAFETY: the caller's contract.
    unsafe { tuple(object, at) }
}
