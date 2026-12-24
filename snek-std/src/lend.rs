//! Lender nodes: the borrow state of every value a borrow may name, in memory that never
//! returns to the allocator. A borrow names its lender's node and the node's state when it
//! lent, an epoch beside a bit for a mutable loan, and each use checks the state, holds the
//! node's lock, and checks the state again. A node's address stays a node's for the life of
//! the process, so a borrow outliving its lender reads only a node, whose epoch moved on as
//! the lender went: [`Node::free`] bumps it before the node is reused, and a reused node's
//! state never repeats one an earlier lender lent at, so the use fails before it locks.
//!
//! A use racing the free may still hold the node once another value took it, and then only
//! refuses the next value meanwhile. A handle's last free races no use of it, by the contract of
//! the C ABI.
//!
//! A use through a value's `&mut` loan holds its lock shared, as a direct shared use does, so
//! the lock cannot tell them apart. It also enters the loan, counted in the state beside the
//! epoch, and a direct use ends the loan only while none is in progress, else it fails with
//! [`Status::Exclusive`], as Rust refuses to use a value while it is mutably lent.

use std::ffi::c_char;

use super::atomic::Ordering::{AcqRel, Acquire, Relaxed, Release};
use super::atomic::{AtomicPtr, AtomicU64};
use super::borrow::{Borrow, TAKEN};
use super::{StaticMutex, Status, exiting};

/// The bit of a node's state set while it is lent mutably, which a direct use of it ends, as
/// using a lender ends its `&mut` loan under Rust's non-lexical lifetimes.
pub(crate) const LENT_MUT: u64 = 1;
/// Set once a borrow names the epoch, so that what ends the epoch knows whether it has to.
const PUBLISHED: u64 = 2;
/// One use in progress through the value's `&mut` loan, which a direct use waits out before it
/// ends the loan.
pub(crate) const USER: u64 = 4;
/// The bits counting uses in progress, up to 1023 at once. All of them are of one use that has the loan alone.
pub(crate) const USERS: u64 = 0x3FF * USER;
/// One epoch, in a node's state, where the epoch sits above the rest: 52 bits, which no
/// process bumps one node through.
const EPOCH: u64 = USERS + USER;

/// What a borrow lent at `state` names of it: its epoch and loan, not who holds it.
#[inline(always)]
const fn lent(state: u64) -> u64 {
    state & !(PUBLISHED | USERS)
}

/// The node of the value that lent a borrow, and its state then: the borrow stands while the
/// state does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Lend {
    pub(crate) node: *const Node,
    pub(crate) state: u64,
}

impl Lend {
    /// What a `'static` borrow names: no node, so that nothing ends it. No node has this address.
    pub const STATIC: Self = Self {
        node: std::ptr::without_provenance(1),
        state: 0,
    };

    /// The node, but for a `'static` borrow.
    #[inline(always)]
    pub fn node(self) -> Option<&'static Node> {
        // SAFETY: any other address is a node's, whose memory stays a node's.
        (self.node != Self::STATIC.node).then(|| unsafe { &*self.node })
    }
}

/// The borrow state of one value.
pub struct Node {
    /// The epoch, shifted above [`LENT_MUT`] and the count of [`USERS`]. A published
    /// epoch ends on mutation, move, drop, handle release or node recycling.
    state: AtomicU64,
    /// The value's lock.
    pub borrow: Borrow,
    /// The C function whose call or returned value holds the value exclusively, or
    /// keeps it borrowed, as a refused check reports: the last to take it that still holds it,
    /// or null if none is known.
    pub holder: AtomicPtr<c_char>,
}

/// How many nodes a thread takes from or gives back to the shared pool at once.
const BATCH: usize = super::NODES;
/// How many nodes a thread keeps for its next values before it gives a batch back.
const CACHE: usize = 2 * BATCH;

/// The nodes no value holds, past those threads keep.
static FREE: StaticMutex<Vec<&'static Node>> = StaticMutex::new(Vec::new());

thread_local!(
    /// The nodes this thread keeps for its next values, given back as it exits.
    static KEPT: Kept = const { Kept(std::cell::RefCell::new(Vec::new())) }
);

struct Kept(std::cell::RefCell<Vec<&'static Node>>);

impl Drop for Kept {
    fn drop(&mut self) {
        // A process exiting may have ended a thread holding the pool's lock: the nodes go
        // with the process.
        if exiting() {
            return;
        }
        let kept = std::mem::take(self.0.get_mut());
        pool().extend(kept);
    }
}

/// Hold the shared pool's lock for good, as a thread ended holding it would: for a test of
/// what then still runs.
#[cfg(test)]
pub fn jam() {
    std::mem::forget(pool());
}

/// How many nodes the shared pool holds, past those threads keep.
#[cfg(test)]
pub fn pooled() -> usize {
    pool().len()
}

/// The shared pool, whose lock no code holding it can poison.
fn pool() -> impl std::ops::DerefMut<Target = Vec<&'static Node>> {
    FREE.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl Node {
    fn new() -> Self {
        Self {
            state: AtomicU64::new(0),
            borrow: Borrow::new(TAKEN),
            holder: AtomicPtr::new(std::ptr::null_mut()),
        }
    }

    /// A free node for a new value: the node's state is one no borrow names.
    pub fn make() -> &'static Self {
        let node = Self::pooled();
        node.holder.store(std::ptr::null_mut(), Relaxed);
        node.borrow.set(0);
        node
    }

    /// A node no value holds: one this thread kept, or a batch from the pool, or new ones.
    fn pooled() -> &'static Self {
        let kept = KEPT.try_with(|kept| {
            let mut kept = kept.0.borrow_mut();
            if kept.is_empty() {
                let mut free = pool();
                let from = free.len().saturating_sub(BATCH);
                kept.extend(free.drain(from..));
            }
            if kept.is_empty() {
                // Nodes are never freed, so their memory stays a node's.
                let chunk: &'static [Node] = Box::leak((0..BATCH).map(|_| Self::new()).collect());
                kept.extend(chunk);
            }
            kept.pop()
        });
        match kept {
            Ok(Some(node)) => node,
            // Past this thread's teardown, one from the pool, or a new one.
            _ => pool()
                .pop()
                .unwrap_or_else(|| Box::leak(Box::new(Self::new()))),
        }
    }

    /// Give the node back once its value is gone: its epoch moves on, so every borrow naming
    /// it fails.
    ///
    /// # Safety
    /// The caller took the lock, [`TAKEN`], as the value's last holder, and no value holds the
    /// node from here on.
    pub unsafe fn free(&'static self) {
        debug_assert_eq!(self.borrow.state.load(Relaxed), TAKEN);
        self.bump();
        let kept = KEPT.try_with(|kept| {
            let mut kept = kept.0.borrow_mut();
            kept.push(self);
            if kept.len() > CACHE {
                let from = kept.len() - BATCH;
                pool().extend(kept.drain(from..));
            }
        });
        // Past this thread's teardown: to the pool, unless the process is exiting, as
        // `Kept`'s drop says, when it goes with the process.
        if kept.is_err() && !exiting() {
            pool().push(self);
        }
    }

    /// Whether the value is still as it was at `state`.
    #[inline(always)]
    pub fn stands(&self, state: u64) -> bool {
        lent(self.state.load(Acquire)) == state
    }

    /// The state that a borrow lent now names, as the caller holds the lock.
    pub fn publish(&self) -> u64 {
        let now = self.state.load(Acquire);
        if now & (PUBLISHED | LENT_MUT) != 0 {
            return lent(now);
        }
        lent(self.state.fetch_or(PUBLISHED, AcqRel))
    }

    /// End the current epoch only if a borrow could still name it.
    #[inline]
    pub fn bump(&self) {
        if self.state.load(Acquire) & (PUBLISHED | LENT_MUT) != 0 {
            self.advance(0);
        }
    }

    /// Move to the next epoch lent mutably, as a call lending the value as `&mut` does: the
    /// state a borrow of that loan names.
    #[inline]
    pub fn lend_mut(&self) -> u64 {
        self.advance(LENT_MUT)
    }

    /// Whether the value is lent mutably now, which [`Self::touch`] would end.
    #[inline(always)]
    pub fn loaned(&self) -> bool {
        self.state.load(Acquire) & LENT_MUT != 0
    }

    /// End the value's mutable loan, if any, as a direct use of it does, which holds its lock:
    /// it fails with [`Status::Exclusive`] while a use through the loan runs. Direct uses may
    /// race, so the first to see the loan ends it.
    #[inline(always)]
    pub fn touch(&self) -> Result<(), Status> {
        if !self.loaned() {
            return Ok(());
        }
        let ended = self.update(|now| {
            (now & LENT_MUT != 0 && now & USERS == 0).then_some((now & !LENT_MUT) + EPOCH)
        });
        match ended {
            Err(now) if now & LENT_MUT != 0 => Err(Status::Exclusive),
            _ => Ok(()),
        }
    }

    /// Enter a use through the value's `&mut` loan at `at`, holding the value's lock shared:
    /// until [`Self::leave`], no direct use ends the loan. `users` is [`USER`] for one that others may run beside, or
    /// [`USERS`] for one that has the loan alone.
    pub fn enter(&self, at: u64, users: u64) -> Result<(), Status> {
        let entered = self
            .update(|now| (lent(now) == at && now & USERS <= USERS - users).then_some(now + users));
        match entered {
            Ok(_) => Ok(()),
            Err(now) if lent(now) == at => Err(Status::Borrowed),
            Err(_) => Err(Status::Outlived),
        }
    }

    /// End a use [`Self::enter`] began.
    pub fn leave(&self, users: u64) {
        self.state.fetch_sub(users, Release);
    }

    /// Move to the next epoch, lent mutably if `loan` is [`LENT_MUT`]: the state a borrow of that loan names.
    #[inline(never)]
    fn advance(&self, loan: u64) -> u64 {
        let next = |now| Some(((now & !(LENT_MUT | PUBLISHED)) + EPOCH) | loan);
        let (Ok(state) | Err(state)) = self.update(next);
        lent(state)
    }

    /// Replace the state with what `next` makes of it, which this returns, or fail with one that it makes nothing of.
    fn update(&self, next: impl Fn(u64) -> Option<u64>) -> Result<u64, u64> {
        let mut now = self.state.load(Acquire);
        while let Some(then) = next(now) {
            match (self.state).compare_exchange_weak(now, then, AcqRel, Acquire) {
                Ok(_) => return Ok(then),
                Err(was) => now = was,
            }
        }
        Err(now)
    }
}
