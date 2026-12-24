//! What the store does when the allocator refuses.

use rattle_slab::StreamSlab;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

/// Rust's allocator, which refuses this thread's allocations once `LEFT` of them are done.
struct Refusing;

thread_local! {
    static LEFT: Cell<usize> = const { Cell::new(usize::MAX) };
}

fn is_refused() -> bool {
    LEFT.with(|left| match left.get() {
        0 => true,
        usize::MAX => false,
        n => {
            left.set(n - 1);
            false
        }
    })
}

// SAFETY: null is how an allocator refuses, and `System` does the rest.
unsafe impl GlobalAlloc for Refusing {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if is_refused() {
            return std::ptr::null_mut();
        }
        // SAFETY: the caller's.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        // SAFETY: the caller's.
        unsafe { System.dealloc(block, layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if is_refused() {
            return std::ptr::null_mut();
        }
        // SAFETY: the caller's.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, block: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        if is_refused() {
            return std::ptr::null_mut();
        }
        // SAFETY: the caller's.
        unsafe { System.realloc(block, layout, size) }
    }
}

#[global_allocator]
static HEAP: Refusing = Refusing;

/// Fills slabs, lets go of some, trims and fills them again. Gives how many writes the store took.
fn fill(store: &mut StreamSlab, allocations: usize) -> usize {
    let mut held = Vec::with_capacity(64);
    let mut taken = 0;
    LEFT.set(allocations);
    for round in 0..4u8 {
        for _ in 0..8 {
            if let Some(piece) = store.append(&[round; 40]) {
                held.push((round, piece));
                taken += 1;
            }
        }
        for (round, piece) in &held {
            let bytes = store.get(piece).expect("a piece that is out");
            assert!(bytes.iter().all(|it| it == round));
        }
        for (_, piece) in held.drain(..held.len() / 2) {
            store.release(piece);
        }
        store.trim();
    }
    LEFT.set(usize::MAX);
    for (_, piece) in held {
        store.release(piece);
    }
    taken
}

/// Whichever allocation is the first to be refused, nothing aborts, what is held stays as it is, and with memory again the
/// store works as before.
#[test]
fn a_refused_allocation_is_a_none() {
    let all = fill(&mut StreamSlab::new(64, 16), usize::MAX);
    assert_eq!(all, 32);
    let mut refused = 0;
    for allocations in 0..100 {
        let mut store = StreamSlab::new(64, 16);
        let taken = fill(&mut store, allocations);
        refused += usize::from(taken < all);
        assert_eq!(fill(&mut store, usize::MAX), all, "after {allocations}");
    }
    assert!((10..100).contains(&refused), "{refused}");
}
