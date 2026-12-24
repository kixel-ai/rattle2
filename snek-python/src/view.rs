//! The bytes that Rust gives: a `memoryview` of a buffer that Rust made, or of one that a value still has, with the borrow of that
//! value for as long as Python reads it.

use crate::class::{data, make};
use crate::{Class, Made, Obj, Owned, Raised, ffi};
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
        ffi::PyBuffer_FillInfo(
            out,
            object,
            exporter.start.cast(),
            exporter.len.cast_signed(),
            c_int::from(!exporter.is_writable),
            flags,
        )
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

/// The bytes of a `memoryview` that never change, and what keeps them: an [`Exporter`], or the `bytes` that it is of. One of any
/// other memory has none, as another thread may write to that, and neither has one with gaps.
pub(crate) unsafe fn frozen(object: Obj) -> Made<Option<(*const [u8], Owned)>> {
    // SAFETY: the caller's contract. A `memoryview` keeps its memory while there is a buffer of it, and `obj` says whose it is.
    unsafe {
        if ffi::PyMemoryView_Check(object) == 0 {
            return Ok(None);
        }
        let mut buffer = MaybeUninit::<ffi::Py_buffer>::uninit();
        if ffi::PyObject_GetBuffer(object, buffer.as_mut_ptr(), ffi::PyBUF_FULL_RO) != 0 {
            return Err(Raised);
        }
        let mut buffer = buffer.assume_init();
        let is_whole = ffi::PyBuffer_IsContiguous(&buffer, b'C' as c_char) != 0;
        let bytes = std::ptr::slice_from_raw_parts(buffer.buf.cast(), buffer.len.cast_unsigned());
        let of = Owned::new(ffi::PyObject_GetAttrString(object, c"obj".as_ptr()));
        ffi::PyBuffer_Release(&mut buffer);
        let of = of?;
        // A subclass of `bytes` may have a buffer of other memory.
        let is_frozen = ffi::PyBytes_CheckExact(of.get()) != 0
            || (crate::of(of.get()) == EXPORTER.get()
                && !(*data::<Exporter>(of.get())).is_writable);
        Ok((is_whole && is_frozen).then_some((bytes, of)))
    }
}
