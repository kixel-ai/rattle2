//! The runtime that the glue of every crate shares: handles, borrows of what they have, and lent functions. It is rust2's
//! runtime, without its futures, for values that any thread may use and borrows of one handle. A library has one borrow table,
//! whatever crates it is made of, and shares nothing with another library in the process.
//!
//! It isn't an API for code of your own: only the glue calls it. A function whose soundness rests on what the other side gave
//! it, such as a handle or a callback, is `unsafe`, and its `# Safety` section states the contract, which the glue passes on
//! at each call.
//!
//! A handle borrowed or moved in a way that Rust's rules forbid fails the call with a [`Status`], before any code of the
//! crate runs. Any other broken contract, such as a null handle, aborts with a message that names the function: there is no
//! Rust caller to return an error to.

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
use std::hash::{BuildHasher, Hash, RandomState};
use std::mem::MaybeUninit;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{self, AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock};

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
pub use refs::{Lent, LentMut, Ref, hold, release};
// A lock in a static apart, since loom makes one anew each run.
use std::sync::Mutex as StaticMutex;

/// Abort with a message naming the C function whose contract was broken.
#[cold]
pub fn fail(what: &str, msg: &str) -> ! {
    eprintln!("{what}: {msg}");
    std::process::abort()
}

/// Why a call's check of a handle failed: a borrow or move Rust's borrow checker would
/// refuse. The call returns before any Rust code runs, so every value is as it was, though a
/// direct use the call checked before it failed may have ended a `&mut` borrow lent from its
/// value, as any use of the value ends it in Rust. No status is 4, 5 or 7, which older
/// headers had.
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
    /// A borrow is invalid: what lent it was borrowed exclusively, moved out, or freed since.
    Outlived = 6,
}

impl Status {
    const ALL: [Self; 4] = [Self::Moved, Self::Exclusive, Self::Borrowed, Self::Outlived];

    /// What broke, as a binding's error says it after the function's name.
    pub fn message(self) -> &'static str {
        self.c_message().to_str().expect("ASCII")
    }

    fn c_message(self) -> &'static std::ffi::CStr {
        match self {
			Self::Moved => c"a handle's value was moved out",
			Self::Exclusive => c"a handle is borrowed exclusively",
			Self::Borrowed => c"a handle is already borrowed",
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

/// Where an empty text or list that Rust lends points: a real address, never the
/// dangling one an empty slice has, which a garbage collector scanning the caller's stack, as
/// Go's does, rejects as no pointer at all. Aligned for any element.
#[repr(align(16))]
struct Empty([u8; 16]);

static EMPTY: Empty = Empty([0; 16]);

/// The address of `items` that Rust lends: [`EMPTY`]'s where there are none.
fn address<T>(items: *const [T]) -> *const T {
    match items.len() {
        0 => (&raw const EMPTY).cast(),
        _ => items.cast(),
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

/// A hash of `value`, which is another in each process, so that no peer can choose values that share one.
pub fn hash<T: Hash + ?Sized>(value: &T) -> u64 {
    static STATE: LazyLock<RandomState> = LazyLock::new(RandomState::new);
    STATE.hash_one(value)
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
    pub fn new<T: Send + Sync + 'static>(lender: SharedArc<T>) -> Self {
        Self(Arc::new(lender))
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
    pub unsafe fn reserve<'a, const N: usize>(
        handle: *const c_void,
        takes: &mut Takes<'a, N>,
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

    /// The value that [`Self::reserve`] reserved, to look at before the call commits to move it.
    ///
    /// # Safety
    /// It did so for `handle`'s value, which nothing has moved out yet.
    pub unsafe fn reserved<'a>(handle: *const c_void) -> &'a T {
        // SAFETY: the caller's contract: RESERVED excludes every other access.
        unsafe { &*(*handle.cast::<Self>()).value() }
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

    /// Move out the value of a handle that a callback gave, and free the handle.
    ///
    /// # Safety
    /// As [`Self::borrow`], and `handle` isn't used again.
    pub unsafe fn into_value(handle: *const c_void, what: &str) -> T {
        let mut takes = Takes::<1>::default();
        // SAFETY: the caller's contract.
        check(unsafe { Self::reserve(handle, &mut takes, what) }, what);
        takes.commit();
        // SAFETY: it did so, and this is the one read.
        let value = unsafe { Self::taken(handle) };
        // SAFETY: the caller's contract.
        unsafe { Self::free(handle) };
        value
    }

    /// Borrow a slice or text of the value for as long as no use of the value ends the borrow.
    ///
    /// # Safety
    /// As [`Self::borrow`].
    pub unsafe fn lend<U>(
        handle: *const c_void,
        what: &str,
        part: impl FnOnce(&T) -> &[U],
    ) -> Result<Ref, Status>
    where
        T: Sync,
    {
        // SAFETY: the caller's contract.
        let value = unsafe { Self::borrow(handle, what) }?;
        Ok(Ref::slice(part(&value), value.lends()))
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

/// The values a call reserved to move out, at most `N`, given back unless it commits: so a call whose later check fails moved
/// nothing.
pub struct Takes<'a, const N: usize>([Option<&'a Borrow>; N]);

impl<const N: usize> Default for Takes<'_, N> {
    fn default() -> Self {
        Self([None; N])
    }
}

impl<'a, const N: usize> Takes<'a, N> {
    fn push(&mut self, state: &'a Borrow) {
        let slot = self.0.iter_mut().find(|it| it.is_none());
        *slot.expect("the glue counts them") = Some(state);
    }

    /// Mark every value reserved moved out, for the call to move out.
    pub fn commit(&mut self) {
        for state in self.0.iter_mut().filter_map(Option::take) {
            state.set(TAKEN);
        }
    }
}

impl<const N: usize> Drop for Takes<'_, N> {
    fn drop(&mut self) {
        for state in self.0.iter().flatten() {
            state.set(0);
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

/// A call's shared borrow of a value that crosses as a [`Ref`]: of an owned handle, which the
/// call borrows as it would the handle, or of a borrow Rust lent, whose lender it holds.
pub enum Used<'a, T> {
    Shared(Shared<'a, T>),
    Lent(Lent<'a, T>),
}

impl<T> Object<T> {
    /// Borrow the value of `r` shared for a call.
    ///
    /// # Safety
    /// `r` is an owned handle's [`Ref`] of this type, which [`Self::borrow`]'s contract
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
}

impl<T> Used<'_, T> {
    /// What a `&T` this call returns lent from the value names.
    pub fn lends(&self) -> Lend {
        match self {
            Used::Shared(shared) => shared.lends(),
            Used::Lent(lent) => lent.lends(),
        }
    }

    /// The borrow that the value holds, for a clone of it to share.
    pub fn loan(&self) -> Option<Loan> {
        match self {
            Used::Shared(shared) => shared.loan(),
            // No value that borrows is ever lent.
            Used::Lent(_) => None,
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
