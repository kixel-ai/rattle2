//! Classes: native ones, whose instances hold a value of Rust's, and those that `__init__.py` defines for records and enums.

use crate::{Made, Obj, Object, Owned, Raised, ffi, none, unexpected};
use std::ffi::{CStr, c_int, c_ulong, c_void};
use std::sync::atomic::{AtomicPtr, Ordering};

/// A class of this process, or a member of one, once there is one. It is never freed.
pub struct Class(AtomicPtr<ffi::PyObject>);

impl Default for Class {
    fn default() -> Self {
        Self::new()
    }
}

impl Class {
    pub const fn new() -> Self {
        Self(AtomicPtr::new(std::ptr::null_mut()))
    }

    #[inline(always)]
    pub fn object(&self) -> Obj {
        self.0.load(Ordering::Acquire)
    }

    #[inline(always)]
    pub fn get(&self) -> *mut ffi::PyTypeObject {
        self.object().cast()
    }

    /// Have this be `object`. A thread may still use what this was, so that stays alive.
    pub(crate) fn set(&self, object: Owned) {
        self.0.store(object.give(), Ordering::Release);
    }
}

/// An instance's class.
#[inline(always)]
pub unsafe fn of(object: Obj) -> *mut ffi::PyTypeObject {
    // SAFETY: the caller's contract.
    unsafe { ffi::Py_TYPE(object) }
}

/// Where the data of an instance starts: behind its header, whose size the stable ABI fixes where there is a GIL. Without one,
/// only the interpreter knows. It is aligned for a handle, and may not be for each `T`.
#[cfg(not(feature = "abi3t"))]
#[inline(always)]
pub(crate) unsafe fn data<T>(object: Obj) -> *mut T {
    // SAFETY: the caller's contract. `make` left room for a `T` there.
    unsafe { object.add(1).cast() }
}

#[cfg(feature = "abi3t")]
#[inline(always)]
pub(crate) unsafe fn data<T>(object: Obj) -> *mut T {
    // SAFETY: the caller's contract. No class here has a subclass, so its own data is the object's last.
    unsafe { ffi::PyObject_GetTypeData(object, ffi::Py_TYPE(object)).cast() }
}

/// The size that a class says of its instances: of all, or for `abi3t` of its data alone, as a negative number.
const fn size<T>() -> c_int {
    #[cfg(not(feature = "abi3t"))]
    let size = (size_of::<ffi::PyObject>() + size_of::<T>()) as c_int;
    #[cfg(feature = "abi3t")]
    let size = -(size_of::<T>() as c_int);
    size
}

/// Make the class `name` unless an import before has, whose instances hold a `T`.
pub(crate) unsafe fn make<T>(
    class: &Class,
    name: &'static CStr,
    dealloc: ffi::destructor,
    slots: &[ffi::PyType_Slot],
) -> Made<()> {
    if !class.object().is_null() {
        return Ok(());
    }
    let mut all = vec![ffi::PyType_Slot {
        slot: ffi::Py_tp_dealloc,
        pfunc: dealloc as *mut c_void,
    }];
    all.extend(slots.iter().copied());
    all.push(ffi::PyType_Slot {
        slot: 0,
        pfunc: std::ptr::null_mut(),
    });
    // Only Rust makes an instance, and nothing makes a subclass or gives the class another method.
    let flags: c_ulong = ffi::Py_TPFLAGS_DEFAULT
        | ffi::Py_TPFLAGS_DISALLOW_INSTANTIATION
        | ffi::Py_TPFLAGS_IMMUTABLETYPE;
    let mut spec = ffi::PyType_Spec {
        name: name.as_ptr(),
        basicsize: size::<T>(),
        itemsize: 0,
        flags: u32::try_from(flags).map_err(|_| Raised)?,
        slots: all.as_mut_ptr(),
    };
    // SAFETY: the caller's contract. CPython copies the spec and its slots, and what those point to is `'static`.
    class.set(unsafe { Owned::new(ffi::PyType_FromSpec(&mut spec)) }?);
    Ok(())
}

/// Free an instance whose data has dropped, and its reference to its class.
pub(crate) unsafe fn release(object: Obj) {
    // SAFETY: the caller's contract: `object` is being deallocated, and is of a heap type that `PyType_GenericAlloc` made it of.
    unsafe {
        let class = ffi::Py_TYPE(object);
        let free = ffi::PyType_GetSlot(class, ffi::Py_tp_free);
        let free: ffi::freefunc = std::mem::transmute(free);
        free(object.cast());
        ffi::Py_DecRef(class.cast());
    }
}

unsafe fn define<T>(
    class: &Class,
    name: &'static CStr,
    documentation: &'static CStr,
    methods: *mut ffi::PyMethodDef,
    dealloc: ffi::destructor,
    others: &[ffi::PyType_Slot],
) -> Made<()> {
    let mut slots = vec![
        ffi::PyType_Slot {
            slot: ffi::Py_tp_methods,
            pfunc: methods.cast(),
        },
        ffi::PyType_Slot {
            slot: ffi::Py_tp_doc,
            pfunc: documentation.as_ptr().cast_mut().cast(),
        },
    ];
    slots.extend(others);
    // SAFETY: the caller's contract.
    unsafe { make::<T>(class, name, dealloc, &slots) }
}

/// Make a class whose instances each have a handle of an [`Object`].
pub unsafe fn handles<T: Send + 'static>(
    class: &Class,
    name: &'static CStr,
    documentation: &'static CStr,
    methods: *mut ffi::PyMethodDef,
) -> Made<()> {
    // SAFETY: the caller's contract.
    unsafe { define::<*const c_void>(class, name, documentation, methods, drop_handle::<T>, &[]) }
}

/// Make a class whose instances each are a `Copy` value. With a `==` but no hash of its own, CPython refuses to hash one.
pub unsafe fn plains<T: Copy + Send + Sync + 'static>(
    class: &Class,
    name: &'static CStr,
    documentation: &'static CStr,
    methods: *mut ffi::PyMethodDef,
) -> Made<()> {
    let compare = ffi::PyType_Slot {
        slot: ffi::Py_tp_richcompare,
        pfunc: compare as *mut c_void,
    };
    // SAFETY: the caller's contract.
    unsafe { define::<T>(class, name, documentation, methods, drop_plain, &[compare]) }
}

/// `==` and the like of a `Copy` value. The binding can't ask Rust if two of a type are equal. CPython would say that they never
/// are, unless they are one instance.
unsafe extern "C" fn compare(object: Obj, other: Obj, _: c_int) -> Obj {
    crate::called(|| {
        // SAFETY: CPython calls this attached, with an instance of the class that has it.
        unsafe {
            if of(object) != of(other) {
                return Ok(Owned::to(ffi::Py_NotImplemented()));
            }
            let kind = crate::kind(object);
            let message = format!(
                "two of {kind} can't be compared, as this binding has no `==` of Rust's for them"
            );
            Err(crate::raise(ffi::PyExc_TypeError, &message))
        }
    })
}

unsafe extern "C" fn drop_plain(object: Obj) {
    // SAFETY: CPython calls this attached, once. A `Copy` value has no drop.
    unsafe { release(object) }
}

unsafe extern "C" fn drop_handle<T: Send + 'static>(object: Obj) {
    // SAFETY: CPython calls this attached, once, as nothing else has the instance. So no call uses the handle, and no view is left
    // that borrows from it. The value's drop is the crate's own code, which may wait for a thread that wants the GIL.
    unsafe {
        let handle = data::<*const c_void>(object).read();
        if !handle.is_null() {
            crate::detached(|| Object::<T>::free(handle));
        }
        release(object);
    }
}

/// A new instance of a class of [`handles`], with this value.
pub unsafe fn own<T: Send + 'static>(class: &Class, value: T) -> Made<Owned> {
    // SAFETY: the caller's contract. The data has no value yet, and if there is no instance, `value` just drops.
    unsafe {
        let object = Owned::new(ffi::PyType_GenericAlloc(class.get(), 0))?;
        data::<*const c_void>(object.get()).write(Object::<T>::new(value));
        Ok(object)
    }
}

/// The handle of an instance of `class`, for `T` to be used of by [`Object`] alone.
pub unsafe fn handle(object: Obj, class: &Class, name: &str, at: &str) -> Made<*const c_void> {
    // SAFETY: the caller's contract.
    unsafe {
        match of(object) == class.get() {
            true => Ok(data::<*const c_void>(object).read()),
            false => Err(unexpected(at, name, object)),
        }
    }
}

/// A new instance of a class of [`plains`], which is this value.
pub unsafe fn value<T: Copy + Send + Sync + 'static>(class: &Class, value: T) -> Made<Owned> {
    // SAFETY: the caller's contract.
    unsafe {
        let object = Owned::new(ffi::PyType_GenericAlloc(class.get(), 0))?;
        data::<T>(object.get()).write_unaligned(value);
        Ok(object)
    }
}

/// The value that an instance of `class` is.
pub unsafe fn plain<T: Copy>(object: Obj, class: &Class, name: &str, at: &str) -> Made<T> {
    // SAFETY: the caller's contract. Nothing writes to it after `value` did.
    unsafe {
        match of(object) == class.get() {
            true => Ok(data::<T>(object).read_unaligned()),
            false => Err(unexpected(at, name, object)),
        }
    }
}

/// `__exit__`, which drops the value now. The handle stays until the instance goes, so each later use fails as one of a value
/// that has moved.
pub unsafe extern "C" fn close<T: Send + 'static>(object: Obj, _: Obj) -> Obj {
    crate::called(|| {
        // SAFETY: CPython calls this attached, for an instance of the class that has it as a method.
        unsafe {
            let handle = data::<*const c_void>(object).read();
            let closed = crate::detached(|| Object::<T>::close(handle, "__exit__"));
            crate::checked("__exit__", closed)?;
            none()
        }
    })
}
