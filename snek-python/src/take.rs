//! What a call gets from Python.

use crate::{Made, Obj, Raised, ffi, raise, unexpected};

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

/// The text of a `str`, which keeps it as UTF-8 for as long as it lives. One with half of a surrogate pair has none.
pub(crate) unsafe fn text<'a>(object: Obj, at: &str) -> Made<&'a str> {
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

/// `None`, or what `take` makes of any other.
#[inline(always)]
pub unsafe fn option<T>(object: Obj, take: impl FnOnce(Obj) -> Made<T>) -> Made<Option<T>> {
    // SAFETY: the caller's contract.
    match object == unsafe { ffi::Py_None() } {
        true => Ok(None),
        false => take(object).map(Some),
    }
}
