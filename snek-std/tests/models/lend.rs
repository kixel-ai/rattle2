//! A model check of the runtime's lender nodes and the borrows that C holds of them, `src/lend.rs` and `src/refs.rs`, under
//! loom: a use of a borrow checks its node while its lender closes, its node is freed, and a new value takes the node. It
//! reads the lender's value only while that stands, so it never races the value's drop, and never mistakes the new value's
//! node for its lender, whose epoch moved on. And a use through a value's `&mut` loan races a direct use of the value, which
//! ends the loan: never both at once. Each value is a loom cell, which fails the model on any access the check let race.

use loom::cell::UnsafeCell;
use loom::sync::atomic::{self, AtomicUsize};
use loom::thread::{self, yield_now};

pub use loom::sync::Arc;

/// Wait out another thread's step, which loom must schedule, as `borrow.rs`'s model does.
fn relax(spins: &mut u32) {
    *spins += 1;
    if *spins > 1 {
        loom::skip_branch();
    }
    yield_now();
}

/// The runtime's refusals, of which these models meet these.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Status {
    Moved,
    Exclusive,
    Borrowed,
    Outlived,
}

/// How many nodes a thread takes from the pool at once: few, as loom explores each one's
/// atomics.
const NODES: usize = 2;

/// Whether the process is exiting, as `src/lib.rs`'s off Windows: no model here exits.
fn exiting() -> bool {
    false
}

/// What the runtime gives a shared borrow to give back: here, whether it went to the table.
#[derive(Clone, Copy)]
pub struct Ticket(usize);

/// The runtime's note that no node names a borrow's holder: none here.
fn unnamed(status: Status) -> Status {
    status
}

/// The runtime's abort, which no model reaches.
fn fail(what: &str, why: &str) -> ! {
    panic!("{what}: {why}")
}

/// The runtime's address of what it lends, which never is empty here.
fn address<T>(items: *const [T]) -> *const T {
    items.cast()
}

/// The runtime's table of shared borrows, made anew each run, with one slot, which `borrow.rs`'s models have more of.
fn table() -> &'static Table<'static> {
    loom::lazy_static! {
        static ref TABLE: &'static Table<'static> = {
            let slots: &'static [AtomicUsize] = vec![AtomicUsize::new(0)].leak();
            Box::leak(Box::new(Table::new(slots, 1)))
        };
    }
    *TABLE
}

/// loom's thread locals, which it never drops here: the main thread's would drop as loom
/// shuts the run down, after its statics, so a thread's kept nodes go unused past its end.
/// loom's macro takes no `const` initializer, which is only std's hint.
macro_rules! thread_local {
	($(#[$attr:meta])* static $name:ident: $t:ty = const { $($init:tt)* }) => {
		loom::thread_local!(static $name: std::mem::ManuallyDrop<$t> = std::mem::ManuallyDrop::new($($init)*));
	};
}

loom::lazy_static! {
    /// The free nodes, made anew each run as loom's statics are.
    static ref FREE: loom::sync::Mutex<Vec<&'static lend::Node>> = loom::sync::Mutex::new(Vec::new());
}

/// The runtime's lock in a static, which loom makes anew each run in [`FREE`].
pub struct StaticMutex<T>(std::marker::PhantomData<T>);

impl<T> StaticMutex<T> {
    pub const fn new(value: T) -> Self {
        // The runtime's static starts empty, as loom's does.
        std::mem::forget(value);
        Self(std::marker::PhantomData)
    }

    pub fn lock(
        &self,
    ) -> std::sync::LockResult<loom::sync::MutexGuard<'static, Vec<&'static lend::Node>>> {
        FREE.lock()
    }
}

#[path = "../../src/borrow.rs"]
#[allow(dead_code, reason = "the model drives part of what the runtime uses")]
mod borrow;
#[path = "../../src/lend.rs"]
#[allow(dead_code, reason = "the model drives part of what the runtime uses")]
mod lend;

#[path = "../../src/refs.rs"]
#[allow(dead_code, reason = "the model drives part of what the runtime uses")]
mod refs;

use borrow::{EXCLUSIVE, TAKEN, Table};
use lend::{Lend, Node};
use refs::{Lent, LentMut, Ref};

/// The shared borrow of a value's node that a use of a borrow takes, as the runtime's `lib.rs` has it.
impl Node {
    fn acquire(&self) -> Result<Ticket, Status> {
        self.borrow.share(table(), || 0).map(|it| Ticket(it.into()))
    }

    fn release(&self, ticket: Ticket) {
        self.borrow.unshare(table(), 0, ticket.0 != 0);
    }
}

/// A value and its node.
struct Value {
    node: &'static Node,
    /// What the value holds: `u64::MAX` once dropped.
    value: UnsafeCell<u64>,
}

impl Value {
    fn new(value: u64) -> Arc<Self> {
        Arc::new(Self {
            node: Node::make(),
            value: UnsafeCell::new(value),
        })
    }

    /// A borrow of the value at `state`.
    fn at(&self, state: u64) -> Ref {
        let node = self.node;
        Ref::new(self.value.with(|value| value), Lend { node, state })
    }

    /// The glue of a `&self` call that returns a `&` of the value.
    fn lend(&self) -> Ref {
        self.at(self.node.publish())
    }

    /// The glue of a `&mut self` call that returns a `&mut` of the value.
    fn lend_mut(&self) -> Ref {
        self.node.borrow.take(table(), EXCLUSIVE).unwrap();
        let lent = self.at(self.node.lend_mut());
        self.node.borrow.set(0);
        lent
    }

    /// Drop the value, as a binding's close does, then give its node back: false if a use
    /// held it.
    fn close(&self) -> bool {
        match self.node.borrow.take(table(), TAKEN) {
            Ok(()) => {}
            Err(Status::Borrowed) => return false,
            Err(status) => panic!("a close met {status:?}"),
        }
        self.value.with_mut(|value| unsafe { *value = u64::MAX });
        // SAFETY: the close took the lock, and the value is gone.
        unsafe { self.node.free() };
        true
    }

    /// Add one to the value under an exclusive borrow, if granted.
    fn write(&self) -> Result<(), Status> {
        self.node.borrow.take(table(), EXCLUSIVE)?;
        self.node.bump();
        self.value.with_mut(|value| unsafe { *value += 1 });
        self.node.borrow.set(0);
        Ok(())
    }

    /// A direct `&self` call writing through interior mutability, as through a `Mutex` whose `get_mut` lent the value: it
    /// ends the value's `&mut` loan first, so false if a use through that was in progress.
    fn set(&self, value: u64) -> bool {
        let ticket = self.node.acquire().unwrap();
        let ended = self.node.touch().is_ok();
        if ended {
            self.value.with_mut(|cell| unsafe { *cell = value });
        }
        self.node.release(ticket);
        ended
    }

    /// Read the value through `lent`, a borrow of it.
    fn read(&self, lent: Ref) -> Result<u64, Status> {
        // SAFETY: the runtime made the borrow, and a node's memory stays a node's.
        let _held = unsafe { Lent::<u64>::of(lent, lent.ptr.cast()) }?;
        let read = || self.value.with(|value| unsafe { *value });
        let first = read();
        // loom would run no other thread here, as it orders only what touches one atomic.
        yield_now();
        assert_eq!(first, read(), "the value changed during a use");
        Ok(first)
    }

    /// Add one to the value through `lent`, a `&mut` loan of it, if no other use has that.
    fn add(&self, lent: Ref) -> Result<(), Status> {
        let lent = Ref { len: 1, ..lent };
        // SAFETY: as in `read`.
        let _held = unsafe { LentMut::<u64>::slice(lent, "add") }?;
        let add = || self.value.with_mut(|value| unsafe { *value += 1 });
        add();
        yield_now();
        add();
        Ok(())
    }

    /// [`Self::read`] on another thread.
    fn reader(this: &Arc<Self>, lent: Ref) -> thread::JoinHandle<Result<u64, Status>> {
        let (value, lent) = (this.clone(), Sent(lent));
        thread::spawn(move || value.read(lent.get()))
    }
}

/// A borrow on its way to another thread.
struct Sent(Ref);

// SAFETY: a borrow of a value that is `Sync` may go to any thread, as `snek/std.h` says of C's.
unsafe impl Send for Sent {}

impl Sent {
    fn get(self) -> Ref {
        self.0
    }
}

fn model(f: impl Fn() + Sync + Send + 'static) {
    let mut builder = loom::model::Builder::new();
    builder.preemption_bound = Some(3);
    builder.check(f);
}

/// A use of a borrow races its lender's close and the next value taking its node: it reads
/// the lender's value whole or not at all, and the next value's write races nothing, though
/// it may be refused while the stale use holds the node.
#[test]
fn stale_use_against_reuse() {
    model(|| {
        let lender = Value::new(7);
        let reader = Value::reader(&lender, lender.lend());
        let next = lender.close().then(|| {
            let next = Value::new(0);
            // The node goes back to this thread, which takes it again.
            assert!(std::ptr::eq(next.node, lender.node));
            next.write().map(|()| next)
        });
        let read = reader.join().unwrap();
        assert!(
            matches!(read, Ok(7) | Err(Status::Outlived | Status::Exclusive)),
            "{read:?}"
        );
        match next {
            // The lender was held, so the use read it.
            None => assert_eq!(read, Ok(7)),
            Some(Ok(next)) => next.value.with(|value| assert_eq!(unsafe { *value }, 1)),
            // Only a stale use holding the reused node refuses its new value.
            Some(Err(status)) => assert_eq!(status, Status::Borrowed),
        }
    });
}

/// Two borrows of one lender, its `&mut self` use bumping its epoch meanwhile: each reads the
/// value it lent at, or nothing once it moved on.
#[test]
fn bumped_lender() {
    model(|| {
        let lender = Value::new(7);
        let lent = lender.lend();
        let readers = [Value::reader(&lender, lent), Value::reader(&lender, lent)];
        let wrote = lender.write();
        let reads = readers.map(|reader| reader.join().unwrap());
        for read in &reads {
            assert!(
                matches!(read, Ok(7) | Err(Status::Outlived | Status::Exclusive)),
                "{read:?}"
            );
        }
        match wrote {
            // A borrow lent before the write is gone once it passed.
            Ok(()) => assert_eq!(lender.read(lent), Err(Status::Outlived)),
            // Refused while a use held the value, which that use then read.
            Err(status) => {
                assert_eq!(status, Status::Borrowed);
                assert!(reads.contains(&Ok(7)), "{reads:?}");
            }
        }
        let state = lender.node.borrow.state.load(atomic::Ordering::Relaxed);
        assert_eq!(state, 0);
    });
}

/// A use through a `&mut` loan races a direct `&self` use of its lender that writes through
/// interior mutability: the direct use fails while the use through the loan runs, else ends the
/// loan, which the use then finds gone, so they never run at once.
#[test]
fn loan_use_against_direct_use() {
    model(|| {
        let lender = Value::new(7);
        let reader = Value::reader(&lender, lender.lend_mut());
        let set = lender.set(8);
        let read = reader.join().unwrap();
        match set {
            // The read came first, or the direct use ended the loan before it.
            true => assert!(matches!(read, Ok(7) | Err(Status::Outlived)), "{read:?}"),
            // The direct use met the read in progress.
            false => assert_eq!(read, Ok(7)),
        }
    });
}

/// Two uses through one `&mut` loan race: one has it alone, so the other is refused, or comes after.
#[test]
fn loan_use_against_another() {
    model(|| {
        let lender = Value::new(0);
        let lent = lender.lend_mut();
        let (other, sent) = (lender.clone(), Sent(lent));
        let other = thread::spawn(move || other.add(sent.get()));
        let all = [lender.add(lent), other.join().unwrap()];
        assert!(all.contains(&Ok(())), "{all:?}");
        let refused = all.iter().filter(|it| **it == Err(Status::Borrowed));
        let (refused, value) = (refused.count() as u64, lender.read(lent).unwrap());
        assert_eq!(value, 4 - 2 * refused);
    });
}

/// Two direct uses race to end a loan that a third use is stale of: one ends it, and none is refused by the other.
#[test]
fn direct_uses_end_a_loan_once() {
    model(|| {
        let lender = Value::new(7);
        let lent = lender.lend_mut();
        let other = lender.clone();
        let touched = thread::spawn(move || {
            let ticket = other.node.acquire().unwrap();
            let ended = other.node.touch();
            other.node.release(ticket);
            ended
        });
        let ticket = lender.node.acquire().unwrap();
        let ended = lender.node.touch();
        // One lent now stands, though the other use may still be about to end the loan.
        let next = lender.lend();
        lender.node.release(ticket);
        assert_eq!((ended, touched.join().unwrap()), (Ok(()), Ok(())));
        assert_eq!(lender.read(lent), Err(Status::Outlived));
        assert_eq!(lender.read(next), Ok(7));
    });
}

/// Only what a borrow names moves the epoch on, and the node's next value never has one of its last value's.
#[test]
fn one_invalidation_per_published_epoch() {
    model(|| {
        let value = Value::new(7);
        let first = value.lend();
        value.write().unwrap();
        let next = value.lend();
        assert_ne!(first, next);
        value.write().unwrap();
        let after = value.lend();
        value.node.release(value.node.acquire().unwrap());
        assert_eq!(value.lend(), after, "a shared use ends no borrow");
        assert!(value.close());
        let fresh = Value::new(0);
        assert!(std::ptr::eq(fresh.node, value.node));
        for old in [first, next, after] {
            assert!(!fresh.node.stands(old.epoch));
        }
    });
}
