//! Plain values, which cross by value: Python's own numbers, `bool`, tuples and `None`, and the members of an enumeration.

use crate::{Class, Made, Obj, Owned, Raised, ffi, none, pack, raise, take, unexpected};
use std::mem::MaybeUninit;

/// How a type crosses. An extension has a type of its own for which it says how the types of its crate do.
pub trait Plain<T> {
    unsafe fn give(value: T) -> Made<Owned>;
    /// `at` says for a message where `object` is.
    unsafe fn take(object: Obj, at: &str) -> Made<T>;
}

impl<K> Plain<()> for K {
    unsafe fn give((): ()) -> Made<Owned> {
        // SAFETY: the caller's contract.
        unsafe { none() }
    }

    unsafe fn take(object: Obj, at: &str) -> Made<()> {
        // SAFETY: the caller's contract.
        match object == unsafe { ffi::Py_None() } {
            true => Ok(()),
            // SAFETY: as above.
            false => Err(unsafe { unexpected(at, "None", object) }),
        }
    }
}

impl<K> Plain<bool> for K {
    unsafe fn give(value: bool) -> Made<Owned> {
        // SAFETY: the caller's contract.
        unsafe { Owned::new(ffi::PyBool_FromLong(value.into())) }
    }

    unsafe fn take(object: Obj, at: &str) -> Made<bool> {
        // SAFETY: the caller's contract.
        unsafe {
            match object {
                it if it == ffi::Py_True() => Ok(true),
                it if it == ffi::Py_False() => Ok(false),
                _ => Err(unexpected(at, "bool", object)),
            }
        }
    }
}

macro_rules! integers {
    ($($make:ident $wide:ident: $($ty:ident)*;)*) => {$($(
        impl<K> Plain<$ty> for K {
            unsafe fn give(value: $ty) -> Made<Owned> {
                // SAFETY: the caller's contract.
                unsafe { Owned::new(ffi::$make(value as $wide)) }
            }

            unsafe fn take(object: Obj, at: &str) -> Made<$ty> {
                // SAFETY: the caller's contract.
                unsafe { integer(object, at) }
            }
        }
    )*)*};
}
integers! {
    PyLong_FromUnsignedLongLong u64: u8 u16 u32 u64 usize;
    PyLong_FromLongLong i64: i8 i16 i32 i64 isize;
}

macro_rules! wide_integers {
    ($($ty:ident)*) => {$(
        impl<K> Plain<$ty> for K {
            unsafe fn give(value: $ty) -> Made<Owned> {
                let digits = std::ffi::CString::new(value.to_string()).map_err(|_| Raised)?;
                // SAFETY: the caller's contract. A pointer for the end of the text may be null.
                unsafe { Owned::new(ffi::PyLong_FromString(digits.as_ptr(), std::ptr::null_mut(), 10)) }
            }

            unsafe fn take(object: Obj, at: &str) -> Made<$ty> {
                // SAFETY: the caller's contract.
                unsafe {
                    let digits = Owned::new(ffi::PyObject_Str(whole(object, at)?.get()))?;
                    let digits = take::text(digits.get(), at)?;
                    digits.parse().map_err(|_| unfit(at, stringify!($ty)))
                }
            }
        }
    )*};
}
wide_integers!(u128 i128);

unsafe fn unfit(at: &str, kind: &str) -> Raised {
    // SAFETY: the caller's contract.
    unsafe {
        raise(
            ffi::PyExc_OverflowError,
            &format!("{at} doesn't fit {kind}"),
        )
    }
}

/// An `int`, of one or of what has `__index__`.
unsafe fn whole(object: Obj, at: &str) -> Made<Owned> {
    // SAFETY: the caller's contract.
    unsafe {
        match (ffi::PyLong_Check(object), ffi::PyIndex_Check(object)) {
            (0, 0) => Err(unexpected(at, "int", object)),
            (0, _) => Owned::new(ffi::PyNumber_Index(object)),
            _ => Ok(Owned::to(object)),
        }
    }
}

unsafe fn integer<T: TryFrom<i64> + TryFrom<u64>>(object: Obj, at: &str) -> Made<T> {
    // SAFETY: the caller's contract.
    unsafe {
        if ffi::PyLong_Check(object) == 0 {
            return integer(whole(object, at)?.get(), at);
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
        value.ok_or_else(|| unfit(at, std::any::type_name::<T>()))
    }
}

/// An index of a list of `len` items.
pub unsafe fn index(object: Obj, len: usize, at: &str) -> Made<usize> {
    // SAFETY: the caller's contract.
    unsafe {
        let index = integer(object, at)?;
        match index < len {
            true => Ok(index),
            false => {
                let message = format!("{at} is {index}, and there are {len} items");
                Err(raise(ffi::PyExc_IndexError, &message))
            }
        }
    }
}

impl<K> Plain<f64> for K {
    unsafe fn give(value: f64) -> Made<Owned> {
        // SAFETY: the caller's contract.
        unsafe { Owned::new(ffi::PyFloat_FromDouble(value)) }
    }

    unsafe fn take(object: Obj, at: &str) -> Made<f64> {
        // SAFETY: the caller's contract. That reads what a `float` has, and can't fail.
        unsafe {
            match ffi::PyFloat_Check(object) {
                0 => Err(unexpected(at, "float", object)),
                _ => Ok(ffi::PyFloat_AsDouble(object)),
            }
        }
    }
}

/// Python's `float` has 64 bits. One that an `f32` hasn't is refused, as only the caller knows how to round it.
impl<K> Plain<f32> for K {
    unsafe fn give(value: f32) -> Made<Owned> {
        // SAFETY: the caller's contract.
        unsafe { <K as Plain<f64>>::give(value.into()) }
    }

    unsafe fn take(object: Obj, at: &str) -> Made<f32> {
        // SAFETY: the caller's contract.
        unsafe {
            let wide = <K as Plain<f64>>::take(object, at)?;
            let value = wide as f32;
            match f64::from(value) == wide || wide.is_nan() {
                true => Ok(value),
                false => Err(unfit(at, "f32")),
            }
        }
    }
}

impl<K: Plain<T>, T> Plain<Option<T>> for K {
    unsafe fn give(value: Option<T>) -> Made<Owned> {
        match value {
            // SAFETY: the caller's contract.
            None => unsafe { none() },
            // SAFETY: as above.
            Some(it) => unsafe { K::give(it) },
        }
    }

    unsafe fn take(object: Obj, at: &str) -> Made<Option<T>> {
        // SAFETY: the caller's contract.
        unsafe { take::option(object, |it| K::take(it, at)) }
    }
}

/// The items of a tuple of `N`, which it keeps.
unsafe fn items<const N: usize>(object: Obj, at: &str) -> Made<[Obj; N]> {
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

impl<K: Plain<T>, T, const N: usize> Plain<[T; N]> for K {
    unsafe fn give(value: [T; N]) -> Made<Owned> {
        // SAFETY: the caller's contract.
        unsafe { pack(value.into_iter().map(|it| K::give(it))) }
    }

    unsafe fn take(object: Obj, at: &str) -> Made<[T; N]> {
        // SAFETY: the caller's contract.
        unsafe {
            let mut all = [const { MaybeUninit::uninit() }; N];
            for (place, it) in all.iter_mut().zip(items::<N>(object, at)?) {
                place.write(K::take(it, at)?);
            }
            Ok(all.map(|it| it.assume_init()))
        }
    }
}

macro_rules! tuples {
    ($($n:literal: $($ty:ident $at:ident)*;)*) => {$(
        impl<$($ty,)* K: $(Plain<$ty> +)*> Plain<($($ty,)*)> for K {
            unsafe fn give(($($at,)*): ($($ty,)*)) -> Made<Owned> {
                // SAFETY: the caller's contract.
                unsafe { pack([$(Ok(<K as Plain<$ty>>::give($at)?)),*]) }
            }

            unsafe fn take(object: Obj, at: &str) -> Made<($($ty,)*)> {
                // SAFETY: the caller's contract.
                unsafe {
                    let [$($at),*] = items::<$n>(object, at)?;
                    Ok(($(<K as Plain<$ty>>::take($at, at)?,)*))
                }
            }
        }
    )*};
}
tuples! {
    1: A a;
    2: A a B b;
    3: A a B b C c;
    4: A a B b C c D d;
}

/// A member of an enumeration.
pub unsafe fn member(members: &[Class], at: usize) -> Made<Owned> {
    // SAFETY: the caller's contract. A member lives as long as its class, which is never freed.
    Ok(unsafe { Owned::to(members[at].object()) })
}

/// The number of a member of the enumeration `class`.
pub unsafe fn chosen(object: Obj, class: &Class, name: &str, at: &str) -> Made<i64> {
    // SAFETY: the caller's contract.
    unsafe {
        match ffi::Py_TYPE(object) == class.get() {
            true => integer(object, at),
            false => Err(unexpected(at, name, object)),
        }
    }
}
