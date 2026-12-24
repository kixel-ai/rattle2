//! A change allocates nothing once the buffers have grown, as in moq's own queue.

use rattle_priority::{Order, Priority, PriorityQueue};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::task::Waker;

struct Counts;

thread_local! {
    static CALLS: Cell<usize> = const { Cell::new(0) };
}

fn count() {
    // A thread that ends has none any more.
    let _ = CALLS.try_with(|it| it.set(it.get() + 1));
}

// SAFETY: it only counts, and hands every call to the system's allocator as it is.
unsafe impl GlobalAlloc for Counts {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count();
        // SAFETY: the caller keeps the same promises.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        // SAFETY: the caller keeps the same promises.
        unsafe { System.dealloc(at, layout) }
    }

    unsafe fn realloc(&self, at: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        count();
        // SAFETY: the caller keeps the same promises.
        unsafe { System.realloc(at, layout, size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counts = Counts;

#[test]
fn a_reorder_allocates_nothing_once_it_has_grown() {
    let queue = PriorityQueue::default();
    let waiter = kio::Waiter::new(Waker::noop().clone());
    let mut handles: Vec<_> = (0..200)
        .map(|it| queue.insert(Priority::new(0, 0, it)))
        .collect();
    let mut round = |track| {
        for handle in &mut handles {
            handle.watch(&waiter);
        }
        // From last to first, or back, so all others move.
        handles[0].steer(track, Order::Descending);
        drop(queue.insert(Priority::new(2, 0, 0)));
    };
    round(1);
    let before = CALLS.get();
    for track in [-1, 1, -1, 1] {
        round(track);
    }
    assert_eq!(CALLS.get(), before);
}
