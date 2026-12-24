//! The runtime that the C glue of every crate shares: buffers, handles and lent functions across the C ABI. It is rust2's
//! runtime, without its futures, for values that any thread may use and borrows of one handle. A library has one borrow table,
//! whatever crates it is made of.
//!
//! It isn't an API for code of your own: only the glue calls it. A function whose soundness rests on what the C side gave
//! it, such as a handle, a buffer or a callback, is `unsafe`, and its `# Safety` section states the contract of the C ABI,
//! which the glue passes on to C at each call.
//!
//! A buffer crosses between two libraries in one process through its owner's [`Vtable`]: each library frees, shares and
//! reads only its own owners directly, and any other through that owner's vtable, whose layout [`ABI`] numbers.
//!
//! A handle borrowed or moved in a way that Rust's rules forbid fails the call with a [`Status`], before any code of the
//! crate runs. Any other broken contract across the ABI, such as a null handle or invalid UTF-8, aborts with a message that
//! names the C function: there is no Rust caller to return an error to.

#![allow(
    unused_unsafe,
    reason = "each unsafe call is in its own block, nested or not"
)]
#![allow(dead_code, reason = "each crate's glue uses only a part of it")]
#![allow(
    clippy::new_ret_no_self,
    clippy::result_unit_err,
    clippy::missing_transmute_annotations,
    clippy::type_complexity,
    reason = "the generated glue is its one caller, under the contracts of the C ABI it serves"
)]

use std::cell::{Cell, UnsafeCell};
use std::ffi::{CStr, c_char, c_void};
use std::mem::MaybeUninit;
use std::ops::{Deref, DerefMut};
use std::sync::Arc;
use std::sync::atomic::{self, AtomicUsize, Ordering};

mod borrow;
mod lend;
mod refs;
use borrow::{Borrow, EXCLUSIVE, RESERVED, TAKEN, Table};
pub use lend::Lend;
use lend::Node;
/// Hold the lender nodes' shared pool for good, as a thread ended holding it would, and count
/// the nodes it holds.
#[cfg(test)]
pub use lend::{jam as jam_nodes, pooled};
pub use refs::{BytesRef, Lent, OWNED_MUT, Ref, StrRef};
// A lock in a static apart, since loom makes one anew each run.
use std::sync::Mutex as StaticMutex;
use std::sync::OnceLock;

/// Abort with a message naming the C function whose contract was broken.
#[cold]
pub fn fail(what: &str, msg: &str) -> ! {
    eprintln!("{what}: {msg}");
    std::process::abort()
}

/// Why a call's check of a handle failed: a borrow or move Rust's borrow checker would
/// refuse. The call returns before any Rust code runs, so every value is as it was, though a
/// direct use the call checked before it failed may have ended a `&mut` borrow lent from its
/// value, as any use of the value ends it in Rust. No status is 4 or 7, which were of values
/// that stay on one thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Status {
    /// The handle's value was moved out, or the handle closed.
    Moved = 1,
    /// Another call or returned value borrows the value exclusively.
    Exclusive = 2,
    /// Another call or returned value borrows the value, so it cannot be borrowed exclusively or
    /// moved out.
    Borrowed = 3,
    /// A shared borrow is used as a `&mut` one.
    Lent = 5,
    /// A borrow is invalid: what lent it was borrowed exclusively, moved out, or freed since.
    Outlived = 6,
}

impl Status {
    const ALL: [Self; 5] = [
        Self::Moved,
        Self::Exclusive,
        Self::Borrowed,
        Self::Lent,
        Self::Outlived,
    ];

    /// What broke, as a binding's error says it after the function's name.
    pub fn message(self) -> &'static str {
        self.c_message().to_str().expect("ASCII")
    }

    fn c_message(self) -> &'static std::ffi::CStr {
        match self {
			Self::Moved => c"a handle's value was moved out",
			Self::Exclusive => c"a handle is borrowed exclusively",
			Self::Borrowed => c"a handle is already borrowed",
			Self::Lent => c"a shared borrow is used as a &mut one",
			Self::Outlived => {
				c"a borrow is invalid, as what lent it was borrowed exclusively, moved out, or freed since: get it again"
			}
		}
    }

    /// The message of the status numbered `n`, for `<prefix>_status_message`.
    pub fn text(n: i32) -> &'static CStr {
        let mut all = Self::ALL.into_iter();
        all.find(|it| *it as i32 == n)
            .map_or(c"an unknown status", Self::c_message)
    }

    /// The holder of the borrow this met, as a check on this thread just failed with it: none
    /// for a status that met no borrow, whatever an earlier check left.
    pub fn holder(self) -> Option<&'static CStr> {
        status_holder().filter(|_| matches!(self, Self::Exclusive | Self::Borrowed))
    }

    /// Abort, naming the function `what`, and the holder of the borrow this met if it is
    /// known, where no caller can take the status.
    #[cold]
    pub fn fail(self, what: &str) -> ! {
        match self.holder() {
            Some(holder) => fail(
                what,
                &format!("{} by {}", self.message(), holder.to_string_lossy()),
            ),
            None => fail(what, self.message()),
        }
    }
}

/// The value of a check, or an abort naming `what` where no caller can take its status.
pub fn check<T>(checked: Result<T, Status>, what: &str) -> T {
    checked.unwrap_or_else(|status| status.fail(what))
}

thread_local! {
    /// The C function whose call or returned value held the borrow this thread's
    /// last failed status met, as a guard's `held_by` named it: null if none did, or none is
    /// known.
    static HOLDER: Cell<*const c_char> = const { Cell::new(std::ptr::null()) };
}

/// What `<prefix>_status_holder` returns: the C function whose call, future, or returned
/// value held the borrow this thread's last failed status met, if one is known, as only a
/// [`Status::Exclusive`] or [`Status::Borrowed`] may.
pub fn status_holder() -> Option<&'static CStr> {
    let holder = HOLDER.get();
    // SAFETY: only `held_by` names a holder, with a C string that is `'static`.
    (!holder.is_null()).then(|| unsafe { CStr::from_ptr(holder) })
}

/// [`status_holder`] as C takes it: null for none.
pub fn status_holder_ptr() -> *const c_char {
    HOLDER.get()
}

/// Fail a C function with `status`: write it through the function's `out`, returning a
/// zeroed value the caller ignores, or abort naming `what` if `out` is null, as a C caller
/// that takes no status passes.
///
/// # Safety
/// `out` is null or points where an `int32_t` goes, and a zeroed `R` is a valid value.
#[cold]
pub unsafe fn failed<R>(out: *mut i32, status: Status, what: &str) -> R {
    // Only a check meeting another's borrow names its holder, which it just did.
    if !matches!(status, Status::Exclusive | Status::Borrowed) {
        HOLDER.set(std::ptr::null());
    }
    if out.is_null() {
        status.fail(what);
    }
    // SAFETY: the caller's contract.
    unsafe {
        out.write(status as i32);
        std::mem::zeroed()
    }
}

/// The number of this runtime's ABI: the layout of every type it shares between libraries and of
/// [`Vtable`], and their contracts. Each library returns it from `<prefix>_std_abi`, which a caller checks once as it
/// loads; a breaking change to any of them bumps it.
pub const ABI: u32 = 1;

/// What every owner of a returned [`Buf`] points at first: the functions of the library
/// that made it, through which any other library in the process frees, shares, or reads
/// it. Each is safe to call on any thread, as a library's own `buf_free` is.
#[repr(C)]
pub struct Vtable {
    /// The [`ABI`] the owning library was built with; the only field a library of another
    /// ABI may read.
    pub abi: u32,
    /// Free the owner, as its library's `buf_free` does.
    pub free: unsafe extern "C" fn(owner: *mut c_void),
    /// A second owner of the same bytes, as its library's `buf_clone` makes.
    pub share: unsafe extern "C" fn(owner: *mut c_void) -> *mut c_void,
    /// The whole buffer the owner holds, still owned by it.
    pub view: unsafe extern "C" fn(owner: *mut c_void) -> Buf,
}

/// This library's owner of a returned buffer: its vtable, then the bytes, and once a
/// `snek_ref` borrows them, the lender node that borrow names.
#[repr(C)]
struct Owner {
    vtable: &'static Vtable,
    bytes: bytes::Bytes,
    /// Made by the first `<prefix>_buf_as_ref`, so a buffer no borrow names takes no node.
    node: OnceLock<&'static Node>,
}

/// This library's vtable, a `static` so that its address, which tells an owner of this
/// library from another's, is one.
static VTABLE: Vtable = Vtable {
    abi: ABI,
    free: owner_free,
    share: owner_share,
    view: owner_view,
};

impl Owner {
    fn new(bytes: bytes::Bytes) -> *mut c_void {
        Box::into_raw(Box::new(Self {
            vtable: &VTABLE,
            bytes,
            node: OnceLock::new(),
        }))
        .cast()
    }

    /// The node a borrow of its bytes names. Its bytes never change while it lives, so only
    /// its drop, as the buffer is freed or moved into a call, ends a borrow.
    fn node(&self) -> &'static Node {
        self.node.get_or_init(Node::make)
    }

    /// The owner `owner` points at, if this library made it; else its library's vtable.
    ///
    /// # Safety
    /// `owner` came from some library's `Buf`, and is not yet freed.
    unsafe fn of<'a>(owner: *mut c_void, what: &str) -> Result<&'a Self, &'static Vtable> {
        if owner.addr() & 1 != 0 {
            fail(what, "a copy-only string cannot be shared, lent or taken");
        }
        // SAFETY: the caller's contract: every owner starts with a pointer to its vtable.
        let vtable = unsafe { *owner.cast::<*const Vtable>() };
        if std::ptr::eq(vtable, &VTABLE) {
            // SAFETY: this library's, so an `Owner`.
            return Ok(unsafe { &*owner.cast::<Self>() });
        }
        // Only the ABI number is read before it matches: another ABI's vtable may be shorter.
        // SAFETY: every ABI's vtable starts with its number.
        let abi = unsafe { vtable.cast::<u32>().read() };
        if abi != ABI {
            fail(
                what,
                &format!("a buffer's library has std ABI {abi}, and this one {ABI}"),
            );
        }
        // SAFETY: a vtable of this ABI, which lives as long as its library.
        Err(unsafe { &*vtable })
    }
}

impl Drop for Owner {
    fn drop(&mut self) {
        if let Some(node) = self.node.get() {
            // No use holds the bytes as their owner goes, as none races a free.
            if node.borrow.take(&TABLE, TAKEN).is_err() {
                fail(
                    "a buffer's owner",
                    "it was freed or moved into a call while a use of a snek_ref of it held it",
                );
            }
            // SAFETY: the lock is taken, and the owner going was the node's one holder.
            unsafe { node.free() };
        }
    }
}

unsafe extern "C" fn owner_free(owner: *mut c_void) {
    // SAFETY: the vtable's contract: an owner of this library, freed once.
    drop(unsafe { Box::from_raw(owner.cast::<Owner>()) });
}

unsafe extern "C" fn owner_share(owner: *mut c_void) -> *mut c_void {
    // SAFETY: the vtable's contract: an owner of this library, not yet freed.
    Owner::new(unsafe { &*owner.cast::<Owner>() }.bytes.clone())
}

/// Where an empty buffer or array Rust hands a caller points: a real address, never the
/// dangling one an empty slice has, which a garbage collector scanning the caller's stack, as
/// Go's does, rejects as no pointer at all. Aligned for any element.
#[repr(align(16))]
struct Empty([u8; 16]);

static EMPTY: Empty = Empty([0; 16]);

/// The address of `items` that Rust hands a caller: [`EMPTY`]'s where there are none.
fn address<T>(items: &[T]) -> *const T {
    match items.is_empty() {
        true => (&raw const EMPTY).cast(),
        false => items.as_ptr(),
    }
}

unsafe extern "C" fn owner_view(owner: *mut c_void) -> Buf {
    // SAFETY: the vtable's contract: an owner of this library, not yet freed.
    let bytes = &unsafe { &*owner.cast::<Owner>() }.bytes;
    Buf {
        ptr: address(bytes),
        len: bytes.len(),
        owner,
    }
}

/// Another library's owner, held by a `Bytes` that frees it through its vtable once the
/// last of them drops.
struct Foreign {
    owner: *mut c_void,
    free: unsafe extern "C" fn(*mut c_void),
    ptr: *const u8,
    len: usize,
}

// SAFETY: a vtable's functions run on any thread, and the bytes never change while owned.
unsafe impl Send for Foreign {}

impl AsRef<[u8]> for Foreign {
    fn as_ref(&self) -> &[u8] {
        match self.len {
            0 => &[],
            // SAFETY: the owner's bytes, which live until it is freed.
            len => unsafe { std::slice::from_raw_parts(self.ptr, len) },
        }
    }
}

impl Drop for Foreign {
    fn drop(&mut self) {
        // SAFETY: the owner is this one's, freed once.
        unsafe { (self.free)(self.owner) }
    }
}

/// Bytes across the ABI. Returned, an owned buffer the caller frees once. Passed in by
/// value, one with an owner is Rust's, which it takes without a copy, through the owner's
/// [`Vtable`] when another library made it, and one without is a view it copies or borrows
/// for the call; behind a pointer, as an array's items are, it is only read. A null `ptr`
/// is `None`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Buf {
    pub ptr: *const u8,
    pub len: usize,
    pub owner: *mut c_void,
}

impl Buf {
    pub const NONE: Self = Self {
        ptr: std::ptr::null(),
        len: 0,
        owner: std::ptr::null_mut(),
    };

    pub fn is_none(&self) -> bool {
        self.ptr.is_null()
    }

    /// The bytes a caller passed in, which it keeps, borrowed no longer than the buffer
    /// is, so nothing kept past the call can hold them.
    ///
    /// # Safety
    /// `ptr` points at `len` readable bytes while `self` lives.
    pub unsafe fn bytes(&self, what: &str) -> &[u8] {
        match (self.ptr.is_null(), self.len) {
            (_, 0) => &[],
            (true, _) => fail(what, "a buffer has a length but no pointer"),
            // SAFETY: the caller's contract.
            (false, len) => unsafe { std::slice::from_raw_parts(self.ptr, len) },
        }
    }

    /// Take an owned buffer or share its range when the caller keeps it. Copy a view.
    ///
    /// # Safety
    /// As [`Self::bytes`]. Any non-null owner came from a library's [`Self::owned`] and is live for the call. With `take`, nothing
    /// else frees that owner.
    pub unsafe fn bytes_in(self, what: &str, take: bool) -> bytes::Bytes {
        if self.owner.is_null() {
            // SAFETY: the caller lends readable bytes for the call.
            return bytes::Bytes::copy_from_slice(unsafe { self.bytes(what) });
        }
        if take {
            // SAFETY: the caller transfers this owner.
            return unsafe { self.take(what) };
        }
        // SAFETY: the caller keeps the owner live through this read.
        self.range(unsafe { self.shared(what) }, what)
    }

    /// As [`Self::bytes_in`], as a `Vec`, which reuses an owner's allocation it alone holds.
    ///
    /// # Safety
    /// As [`Self::bytes_in`].
    pub unsafe fn vec_in(self, what: &str, take: bool) -> Vec<u8> {
        match take && !self.owner.is_null() {
            // SAFETY: the caller's contract.
            true => Vec::from(unsafe { self.take(what) }),
            // SAFETY: the caller's contract.
            false => unsafe { self.bytes(what) }.to_vec(),
        }
    }

    /// As [`Self::vec_in`], checked to be UTF-8.
    ///
    /// # Safety
    /// As [`Self::bytes_in`].
    pub unsafe fn string_in(self, what: &str, take: bool) -> String {
        // SAFETY: the caller's contract.
        let bytes = unsafe { self.vec_in(what, take) };
        match String::from_utf8(bytes) {
            Ok(s) => s,
            Err(_) => fail(what, "a string is not UTF-8"),
        }
    }

    /// The bytes a caller passed in for the call alone: taken where it has an owner, which
    /// they free after, else borrowed.
    ///
    /// # Safety
    /// As [`Self::bytes_in`] taking.
    pub unsafe fn hold<'a>(self, what: &str) -> Hold<'a> {
        match !self.owner.is_null() {
            // SAFETY: the caller's contract; a view lives as long as the call.
            false => Hold::Lent(unsafe {
                std::slice::from_raw_parts(self.bytes(what).as_ptr(), self.len)
            }),
            // SAFETY: the caller's contract.
            true => Hold::Owned(unsafe { self.take(what) }),
        }
    }

    /// The bytes an owned buffer holds, taken from its owner: `ptr` and `len` may be any
    /// range of them, as a caller slices a buffer Rust returned. Another library's stay in
    /// place, freed through its vtable once the last `Bytes` sharing them drops.
    ///
    /// # Safety
    /// `owner` came from some library's [`Self::owned`], and is freed by nothing else.
    unsafe fn take(self, what: &str) -> bytes::Bytes {
        // SAFETY: the caller's contract.
        let bytes = match unsafe { Owner::of(self.owner, what) } {
            Ok(_) => {
                // SAFETY: this library's, taken once.
                let mut owner = unsafe { Box::from_raw(self.owner.cast::<Owner>()) };
                std::mem::take(&mut owner.bytes)
            }
            Err(vtable) => {
                // SAFETY: the caller's contract.
                let whole = unsafe { (vtable.view)(self.owner) };
                bytes::Bytes::from_owner(Foreign {
                    owner: self.owner,
                    free: vtable.free,
                    ptr: whole.ptr,
                    len: whole.len,
                })
            }
        };
        self.range(bytes, what)
    }

    /// The caller may have narrowed the buffer while its owner still spans all the bytes.
    fn range(self, bytes: bytes::Bytes, what: &str) -> bytes::Bytes {
        let start = (self.ptr as usize).wrapping_sub(bytes.as_ptr() as usize);
        match self.len {
            0 => bytes::Bytes::new(),
            // Whole, as is: a slice of bytes made from a `Vec` would allocate to share them.
            len if start == 0 && len == bytes.len() => bytes,
            _ if start <= bytes.len() && self.len <= bytes.len() - start => {
                bytes.slice(start..start + self.len)
            }
            _ => fail(what, "a buffer's bytes are not its owner's"),
        }
    }

    /// A second owner of an owned buffer's bytes, sharing them: what a caller passes Rust
    /// while it keeps the buffer.
    ///
    /// # Safety
    /// `owner` came from some library's [`Self::owned`], and is not yet freed.
    pub unsafe fn share(self, what: &str) -> Self {
        if self.owner.is_null() {
            fail(what, "a buffer has no owner to share");
        }
        // SAFETY: the caller's contract.
        let owner = match unsafe { Owner::of(self.owner, what) } {
            Ok(owner) => Owner::new(owner.bytes.clone()),
            // SAFETY: the caller's contract.
            Err(vtable) => unsafe { (vtable.share)(self.owner) },
        };
        Self { owner, ..self }
    }

    /// The whole of the bytes an owned buffer's owner holds, shared with it, which stays the
    /// caller's.
    ///
    /// # Safety
    /// As [`Self::share`].
    pub unsafe fn shared(&self, what: &str) -> bytes::Bytes {
        // SAFETY: the caller's contract.
        match unsafe { Owner::of(self.owner, what) } {
            Ok(owner) => owner.bytes.clone(),
            // SAFETY: the caller's contract; the second owner is the `Bytes`'.
            Err(_) => unsafe { Self::of_owner(self.share(what).owner).take(what) },
        }
    }

    /// The string a caller passed in, which it keeps.
    ///
    /// # Safety
    /// As [`Self::bytes`].
    pub unsafe fn str(&self, what: &str) -> &str {
        // SAFETY: the caller's contract.
        let bytes = unsafe { self.bytes(what) };
        match std::str::from_utf8(bytes) {
            Ok(s) => s,
            Err(_) => fail(what, "a string is not UTF-8"),
        }
    }

    /// A view of bytes Rust keeps, for a callback to read during its call.
    pub fn view(bytes: &[u8]) -> Self {
        Self {
            ptr: address(bytes),
            len: bytes.len(),
            owner: std::ptr::null_mut(),
        }
    }

    /// Bytes handed to the caller, which frees them.
    pub fn owned(bytes: bytes::Bytes) -> Self {
        let ptr = address(&bytes);
        let len = bytes.len();
        let owner = Owner::new(bytes);
        Self { ptr, len, owner }
    }

    pub fn string(string: String) -> Self {
        Self::owned(string.into())
    }

    pub fn vec(vec: Vec<u8>) -> Self {
        Self::owned(vec.into())
    }

    /// The buffer `owner` holds, as [`Self::owned`] returned it.
    ///
    /// # Safety
    /// `owner` came from some library's [`Self::owned`], and is not yet freed.
    pub unsafe fn of_owner(owner: *mut c_void) -> Self {
        // SAFETY: the caller's contract.
        match unsafe { Owner::of(owner, "of_owner") } {
            Ok(own) => Self {
                ptr: address(&own.bytes),
                len: own.bytes.len(),
                owner,
            },
            // SAFETY: the caller's contract.
            Err(vtable) => unsafe { (vtable.view)(owner) },
        }
    }

    /// A `&[u8]` of an owned buffer's bytes, `ptr` and `len` any range of them as a caller
    /// slices one, naming its owner, so a use after the buffer is freed or moved into a call
    /// fails with [`Status::Outlived`]: what `<prefix>_buf_as_ref` makes.
    ///
    /// # Safety
    /// `owner` is null or came from some library's [`Self::owned`], and is not yet freed.
    pub unsafe fn lend(self, what: &str) -> BytesRef {
        if self.owner.is_null() {
            fail(
                what,
                "a buffer with no owner lends no snek_ref: copy it with buf_copy first",
            );
        }
        // SAFETY: the caller's contract.
        let Ok(owner) = (unsafe { Owner::of(self.owner, what) }) else {
            fail(
                what,
                "a buffer another library made lends no snek_ref here: copy it with buf_copy first",
            )
        };
        let start = (self.ptr as usize).wrapping_sub(owner.bytes.as_ptr() as usize);
        let ptr = match self.len {
            0 => address::<u8>(&[]),
            len if start <= owner.bytes.len() && len <= owner.bytes.len() - start => self.ptr,
            _ => fail(what, "a buffer's bytes are not its owner's"),
        };
        BytesRef {
            raw: Ref::new(ptr.cast(), self.len, owner.node().lend()),
        }
    }

    /// A `&str` of an owned buffer's bytes, as [`Self::lend`] makes a `&[u8]`, checked to be
    /// UTF-8 here, once, so no use checks them again: what `<prefix>_str_as_ref` makes.
    ///
    /// # Safety
    /// As [`Self::lend`].
    pub unsafe fn lend_str(self, what: &str) -> StrRef {
        // SAFETY: the caller's contract.
        let bytes = unsafe { self.lend(what) };
        // SAFETY: `lend` checked the range is the owner's, which the caller's contract keeps.
        let text = unsafe { std::slice::from_raw_parts(bytes.raw.ptr.cast::<u8>(), bytes.raw.len) };
        if std::str::from_utf8(text).is_err() {
            fail(what, "a string is not UTF-8");
        }
        StrRef { bytes }
    }

    /// Free a buffer Rust returned, through its library's vtable; a view or `None` frees
    /// nothing.
    ///
    /// # Safety
    /// A view, or a buffer from some library's [`Self::owned`], freed once.
    pub unsafe fn free(self) {
        if self.owner.is_null() {
            return;
        }
        // SAFETY: the caller's contract.
        match unsafe { Owner::of(self.owner, "buf_free") } {
            // SAFETY: the caller's contract.
            Ok(_) => drop(unsafe { Box::from_raw(self.owner.cast::<Owner>()) }),
            // SAFETY: the caller's contract.
            Err(vtable) => unsafe { (vtable.free)(self.owner) },
        }
    }
}

/// Bytes passed in for a call: a view borrowed for it, or a buffer Rust took, freed after.
pub enum Hold<'a> {
    Lent(&'a [u8]),
    Owned(bytes::Bytes),
}

impl Hold<'_> {
    pub fn bytes(&self) -> &[u8] {
        match self {
            Self::Lent(bytes) => bytes,
            Self::Owned(bytes) => bytes,
        }
    }

    pub fn str(&self, what: &str) -> &str {
        match std::str::from_utf8(self.bytes()) {
            Ok(s) => s,
            Err(_) => fail(what, "a string is not UTF-8"),
        }
    }
}

/// `u128`, as its two halves.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct U128 {
    pub lo: u64,
    pub hi: u64,
}

impl U128 {
    pub fn lift(self) -> u128 {
        u128::from(self.hi) << 64 | u128::from(self.lo)
    }

    pub fn lower(v: u128) -> Self {
        Self {
            lo: v as u64,
            hi: (v >> 64) as u64,
        }
    }
}

/// `Vec<T>` across the ABI, as an array of its elements' C values. Passed in, a view Rust
/// copies each element out of and never frees. Returned, an array the caller frees once,
/// with what its first `len` elements hold. A null `ptr` is `None`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct List<T> {
    pub ptr: *const T,
    pub len: usize,
    pub owner: *mut c_void,
}

impl<T: Copy> List<T> {
    pub const NONE: Self = Self {
        ptr: std::ptr::null(),
        len: 0,
        owner: std::ptr::null_mut(),
    };

    pub fn is_none(&self) -> bool {
        self.ptr.is_null()
    }

    /// The elements a caller passed in, which it keeps.
    ///
    /// # Safety
    /// `ptr` points at `len` readable elements while `self` lives.
    pub unsafe fn items(&self, what: &str) -> &[T] {
        match (self.ptr.is_null(), self.len) {
            (_, 0) => &[],
            (true, _) => fail(what, "an array has a length but no pointer"),
            // SAFETY: the caller's contract.
            (false, len) => unsafe { std::slice::from_raw_parts(self.ptr, len) },
        }
    }

    /// Elements handed to the caller, which frees them.
    pub fn owned(items: Vec<T>) -> Self {
        let items = Box::new(items);
        Self {
            ptr: address(&items),
            len: items.len(),
            owner: Box::into_raw(items).cast(),
        }
    }

    /// Free an array Rust returned, after `each` frees what each of its first `len`
    /// elements holds: a binding that took the elements frees the array with `len` 0.
    ///
    /// # Safety
    /// `owner` is null or came from [`Self::owned`], and is freed once.
    pub unsafe fn free(self, what: &str, each: impl Fn(T)) {
        if self.owner.is_null() {
            return;
        }
        // SAFETY: the caller's contract.
        let items = unsafe { Box::from_raw(self.owner.cast::<Vec<T>>()) };
        if !std::ptr::eq(self.ptr, address(&items)) || self.len > items.len() {
            fail(what, "an array is not as Rust returned it");
        }
        items[..self.len].iter().copied().for_each(each);
    }
}

/// Columns of [`TABLE`]: threads borrowing at once before two share one.
const COLUMNS: usize = 64;
/// Rows of [`TABLE`]: handles one thread borrows at once before two share a slot.
const ROWS: usize = 64;

#[repr(align(64))]
struct Slots([AtomicUsize; COLUMNS * ROWS]);

static SLOTS: Slots = Slots([const { AtomicUsize::new(0) }; COLUMNS * ROWS]);
/// Where shared borrows of contended handles go instead of their counts.
static TABLE: Table<'static> = Table::new(&SLOTS.0, ROWS);

/// Wait for another thread to finish a step of a handle's borrow check, which runs no code
/// but the check's: spinning briefly, then yielding in case that thread is descheduled.
fn relax(spins: &mut u32) {
    match *spins < 64 {
        true => std::hint::spin_loop(),
        false => std::thread::yield_now(),
    }
    *spins += 1;
}

/// How many lender nodes a thread takes from the shared pool at once, which it makes as many
/// of when the pool is empty.
const NODES: usize = 32;

/// This thread's column of [`TABLE`]: threads take them in turn, so no two of the first
/// [`COLUMNS`] share one. A thread past its thread locals' teardown takes the first.
fn column() -> usize {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    thread_local!(static COLUMN: std::cell::Cell<usize> = const { std::cell::Cell::new(usize::MAX) });
    COLUMN
        .try_with(|column| {
            if column.get() == usize::MAX {
                column.set(NEXT.fetch_add(1, Ordering::Relaxed) % COLUMNS);
            }
            column.get()
        })
        .unwrap_or(0)
}

/// A handle of a `Copy` value that nothing borrows for longer than a call, so no use of it is checked.
pub struct Plain<T>(std::marker::PhantomData<T>);

impl<T: Copy + Send + Sync + 'static> Plain<T> {
    /// Own a copy until the caller frees its handle.
    pub fn new(value: T) -> *const c_void {
        Arc::into_raw(Arc::new(value)).cast()
    }

    /// Read a live handle for this call.
    ///
    /// # Safety
    /// The handle came from this type and stays live for the borrow.
    pub unsafe fn peek<'a>(handle: *const c_void, what: &str) -> Peek<'a, T> {
        if handle.is_null() {
            fail(what, "a handle is null");
        }
        // SAFETY: the caller keeps this Arc count alive.
        Peek(unsafe { &*handle.cast::<T>() })
    }

    /// Release the caller's count.
    ///
    /// # Safety
    /// The handle is null or a live handle of this type, released once.
    pub unsafe fn free(handle: *const c_void) {
        if !handle.is_null() {
            // SAFETY: the caller returns the count from `new` exactly once.
            drop(unsafe { Arc::from_raw(handle.cast::<T>()) });
        }
    }
}

/// A value behind a handle: shared through an `Arc`, and borrowed as Rust borrows it, with
/// the borrow checked at run time by its [`Node`]. A value that is not `Sync` is borrowed by one
/// call at a time.
pub struct Object<T> {
    /// The value's borrow state, which outlives the handle, so a borrow lent from the value
    /// fails once it is gone rather than reading it.
    node: &'static Node,
    value: UnsafeCell<MaybeUninit<T>>,
    /// For a value a call returned borrowing another handle's value, that borrow, given back
    /// only once the value dropped. Touched only by what holds the value as [`TAKEN`], or by the
    /// last reference's drop.
    loan: UnsafeCell<Option<Loan>>,
}

/// What a value that Rust returned borrows, given back once the last value sharing it drops, as
/// clones of a borrowing value share their borrow in Rust.
#[derive(Clone)]
pub struct Loan(#[expect(dead_code, reason = "held for its drop")] Arc<dyn Send + Sync>);

impl Loan {
    /// A loan of what `lender` holds: a [`SharedArc`] or a [`Kept`].
    pub fn new(lender: impl Send + Sync + 'static) -> Self {
        Self(Arc::new(lender))
    }
}

/// A value of the caller's that Rust copied, for a returned value to borrow: it stays where it is until this drops.
pub struct Kept<T: ?Sized>(std::ptr::NonNull<T>);

// SAFETY: it owns the value, as a `Box` does.
unsafe impl<T: ?Sized + Send> Send for Kept<T> {}
// SAFETY: as above.
unsafe impl<T: ?Sized + Sync> Sync for Kept<T> {}

impl<T: ?Sized> Kept<T> {
    pub fn new(value: impl Into<Box<T>>) -> Self {
        Self(std::ptr::NonNull::from(Box::leak(value.into())))
    }

    /// The value, borrowed for as long as the caller says.
    ///
    /// # Safety
    /// The borrow ends before this drops.
    pub unsafe fn lent<'a>(&self) -> &'a T {
        // SAFETY: it lives until this drops, by the caller's contract after the borrow.
        unsafe { self.0.as_ref() }
    }
}

impl<T: ?Sized> Drop for Kept<T> {
    fn drop(&mut self) {
        // SAFETY: `new` leaked it, and nothing borrows it any more.
        drop(unsafe { Box::from_raw(self.0.as_ptr()) });
    }
}

/// What a shared borrow of a handle took, to give back: whether it went to the table, above
/// the column of the thread that put it there. One word, so a borrow comes back in registers.
#[derive(Clone, Copy)]
pub struct Ticket(usize);

impl Ticket {
    fn new(column: usize, listed: bool) -> Self {
        Self((column % COLUMNS) << 1 | usize::from(listed))
    }

    fn column(self) -> usize {
        self.0 >> 1
    }

    fn listed(self) -> bool {
        self.0 & 1 != 0
    }
}

/// Whether the process is exiting on Windows, whose `ExitProcess` ends every other thread,
/// wherever it was, before running the exiting thread's thread-local destructors: a lock one
/// of those threads held stays held, so that teardown takes none. Not as a library unloads,
/// nor as a thread exits alone, whose teardown cleans up as ever.
#[cfg(windows)]
fn exiting() -> bool {
    // raw-dylib, so a static library of the export names no system library std's do not.
    // x86 imports it by its bare name, as ntdll exports it, not stdcall's decorated one.
    #[cfg_attr(not(target_arch = "x86"), link(name = "ntdll", kind = "raw-dylib"))]
    #[cfg_attr(
        target_arch = "x86",
        link(name = "ntdll", kind = "raw-dylib", import_name_type = "undecorated")
    )]
    unsafe extern "system" {
        /// True once `ExitProcess` began the loader's shutdown, as a `DLL_PROCESS_DETACH`
        /// whose reserved argument is not null says.
        fn RtlDllShutdownInProgress() -> u8;
    }
    // SAFETY: it takes nothing, and only reads the loader's state.
    unsafe { RtlDllShutdownInProgress() != 0 }
}

/// Whether the process is exiting where its other threads may have ended holding a lock:
/// never here, where no exit ends a thread before another's teardown.
#[cfg(not(windows))]
#[inline(always)]
const fn exiting() -> bool {
    false
}

// SAFETY: the value moves between threads only by a move out or an exclusive borrow, and is
// shared across threads only by `borrow` and `borrow_arc`, which require `Sync`.
unsafe impl<T: Send> Send for Object<T> {}
// SAFETY: as above.
unsafe impl<T: Send> Sync for Object<T> {}

impl Node {
    /// Borrow the value shared.
    fn acquire(&self) -> Result<Ticket, Status> {
        let mut column = 0;
        let listed = (self.borrow)
            .share(&TABLE, || {
                column = self::column();
                column
            })
            .map_err(|status| self.met(status))?;
        Ok(Ticket::new(column, listed))
    }

    /// End a shared borrow.
    #[inline(always)]
    fn release(&self, ticket: Ticket) {
        (self.borrow).unshare(&TABLE, ticket.column(), ticket.listed());
    }

    /// What a borrow lent from the value now names, as the caller holds it.
    #[inline(always)]
    fn lend(&'static self) -> Lend {
        Lend {
            node: self,
            state: self.publish(),
        }
    }

    /// [`Self::acquire`], inlined as far as taking the count when no borrow contends for it. A direct use of the value, so it ends
    /// the value's `&mut` loan, as using a lender does under Rust's non-lexical lifetimes.
    #[inline(always)]
    fn shared(&self) -> Result<Ticket, Status> {
        if self.borrow.count() {
            let ticket = Ticket::new(0, false);
            if !self.loaned() {
                return Ok(ticket);
            }
            return self.end_loan(ticket);
        }
        self.shared_slow()
    }

    #[inline(never)]
    fn shared_slow(&self) -> Result<Ticket, Status> {
        let ticket = self.acquire()?;
        self.end_loan(ticket)
    }

    /// End the loan of a value lent mutably, which `ticket` borrows, or give that borrow back. Out
    /// of line, so each export's borrow inlines only a load to see no loan.
    #[cold]
    #[inline(never)]
    fn end_loan(&self, ticket: Ticket) -> Result<Ticket, Status> {
        (self.touch().map_err(unnamed)).inspect_err(|_| self.release(ticket))?;
        Ok(ticket)
    }

    /// `status`, which a check of this value failed with, reported with the holder of the
    /// borrow it met, for `<prefix>_status_holder` to name.
    #[cold]
    fn met(&self, status: Status) -> Status {
        if matches!(status, Status::Exclusive | Status::Borrowed) {
            HOLDER.set(self.holder.load(Ordering::Relaxed));
        }
        status
    }
}

/// `status`, which a check met a borrow with that no node names the holder of, as a use
/// through a `&mut` loan is: so `<prefix>_status_holder` names none rather
/// than an earlier failure's.
#[cold]
fn unnamed(status: Status) -> Status {
    if matches!(status, Status::Exclusive | Status::Borrowed) {
        HOLDER.set(std::ptr::null());
    }
    status
}

impl<T> Object<T> {
    /// A new handle owning `value`, which may outlive any borrow, so `value` holds none.
    pub fn new(value: T) -> *const c_void
    where
        T: 'static,
    {
        Self::holding(value, None)
    }

    /// A new handle owning `value`, which holds `loan`, the borrow of another handle's value it
    /// was returned borrowing: given back once `value` drops, or by [`Self::end`] once a call
    /// that took it returned.
    pub fn holding(value: T, loan: Option<Loan>) -> *const c_void
    where
        T: 'static,
    {
        Arc::into_raw(Arc::new(Self {
            node: Node::make(),
            value: UnsafeCell::new(MaybeUninit::new(value)),
            loan: UnsafeCell::new(loan),
        }))
        .cast()
    }

    fn value(&self) -> *mut T {
        self.value.get().cast()
    }

    /// # Safety
    /// `handle` is null or a live handle of this type.
    unsafe fn get<'a>(handle: *const c_void, what: &str) -> &'a Self {
        if handle.is_null() {
            fail(what, "a handle is null");
        }
        // SAFETY: the caller's contract.
        unsafe { &*handle.cast::<Self>() }
    }

    /// Take the value from no borrow to `to`, as an exclusive borrow or a move does.
    fn acquire(&self, to: usize) -> Result<(), Status> {
        (self.node.borrow)
            .take(&TABLE, to)
            .map_err(|status| self.node.met(status))
    }

    /// Borrow the value shared for a call.
    ///
    /// # Safety
    /// `handle` is a live handle of this type, kept alive through the borrow.
    #[inline(always)]
    pub unsafe fn borrow<'a>(handle: *const c_void, what: &str) -> Result<Shared<'a, T>, Status>
    where
        T: Sync,
    {
        // SAFETY: the caller's contract.
        let object = unsafe { Self::get(handle, what) };
        let ticket = object.node.shared()?;
        Ok(Shared { object, ticket })
    }

    /// Borrow the value shared for a call, uncounted: no export borrows a value of its type
    /// exclusively, moves it out, or lends it, and it is `Sync`, so no borrow can conflict
    /// with this one, which costs no atomic operation.
    ///
    /// # Safety
    /// As [`Self::borrow`], for such a type alone.
    pub unsafe fn peek<'a>(handle: *const c_void, what: &str) -> Peek<'a, T>
    where
        T: Sync,
    {
        // SAFETY: the caller's contract.
        Peek(unsafe { &*Self::get(handle, what).value() })
    }

    /// Borrow a value that is not `Sync` shared for a call: for one call at a time, whatever its thread. It ends no borrow lent
    /// from the value but a `&mut` one, as any shared use does.
    ///
    /// # Safety
    /// As [`Self::borrow`].
    pub unsafe fn borrow_alone<'a>(
        handle: *const c_void,
        what: &str,
    ) -> Result<Exclusive<'a, T>, Status> {
        // SAFETY: the caller's contract.
        let alone = unsafe { Self::borrow_mut(handle, what) }?;
        alone.object.node.touch()?;
        Ok(alone)
    }

    /// Borrow the value exclusively for a call.
    ///
    /// # Safety
    /// As [`Self::borrow`].
    pub unsafe fn borrow_mut<'a>(
        handle: *const c_void,
        what: &str,
    ) -> Result<Exclusive<'a, T>, Status> {
        // SAFETY: the caller's contract.
        let object = unsafe { Self::get(handle, what) };
        object.acquire(EXCLUSIVE)?;
        Ok(Exclusive {
            object,
            changed: false,
            loan: None,
        })
    }

    /// Borrow the value shared for as long as a returned value holds it, keeping the handle alive.
    ///
    /// # Safety
    /// `handle` is a live handle of this type.
    pub unsafe fn borrow_arc(handle: *const c_void, what: &str) -> Result<SharedArc<T>, Status>
    where
        T: Sync,
    {
        // SAFETY: the caller's contract.
        let object = unsafe { Self::get(handle, what) };
        let ticket = object.node.shared()?;
        // SAFETY: as above.
        let object = unsafe { Self::arc(handle, what) };
        Ok(SharedArc {
            object,
            ticket,
            holder: None,
        })
    }

    /// # Safety
    /// `handle` is a live handle of this type.
    unsafe fn arc(handle: *const c_void, what: &str) -> Arc<Self> {
        // SAFETY: the caller's contract.
        unsafe { Self::get(handle, what) };
        let ptr = handle.cast::<Self>();
        // SAFETY: a live handle holds a count, so one more keeps it alive.
        unsafe {
            Arc::increment_strong_count(ptr);
            Arc::from_raw(ptr)
        }
    }

    /// Reserve the value to move out once every other check of the call passed, which
    /// [`Self::taken`] then does: `takes` gives it back if the call fails first.
    ///
    /// # Safety
    /// As [`Self::borrow`], kept alive until `takes` commits or drops.
    pub unsafe fn reserve<'a>(
        handle: *const c_void,
        takes: &mut Takes<'a>,
        what: &str,
    ) -> Result<(), Status> {
        // SAFETY: the caller's contract.
        let object = unsafe { Self::get(handle, what) };
        object.acquire(RESERVED)?;
        // SAFETY: the state outlives `takes`, by the caller's contract; a pointer to it,
        // so the value's type need not.
        takes.push(&object.node.borrow);
        Ok(())
    }

    /// Give back the borrow a value moved out held, now that the call it moved into returned, and
    /// the value with it.
    ///
    /// # Safety
    /// `handle` is a live handle of this type whose value such a call moved out.
    pub unsafe fn end(handle: *const c_void) {
        // SAFETY: the caller's contract: TAKEN excludes every other use of the loan.
        drop(unsafe { (*(*handle.cast::<Self>()).loan.get()).take() });
    }

    /// Borrow a `Copy` value shared until `takes` drops, so [`Self::held`] copies it out
    /// once the call's moves commit, and no check after them can fail. A `Copy` type has no
    /// `Cell` in it, so any number of threads may copy one that isn't `Sync`.
    ///
    /// # Safety
    /// As [`Self::reserve`].
    pub unsafe fn hold<'a>(
        handle: *const c_void,
        takes: &mut Takes<'a>,
        what: &str,
    ) -> Result<(), Status>
    where
        T: Copy,
    {
        // SAFETY: the caller's contract.
        let node = unsafe { Self::get(handle, what) }.node;
        takes.held.push((node, node.shared()?));
        Ok(())
    }

    /// A copy of the value [`Self::hold`] borrowed.
    ///
    /// # Safety
    /// It borrowed `handle`'s value into a `Takes` not yet dropped.
    pub unsafe fn held(handle: *const c_void) -> T
    where
        T: Copy,
    {
        // SAFETY: the caller's contract: the borrow excludes every write.
        unsafe { *(*handle.cast::<Self>()).value() }
    }

    /// Move out the value [`Self::reserve`] reserved for a call whose `Takes` committed, leaving
    /// the handle to be freed.
    ///
    /// # Safety
    /// It did so for `handle`'s value, and no other read moves it out.
    pub unsafe fn taken(handle: *const c_void) -> T {
        // SAFETY: the caller's contract.
        let object = unsafe { &*handle.cast::<Self>() };
        object.node.bump();
        // SAFETY: TAKEN excludes every other access, and the value is never read again.
        unsafe { (*object.value.get()).assume_init_read() }
    }

    /// Drop the value now, as a move out would, leaving the handle to be freed. A later use fails
    /// as moved, as Rust refuses a use after a drop. It fails, changing nothing, while a call or
    /// returned value borrows the value or a call reserved it to move out, and does nothing once
    /// the value is gone.
    ///
    /// # Safety
    /// As [`Self::borrow`].
    pub unsafe fn close(handle: *const c_void, what: &str) -> Result<(), Status> {
        // SAFETY: the caller's contract.
        let object = unsafe { Self::get(handle, what) };
        match object.acquire(TAKEN) {
            Ok(()) => {}
            Err(Status::Moved) => return Ok(()),
            Err(status) => return Err(status),
        }
        object.node.bump();
        // SAFETY: TAKEN excludes every other access to the loan.
        let loan = unsafe { (*object.loan.get()).take() };
        // SAFETY: TAKEN excludes every other access, and `Drop` skips a taken value.
        drop(unsafe { (*object.value.get()).assume_init_read() });
        drop(loan);
        Ok(())
    }

    /// Release the caller's handle.
    ///
    /// # Safety
    /// `handle` is null or a live handle of this type, released once.
    pub unsafe fn free(handle: *const c_void) {
        if !handle.is_null() {
            // SAFETY: the caller's contract.
            let object = unsafe { Arc::from_raw(handle.cast::<Self>()) };
            // A returned value may still hold the value, but no handle lent from it outlives C's.
            object.node.bump();
            drop(object);
        }
    }
}

impl<T> Drop for Object<T> {
    fn drop(&mut self) {
        let node = self.node;
        // Whether the value is still here: not closed or moved out. No use
        // holds it as its last handle goes, as none races a free.
        let here = match node.borrow.take(&TABLE, TAKEN) {
            Ok(()) => true,
            Err(Status::Moved) => false,
            Err(_) => fail(
                std::any::type_name::<T>(),
                "a handle was freed while a use held it",
            ),
        };
        // SAFETY: the lock is taken, and this handle was the node's last holder.
        unsafe { node.free() };
        // `loan` is given back after this, once the value dropped.
        if here {
            // SAFETY: the last reference is gone, and the value is its own and never taken.
            unsafe { self.value.get_mut().assume_init_drop() };
        }
    }
}

/// The values a call reserved to move out, given back unless it commits: so a call whose
/// later check fails moved nothing. A call's first few allocate nothing. It also holds the
/// `Copy` values the call copies out borrowed until it drops, after they are copied.
#[derive(Default)]
pub struct Takes<'a> {
    first: [Option<&'a Borrow>; 2],
    rest: Vec<&'a Borrow>,
    held: Vec<(&'static Node, Ticket)>,
}

impl<'a> Takes<'a> {
    fn push(&mut self, state: &'a Borrow) {
        match self.first.iter_mut().find(|slot| slot.is_none()) {
            Some(slot) => *slot = Some(state),
            None => self.rest.push(state),
        }
    }

    /// Mark every value reserved moved out, for the call to move out.
    pub fn commit(&mut self) {
        for state in self
            .first
            .iter_mut()
            .filter_map(Option::take)
            .chain(self.rest.drain(..))
        {
            state.set(TAKEN);
        }
    }
}

impl Drop for Takes<'_> {
    fn drop(&mut self) {
        for state in self.first.iter().flatten().chain(&self.rest) {
            state.set(0);
        }
        for (node, ticket) in self.held.drain(..) {
            node.release(ticket);
        }
    }
}

/// Frees the buffers C handed Rust in arguments a call has not lifted yet, unless the call
/// lifts them: so a call a check refuses leaks none of what it was given.
pub struct Unlifted<F: FnOnce()>(Option<F>);

impl<F: FnOnce()> Unlifted<F> {
    pub fn new(release: F) -> Self {
        Self(Some(release))
    }

    /// The call passed its checks and lifts the arguments, which then own the buffers.
    pub fn lifted(mut self) {
        self.0 = None;
    }
}

impl<F: FnOnce()> Drop for Unlifted<F> {
    fn drop(&mut self) {
        if let Some(release) = self.0.take() {
            release();
        }
    }
}

pub struct Shared<'a, T> {
    object: &'a Object<T>,
    ticket: Ticket,
}

impl<T> Shared<'_, T> {
    /// The borrow the value holds, for a clone of it to share.
    pub fn loan(&self) -> Option<Loan> {
        // SAFETY: the shared borrow excludes the TAKEN that alone changes the hold.
        unsafe { (*self.object.loan.get()).clone() }
    }

    /// What a `&T` this call returns lent from the value names.
    pub fn lends(&self) -> Lend {
        self.object.node.lend()
    }
}

impl<T> Deref for Shared<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        // SAFETY: a shared borrow is held.
        unsafe { &*self.object.value() }
    }
}

impl<T> Drop for Shared<'_, T> {
    fn drop(&mut self) {
        self.object.node.release(self.ticket);
    }
}

/// [`Object::peek`]'s borrow, which ends with nothing to release.
pub struct Peek<'a, T>(&'a T);

impl<T> Deref for Peek<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.0
    }
}

/// An exclusive borrow, which once used to change the value ends every handle lent from it.
pub struct Exclusive<'a, T> {
    object: &'a Object<T>,
    changed: bool,
    /// The state this call lent the value mutably at, once it has.
    loan: Option<u64>,
}

impl<T> Exclusive<'_, T> {
    /// What a `&T` this call returns lent from a value that is not `Sync` names.
    pub fn lends(&self) -> Lend {
        self.object.node.lend()
    }

    /// What a `&mut T`, or a `&T` through it, this call returns lent from the value names: its
    /// node lent mutably, which ends every borrow lent from it before, and which a direct use of
    /// the value ends in turn. One loan for every such borrow the call returns, as Rust lends
    /// them all from its one `&mut self`.
    pub fn lends_mut(&mut self) -> Lend {
        // The loan moves the state on in place of the change the borrow ends with.
        self.changed = false;
        let node = self.object.node;
        let state = *self.loan.get_or_insert_with(|| node.lend_mut());
        Lend { node, state }
    }

    /// This borrow, held by a call or a returned value the C function `holder`
    /// made, which a check it refuses meanwhile reports through `<prefix>_status_holder`.
    pub fn held_by(self, holder: &'static CStr) -> Self {
        self.object
            .node
            .holder
            .store(holder.as_ptr().cast_mut(), Ordering::Relaxed);
        self
    }
}

impl<T> Deref for Exclusive<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        // SAFETY: the exclusive borrow is held.
        unsafe { &*self.object.value() }
    }
}

impl<T> DerefMut for Exclusive<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        self.changed = true;
        // SAFETY: the exclusive borrow is held.
        unsafe { &mut *self.object.value() }
    }
}

impl<T> Drop for Exclusive<'_, T> {
    fn drop(&mut self) {
        let node = self.object.node;
        if self.changed {
            node.bump();
        }
        // Before the borrow ends, so it never names the next holder's borrow.
        node.holder.store(std::ptr::null_mut(), Ordering::Relaxed);
        node.borrow.set(0);
    }
}

/// A call's shared borrow of a value C passes as a `snek_ref`: of an owned handle, which the
/// call borrows as it would the handle, or of a borrow Rust lent, whose lender it holds.
pub enum Used<'a, T> {
    Shared(Shared<'a, T>),
    Lent(Lent<'a, T>),
}

impl<T> Object<T> {
    /// Borrow the value of `r` shared for a call.
    ///
    /// # Safety
    /// `r` is an owned handle's `snek_ref` of this type, which [`Self::borrow`]'s contract
    /// covers, or a borrow Rust lent of a `T`, which [`Ref::hold`]'s does.
    pub unsafe fn used<'a>(r: Ref, what: &str) -> Result<Used<'a, T>, Status>
    where
        T: Sync,
    {
        Ok(match r.is_owned() {
            // SAFETY: the caller's contract.
            true => Used::Shared(unsafe { Self::borrow(r.ptr, what) }?),
            // SAFETY: as above.
            false => Used::Lent(unsafe { Lent::of(r, r.ptr.cast()) }?),
        })
    }

    /// [`Self::used`], of a value that is not `Sync`, by one call at a time. No function returns a borrow of one.
    ///
    /// # Safety
    /// As [`Self::used`].
    pub unsafe fn used_alone<'a>(r: Ref, what: &str) -> Result<Exclusive<'a, T>, Status> {
        if !r.is_owned() {
            fail(what, "a borrow of a value that isn't Sync is of no handle");
        }
        // SAFETY: the caller's contract.
        unsafe { Self::borrow_alone(r.ptr, what) }
    }

    /// Borrow the value of `r` exclusively for a call: a `&T`, an owned handle's
    /// `<T>_as_ref` made or one Rust lent, fails with [`Status::Lent`].
    ///
    /// # Safety
    /// As [`Self::used`].
    pub unsafe fn used_mut<'a>(r: Ref, what: &str) -> Result<Exclusive<'a, T>, Status> {
        match r.is_owned_mut() {
            // SAFETY: the caller's contract.
            true => unsafe { Self::borrow_mut(r.ptr, what) },
            false => Err(Status::Lent),
        }
    }
}

impl<T> Used<'_, T> {
    /// What a `&T` this call returns lent from the value names.
    pub fn lends(&self) -> Lend {
        match self {
            Used::Shared(shared) => shared.lends(),
            Used::Lent(lent) => lent.lends(),
        }
    }
}

impl<T> Deref for Used<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        match self {
            Used::Shared(shared) => shared,
            Used::Lent(lent) => lent,
        }
    }
}

impl<'a> Lent<'a, [u8]> {
    /// Borrow the bytes `r` names for a call.
    ///
    /// # Safety
    /// `r` is a borrow Rust lent of `r.raw.len` bytes, as [`Ref::hold`]'s contract says.
    pub unsafe fn bytes(r: BytesRef, what: &str) -> Result<Self, Status> {
        let r = r.raw;
        if r.is_owned() {
            fail(
                what,
                "a borrow of bytes names no lender, as no `_ref` function or buf_as_ref returns",
            );
        }
        // SAFETY: the caller's contract.
        unsafe { Self::of(r, std::ptr::slice_from_raw_parts(r.ptr.cast(), r.len)) }
    }
}

impl<'a> Lent<'a, str> {
    /// Borrow the text `r` names for a call, checked to be UTF-8 as it was made, not here.
    ///
    /// # Safety
    /// As [`Lent::bytes`], and `r` is a `snek_str_ref` `<prefix>_str_as_ref` or a `_ref`
    /// function returning a `&str` made, so its bytes are UTF-8.
    pub unsafe fn text(r: StrRef, what: &str) -> Result<Self, Status> {
        // SAFETY: the caller's contract, which also says that they are UTF-8.
        Ok(unsafe { Lent::bytes(r.bytes, what)?.map(|it| std::str::from_utf8_unchecked(it)) })
    }
}

/// `snek_bytes_arg`: a `&[u8]` for one call, as a view of the caller's bytes or a checked borrow.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesArg {
    pub is_view: bool,
    pub value: BytesArgValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union BytesArgValue {
    pub view: Buf,
    pub loan: BytesRef,
}

/// `snek_str_arg`: a `&str` for one call, as [`BytesArg`] is a `&[u8]`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrArg {
    pub is_view: bool,
    pub value: StrArgValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union StrArgValue {
    pub view: Buf,
    pub loan: StrRef,
}

/// The value of a [`BytesArg`] or a [`StrArg`] during its call.
pub enum Lifted<'a, T: ?Sized> {
    View(&'a T),
    Loan(Lent<'a, T>),
}

impl<T: ?Sized> Deref for Lifted<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        match self {
            Self::View(view) => view,
            Self::Loan(loan) => loan,
        }
    }
}

impl BytesArg {
    /// Borrow the bytes for a call.
    ///
    /// # Safety
    /// Its view's bytes stay readable and unchanged for `'a`, or its loan is as [`Lent::bytes`] needs it.
    pub unsafe fn lift<'a>(&'a self, what: &str) -> Result<Lifted<'a, [u8]>, Status> {
        Ok(match self.is_view {
            // SAFETY: the caller set the member that `is_view` names.
            true => Lifted::View(unsafe { self.value.view.bytes(what) }),
            // SAFETY: as above.
            false => Lifted::Loan(unsafe { Lent::bytes(self.value.loan, what) }?),
        })
    }
}

impl StrArg {
    /// Borrow the text for a call.
    ///
    /// # Safety
    /// As [`BytesArg::lift`].
    pub unsafe fn lift<'a>(&'a self, what: &str) -> Result<Lifted<'a, str>, Status> {
        Ok(match self.is_view {
            // SAFETY: the caller set the member that `is_view` names.
            true => Lifted::View(unsafe { self.value.view.str(what) }),
            // SAFETY: as above.
            false => Lifted::Loan(unsafe { Lent::text(self.value.loan, what) }?),
        })
    }
}

/// A copy of the bytes a `Ref<str>` or `Ref<[u8]>` borrows, as `to_string` or `to_vec` makes.
///
/// # Safety
/// `r` is a borrow Rust lent of `r.raw.len` bytes, as [`Ref::hold`]'s contract says.
pub unsafe fn ref_bytes(r: BytesRef, what: &str) -> Result<Buf, Status> {
    // SAFETY: the caller's contract.
    Ok(Buf::vec(unsafe { Lent::bytes(r, what) }?.to_vec()))
}

pub struct SharedArc<T> {
    object: Arc<Object<T>>,
    ticket: Ticket,
    /// The holder [`Self::held_by`] named.
    holder: Option<&'static CStr>,
}

impl<T> SharedArc<T> {
    /// This borrow, held by a value that the C function `holder` made, which a check it refuses
    /// meanwhile reports through `<prefix>_status_holder`, until this ends or another
    /// names itself: never one that ended.
    pub fn held_by(mut self, holder: &'static CStr) -> Self {
        self.holder = Some(holder);
        (self.object.node.holder).store(holder.as_ptr().cast_mut(), Ordering::Relaxed);
        self
    }
}

impl<T> SharedArc<T> {
    /// The value, borrowed for as long as the [`Loan`] that this becomes.
    ///
    /// # Safety
    /// The borrow ends before this drops.
    pub unsafe fn lent<'a>(&self) -> &'a T {
        // SAFETY: a shared borrow is held until this drops.
        unsafe { &*self.object.value() }
    }
}

impl<T> Deref for SharedArc<T> {
    type Target = T;
    fn deref(&self) -> &T {
        // SAFETY: a shared borrow is held.
        unsafe { &*self.object.value() }
    }
}

impl<T> Drop for SharedArc<T> {
    fn drop(&mut self) {
        if let Some(holder) = self.holder {
            // Only if still named, as another may hold it on.
            let _ = (self.object.node.holder).compare_exchange(
                holder.as_ptr().cast_mut(),
                std::ptr::null_mut(),
                Ordering::Relaxed,
                Ordering::Relaxed,
            );
        }
        self.object.node.release(self.ticket);
    }
}

/// Where a foreign closure sets its output once before returning,
/// through the setter the header declares beside it. C sees an opaque type per output.
pub struct Slot<T> {
    value: Option<T>,
}

impl<T> Slot<T> {
    /// Lend a fresh slot for one synchronous closure call and take its owned output.
    pub fn call(what: &str, invoke: impl FnOnce(*mut Self)) -> T {
        let mut slot = Self { value: None };
        invoke(&raw mut slot);
        slot.value
            .unwrap_or_else(|| fail(what, "a closure set no output"))
    }

    /// Set the output of the closure or poll `slot` is lent to.
    ///
    /// # Safety
    /// `slot` is null or a slot lent exclusively to the caller for this call, of exactly
    /// this output type. The caller must finish writing before returning.
    pub unsafe fn set(slot: *mut Self, value: T, what: &str) {
        // SAFETY: the caller's contract.
        let slot = unsafe { slot.as_mut() }.unwrap_or_else(|| fail(what, "an output slot is null"));
        if slot.value.is_some() {
            fail(what, "an output slot is set twice");
        }
        slot.value = Some(value);
    }
}

/// The data of a function C lends for a call, which Rust only passes back to it.
#[derive(Clone, Copy)]
pub struct Data(*mut c_void);

// SAFETY: the lent function's contract: it may be called from any thread.
unsafe impl Send for Data {}
// SAFETY: as above.
unsafe impl Sync for Data {}

impl Data {
    pub fn new(data: *mut c_void) -> Self {
        Self(data)
    }

    /// The pointer, through a method so a closure captures `Data` whole, not its field.
    pub fn get(self) -> *mut c_void {
        self.0
    }
}

/// Write `value` through `out` if the caller wants it, or drop it.
///
/// # Safety
/// `out` is null or points where a `T` goes.
pub unsafe fn write<T>(out: *mut c_void, value: impl FnOnce() -> T) {
    if !out.is_null() {
        // SAFETY: the caller's contract.
        unsafe { out.cast::<T>().write(value()) };
    }
}
