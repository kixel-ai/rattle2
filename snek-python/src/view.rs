//! Text and lists of numbers where they lie: a borrow of Python's own that never change, and a `memoryview` of Rust's, which holds
//! what lent them for as long as Python reads it.

use crate::class::{Spec, data, held, hidden, keeper, lending, release};
use crate::take::text;
use crate::{
    Class, Handle, Lent, LentMut, Made, Obj, Object, Owned, Raised, Ref, Status, borrowed, called,
    ffi, owned, raise, unexpected,
};
use snek_std::Lend;
use std::ffi::{CStr, c_char, c_int, c_void};
use std::mem::MaybeUninit;

/// A number that Python can read in place.
pub trait Number: Copy + 'static {
    /// As the `struct` module has it.
    const FORMAT: &'static CStr;
}

macro_rules! numbers {
    ($($ty:ty: $format:expr;)*) => {$(
        impl Number for $ty {
            const FORMAT: &'static CStr = $format;
        }
    )*};
}
const IS_WIDE: bool = size_of::<usize>() == 8;
numbers! {
    u8: c"B";
    u16: c"H";
    u32: c"I";
    u64: c"Q";
    usize: if IS_WIDE { c"Q" } else { c"I" };
    i8: c"b";
    i16: c"h";
    i32: c"i";
    i64: c"q";
    isize: if IS_WIDE { c"q" } else { c"i" };
    f32: c"f";
    f64: c"d";
}

/// As [`crate::checked`], for the method `part` of `H`.
unsafe fn checked<H: Handle, T>(part: &str, checked: Result<T, Status>) -> Made<T> {
    // SAFETY: the caller's contract.
    checked.map_err(|it| unsafe { crate::refused(&format!("{}.{part}", H::NAME), it) })
}

/// The borrow of the text or the items of a `T` or a `TRef`.
#[inline(always)]
unsafe fn slice<H: Handle, T>(object: Obj, what: &str, at: &str) -> Made<Result<Ref, Status>>
where
    H::Value: AsRef<[T]> + Sync,
{
    // SAFETY: the caller's contract.
    unsafe {
        let borrow = borrowed::<H>(object, at)?;
        Ok(match borrow.is_owned() {
            true => Object::<H::Value>::lend(borrow.ptr, what, |it| it.as_ref()),
            false => Ok(borrow),
        })
    }
}

/// That of the argument `at` of the function `what`.
#[inline(always)]
pub unsafe fn sliced<H: Handle, T>(object: Obj, what: &str, at: &str) -> Made<Ref>
where
    H::Value: AsRef<[T]> + Sync,
{
    // SAFETY: the caller's contract.
    unsafe { crate::checked(what, slice::<H, T>(object, what, at)?) }
}

/// That of `self`, for the method `part`.
unsafe fn own<H: Handle, T>(object: Obj, part: &str) -> Made<Ref>
where
    H::Value: AsRef<[T]> + Sync,
{
    // SAFETY: the caller's contract.
    unsafe { checked::<H, _>(part, slice::<H, T>(object, part, "self")?) }
}

/// `len()`: how many items there are, or bytes of a text.
pub unsafe extern "C" fn len<H: Handle, T>(object: Obj) -> ffi::Py_ssize_t
where
    H::Value: AsRef<[T]> + Sync,
{
    // SAFETY: CPython calls this attached, with an instance of the class that has it, as each function below.
    let items = unsafe {
        own::<H, T>(object, "__len__")
            .and_then(|it| checked::<H, _>("__len__", Lent::<[T]>::slice(it, "__len__")))
    };
    items.map_or(-1, |it| it.len().cast_signed())
}

/// That of a `BytesMut`.
pub unsafe extern "C" fn len_mut<H: Handle>(object: Obj) -> ffi::Py_ssize_t {
    // SAFETY: as above.
    let items = unsafe {
        let items = LentMut::<u8>::slice(held(object, &H::classes().changing), "__len__");
        checked::<H, _>("__len__", items)
    };
    items.map_or(-1, |it| it.len().cast_signed())
}

/// `read`: a `memoryview` of the numbers.
pub unsafe extern "C" fn read<H: Handle, T: Number>(object: Obj, _: Obj) -> Obj
where
    H::Value: AsRef<[T]> + Sync,
{
    // SAFETY: as above.
    called(|| unsafe { export::<H, T>(object, own::<H, T>(object, "read")?, false) })
}

/// `write`, of a `BytesMut`: a `memoryview` that Python can write to.
pub unsafe extern "C" fn write<H: Handle>(object: Obj, _: Obj) -> Obj {
    // SAFETY: as above.
    called(|| unsafe { export::<H, u8>(object, held(object, &H::classes().changing), true) })
}

/// `copy` of bytes.
pub unsafe extern "C" fn copy_bytes<H: Handle>(object: Obj, _: Obj) -> Obj
where
    H::Value: AsRef<[u8]> + Sync,
{
    // SAFETY: as above. Nothing changes the bytes while this has them.
    called(|| unsafe {
        let borrow = own::<H, u8>(object, "copy")?;
        let bytes = checked::<H, _>("copy", Lent::<[u8]>::slice(borrow, "copy"))?;
        Owned::new(ffi::PyBytes_FromStringAndSize(
            bytes.as_ptr().cast(),
            bytes.len().cast_signed(),
        ))
    })
}

/// `copy` of a text.
pub unsafe extern "C" fn copy_text<H: Handle<Value = String>>(object: Obj, _: Obj) -> Obj {
    // SAFETY: as above.
    called(|| unsafe {
        let borrow = own::<H, u8>(object, "copy")?;
        let text = checked::<H, _>("copy", Lent::<str>::text(borrow, "copy"))?;
        crate::str(&text)
    })
}

/// `as_mut`: a `BytesMut` of all.
pub unsafe extern "C" fn as_mut<H: Handle<Value = Vec<u8>>>(object: Obj, _: Obj) -> Obj {
    // SAFETY: as above.
    called(|| unsafe {
        let handle = owned::<H>(object, "self")?;
        let borrow = Object::<Vec<u8>>::borrow_mut(handle, "as_mut").map(|mut own| {
            let items: *mut [u8] = &raw mut own[..];
            Ref::slice_mut(items, own.lends_mut())
        });
        let borrow = checked::<H, _>("as_mut", borrow)?;
        lending(&H::classes().changing, borrow, Some(Owned::to(object)))
    })
}

/// `view`: a borrow of numbers of Python's that never change: a `bytes`, or a `memoryview` of one or of what [`read`] gave.
pub unsafe extern "C" fn view<H: Handle, T: Number>(_: Obj, object: Obj) -> Obj {
    let at = "view() argument";
    // SAFETY: as above.
    called(|| unsafe {
        let Some((bytes, keep)) = frozen(object, T::FORMAT)? else {
            if ffi::PyObject_CheckBuffer(object) == 0 {
                return Err(unexpected(at, "bytes or memoryview", object));
            }
            let format = T::FORMAT.to_string_lossy();
            let message = format!(
                "{at} may change, has gaps, or isn't of the format {format}: copy it with bytes()"
            );
            return Err(raise(ffi::PyExc_TypeError, &message));
        };
        let items = std::ptr::slice_from_raw_parts(bytes.cast::<T>(), bytes.len() / size_of::<T>());
        let borrow = Ref::slice(items, Lend::STATIC);
        lending(&H::classes().lent, borrow, Some(keep))
    })
}

/// The same of a `str`.
pub unsafe extern "C" fn view_text<H: Handle<Value = String>>(_: Obj, object: Obj) -> Obj {
    // SAFETY: as above.
    called(|| unsafe {
        let borrow = Ref::text(text(object, "view() argument")?, Lend::STATIC);
        lending(&H::classes().lent, borrow, Some(Owned::to(object)))
    })
}

/// What a `memoryview` reads: the one object that holds the borrow. CPython drops it with the last `memoryview` of it, also of a
/// part of it, or as the caller releases that. Fields drop in order, so the hold ends while its value is alive.
struct Exporter {
    items: *const c_void,
    /// How many items there are, and how large each is, which CPython reads as the shape and the strides.
    len: ffi::Py_ssize_t,
    size: ffi::Py_ssize_t,
    format: &'static CStr,
    is_mut: bool,
    #[expect(dead_code, reason = "held for its drop")]
    hold: Hold,
    #[expect(dead_code, reason = "held for its drop")]
    lender: Owned,
}

struct Hold {
    borrow: Ref,
    is_mut: bool,
    ticket: usize,
}

impl Drop for Hold {
    fn drop(&mut self) {
        let Ref { node, epoch, .. } = self.borrow;
        // SAFETY: it took the ticket for the same.
        unsafe { snek_std::release(node, epoch, self.is_mut, self.ticket) }
    }
}

pub(crate) static EXPORTER: Class = Class::new();

/// A `memoryview` of what `borrow` leads to, which `object`, an instance of a class of `H`, has.
unsafe fn export<H: Handle, T: Number>(object: Obj, borrow: Ref, is_mut: bool) -> Made<Owned> {
    let part = if is_mut { "write" } else { "read" };
    // SAFETY: the caller's contract. The lender stays for as long as the hold. The instance's data is of this type, and without a
    // value yet.
    unsafe {
        let ticket = snek_std::hold(borrow.node, borrow.epoch, is_mut, part);
        let hold = Hold {
            borrow,
            is_mut,
            ticket: checked::<H, _>(part, ticket)?,
        };
        let exporter = Exporter {
            items: borrow.ptr,
            len: borrow.len.cast_signed(),
            size: size_of::<T>().cast_signed(),
            format: T::FORMAT,
            is_mut,
            hold,
            lender: keeper(object),
        };
        let made = Owned::new(ffi::PyType_GenericAlloc(EXPORTER.get(), 0))?;
        data::<Exporter>(made.get(), &EXPORTER).write(exporter);
        Owned::new(ffi::PyMemoryView_FromObject(made.get()))
    }
}

unsafe extern "C" fn get_buffer(object: Obj, out: *mut ffi::Py_buffer, flags: c_int) -> c_int {
    // SAFETY: CPython calls this attached, for an instance. The buffer that it fills keeps a reference to that, so what it points to
    // stays. The items are numbers, with no gap.
    unsafe {
        let it = data::<Exporter>(object, &EXPORTER);
        let (items, len) = ((*it).items.cast_mut(), (*it).len * (*it).size);
        let is_readonly = c_int::from(!(*it).is_mut);
        if ffi::PyBuffer_FillInfo(out, object, items, len, is_readonly, flags) != 0 {
            return -1;
        }
        (*out).itemsize = (*it).size;
        // It asked for each that isn't null yet.
        if !(*out).format.is_null() {
            (*out).format = (*it).format.as_ptr().cast_mut();
        }
        if !(*out).shape.is_null() {
            (*out).shape = &raw mut (*it).len;
        }
        if !(*out).strides.is_null() {
            (*out).strides = &raw mut (*it).size;
        }
        0
    }
}

unsafe extern "C" fn drop_exporter(object: Obj) {
    // SAFETY: CPython calls this attached, once, as nothing else has the instance, and `export` filled each. The borrow is never the
    // last thing that keeps a value, as its lender is there too, whose own dealloc detaches to drop one.
    unsafe {
        drop(data::<Exporter>(object, &EXPORTER).read());
        release(object);
    }
}

/// The class whose instances these are.
pub(crate) unsafe fn define() -> Made<()> {
    let spec = Spec {
        name: c"snek.Exporter",
        docs: c"What a memoryview is of.",
        methods: std::ptr::null_mut(),
        slots: &[crate::slot(ffi::Py_bf_getbuffer, get_buffer as *mut c_void)],
    };
    // SAFETY: the caller's contract. The data is what `export` wrote.
    unsafe { hidden::<Exporter>(&EXPORTER, &spec, drop_exporter) }
}

/// The bytes of numbers of this format that never change, and what keeps them: a `bytes`, or an [`Exporter`] that Python can't
/// write to. Any other memory has none, as another thread may write to that, and neither has one with gaps.
unsafe fn frozen(object: Obj, format: &CStr) -> Made<Option<(*const [u8], Owned)>> {
    // SAFETY: the caller's contract. A `memoryview` keeps its memory while there is a buffer of it, and `obj` says whose it is.
    unsafe {
        let is_bytes = ffi::PyBytes_CheckExact(object) != 0;
        if !is_bytes && ffi::PyMemoryView_Check(object) == 0 {
            return Ok(None);
        }
        let mut buffer = MaybeUninit::<ffi::Py_buffer>::uninit();
        if ffi::PyObject_GetBuffer(object, buffer.as_mut_ptr(), ffi::PyBUF_FULL_RO) != 0 {
            return Err(Raised);
        }
        let mut buffer = buffer.assume_init();
        let bytes = std::ptr::slice_from_raw_parts(buffer.buf.cast(), buffer.len.cast_unsigned());
        // Of no numbers, none has another format.
        let is_right = buffer.len == 0
            || ffi::PyBuffer_IsContiguous(&buffer, b'C' as c_char) != 0
                && (buffer.format.is_null() && format == u8::FORMAT
                    || !buffer.format.is_null() && CStr::from_ptr(buffer.format) == format)
                && buffer
                    .buf
                    .addr()
                    .is_multiple_of(buffer.itemsize.cast_unsigned().max(1));
        let of = match is_bytes {
            true => Ok(Owned::to(object)),
            false => Owned::new(ffi::PyObject_GetAttrString(object, c"obj".as_ptr())),
        };
        ffi::PyBuffer_Release(&mut buffer);
        let of = of?;
        // A subclass of `bytes` may have a buffer of other memory.
        let is_frozen = ffi::PyBytes_CheckExact(of.get()) != 0
            || (ffi::Py_TYPE(of.get()) == EXPORTER.get()
                && !(*data::<Exporter>(of.get(), &EXPORTER)).is_mut);
        Ok((is_right && is_frozen).then_some((bytes, of)))
    }
}
