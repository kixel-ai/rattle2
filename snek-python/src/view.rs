//! The bytes that Rust gives: a `memoryview` of a buffer that Rust made, or of one that a value still has, with the borrow of that
//! value for as long as Python reads it.

use crate::class::{data, make};
use crate::{Class, Made, Obj, Owned, ffi};
use std::ffi::{CStr, c_char, c_int, c_void};
use std::mem::{ManuallyDrop, MaybeUninit};

/// What a `memoryview` reads: the one object that keeps the bytes. CPython drops it with the last `memoryview` of it, also of a
/// part of it, or as the caller releases that.
struct Exporter {
    start: *mut u8,
    len: usize,
    is_writable: bool,
    keep: ManuallyDrop<Keep>,
}

/// What the bytes are of. Fields drop in order, so a borrow ends while its value is alive.
struct Keep {
    #[expect(dead_code, reason = "held for its drop")]
    guard: Option<Box<dyn Send>>,
    #[expect(dead_code, reason = "as above")]
    owner: Option<Owned>,
    #[expect(dead_code, reason = "as above")]
    buffer: Vec<u8>,
}

static EXPORTER: Class = Class::new();

/// The format of an [`Exporter`]'s buffer that never changes. Each `memoryview` keeps the pointer, and nothing else has this one.
static FORMAT: [u8; 2] = *b"B\0";

/// Bytes that a call borrowed from a value, and the borrow.
pub struct Lent {
    start: *mut u8,
    len: usize,
    is_writable: bool,
    guard: Box<dyn Send>,
}

impl Lent {
    /// Bytes that stay as they are while `guard`, a shared borrow of their owner, lives.
    pub fn shared(bytes: &[u8], guard: impl Send + 'static) -> Self {
        Self {
            start: bytes.as_ptr().cast_mut(),
            len: bytes.len(),
            is_writable: false,
            guard: Box::new(guard),
        }
    }

    /// Bytes that only Python touches while `guard`, an exclusive borrow of their owner, lives.
    pub fn exclusive(bytes: &mut [u8], guard: impl Send + 'static) -> Self {
        Self {
            start: bytes.as_mut_ptr(),
            len: bytes.len(),
            is_writable: true,
            guard: Box::new(guard),
        }
    }
}

/// A `memoryview` of what `owner`, the object that has the value, lent.
pub unsafe fn lent(lent: Lent, owner: Obj) -> Made<Owned> {
    let keep = Keep {
        guard: Some(lent.guard),
        // SAFETY: the caller's contract. A borrow needs the value's handle, which its object frees.
        owner: Some(unsafe { Owned::to(owner) }),
        buffer: Vec::new(),
    };
    // SAFETY: the caller's contract, and `keep` has what the bytes need.
    unsafe { export(lent.start, lent.len, lent.is_writable, keep) }
}

/// A `memoryview` of a buffer that Rust made, without a copy.
pub unsafe fn view(mut buffer: Vec<u8>) -> Made<Owned> {
    let (start, len) = (buffer.as_mut_ptr(), buffer.len());
    let keep = Keep {
        guard: None,
        owner: None,
        buffer,
    };
    // SAFETY: as above: a buffer stays where it is as its `Vec` moves.
    unsafe { export(start, len, false, keep) }
}

unsafe fn export(start: *mut u8, len: usize, is_writable: bool, keep: Keep) -> Made<Owned> {
    // SAFETY: the caller's contract. The instance's data is of this type, and still without a value.
    unsafe {
        let object = Owned::new(ffi::PyType_GenericAlloc(EXPORTER.get(), 0))?;
        data::<Exporter>(object.get()).write(Exporter {
            start,
            len,
            is_writable,
            keep: ManuallyDrop::new(keep),
        });
        Owned::new(ffi::PyMemoryView_FromObject(object.get()))
    }
}

unsafe extern "C" fn get_buffer(object: Obj, out: *mut ffi::Py_buffer, flags: c_int) -> c_int {
    // SAFETY: CPython calls this attached, for an instance. The buffer that it fills keeps a reference to that.
    unsafe {
        let exporter = &*data::<Exporter>(object);
        let status = ffi::PyBuffer_FillInfo(
            out,
            object,
            exporter.start.cast(),
            exporter.len.cast_signed(),
            c_int::from(!exporter.is_writable),
            flags,
        );
        if status == 0 && !exporter.is_writable && !(*out).format.is_null() {
            (*out).format = FORMAT.as_ptr().cast_mut().cast();
            (*out).internal = object.cast();
        }
        status
    }
}

unsafe extern "C" fn dealloc(object: Obj) {
    // SAFETY: CPython calls this attached, once, as nothing else has the instance. No borrow in `Keep` is the last thing that
    // keeps a value, as its owner is there too, whose own `dealloc` detaches to drop one.
    unsafe {
        let exporter = data::<Exporter>(object);
        // An instance that `export` failed to fill has zeros, which are no `Vec`: but nothing between the two fails.
        ManuallyDrop::drop(&mut (*exporter).keep);
        crate::class::release(object);
    }
}

/// The class whose instances these are.
pub(crate) unsafe fn define() -> Made<()> {
    let name: &CStr = c"snek.Exporter";
    let slots = [ffi::PyType_Slot {
        slot: ffi::Py_bf_getbuffer,
        pfunc: get_buffer as *mut c_void,
    }];
    // SAFETY: the caller's contract. `dealloc` drops the data that `export` wrote.
    unsafe { make::<Exporter>(&EXPORTER, name, dealloc, &slots) }
}

/// The bytes of a `memoryview` of an [`Exporter`] that never change, or of a part of one, and what keeps them.
pub(crate) unsafe fn ours(object: Obj) -> Option<(*const [u8], Owned)> {
    // SAFETY: the caller's contract. A buffer with this format is an exporter's, which `internal` has: a `memoryview` copies both.
    unsafe {
        if ffi::PyMemoryView_Check(object) == 0 {
            return None;
        }
        let mut buffer = MaybeUninit::<ffi::Py_buffer>::uninit();
        if ffi::PyObject_GetBuffer(object, buffer.as_mut_ptr(), ffi::PyBUF_FULL_RO) != 0 {
            // What reads it next says why.
            ffi::PyErr_Clear();
            return None;
        }
        let mut buffer = buffer.assume_init();
        let is_ours = std::ptr::eq(buffer.format.cast(), FORMAT.as_ptr())
            && ffi::PyBuffer_IsContiguous(&buffer, b'C' as c_char) != 0;
        let found = is_ours.then(|| {
            let bytes =
                std::ptr::slice_from_raw_parts(buffer.buf.cast(), buffer.len.cast_unsigned());
            (bytes, Owned::to(buffer.internal.cast()))
        });
        ffi::PyBuffer_Release(&mut buffer);
        found
    }
}
