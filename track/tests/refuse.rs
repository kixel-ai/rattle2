//! What a writer does when the allocator refuses a slab.

use rattle_track::{Config, Engine, Taken};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

/// No other allocation has this size.
const SLAB: usize = 4099;

/// Rust's allocator, which refuses this thread's slabs while `REFUSES` says so.
struct Refusing;

thread_local! {
    static REFUSES: Cell<bool> = const { Cell::new(false) };
    static REFUSED: Cell<usize> = const { Cell::new(0) };
}

fn is_refused(size: usize) -> bool {
    let refuses = size == SLAB && REFUSES.get();
    if refuses {
        REFUSED.set(REFUSED.get() + 1);
    }
    refuses
}

// SAFETY: null is how an allocator refuses, and `System` does the rest.
unsafe impl GlobalAlloc for Refusing {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if is_refused(layout.size()) {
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
        if is_refused(layout.size()) {
            return std::ptr::null_mut();
        }
        // SAFETY: the caller's.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, block: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        if is_refused(size) {
            return std::ptr::null_mut();
        }
        // SAFETY: the caller's.
        unsafe { System.realloc(block, layout, size) }
    }
}

#[global_allocator]
static HEAP: Refusing = Refusing;

/// It waits in line, and tries again each tick, instead of at once and for good. After the config's grace its group goes.
#[test]
fn a_writer_without_memory_waits() {
    for recovers in [true, false] {
        let config = Config::new(1 << 20)
            .with_slabs(SLAB as u32, 8)
            .with_grace(5);
        let mut engine = Engine::new(config);
        let track = engine.open_track(None, 0, false).unwrap();
        let group = engine.begin(track, 0).unwrap();
        REFUSES.set(true);
        REFUSED.set(0);
        for now in 0..5 {
            engine.advance(now);
            assert_eq!(engine.pop_woken(), (now > 0).then_some(1), "{now}");
            assert_eq!(engine.write(group, &[7; 100], 0), Some(Taken::Part(0)));
            assert!(engine.hold(group, 0, u64::MAX, 1), "{now}");
            assert_eq!(engine.pop_woken(), None);
            assert_eq!(engine.due(), now + 1);
        }
        assert!(REFUSED.get() > 0);
        REFUSES.set(!recovers);
        if recovers {
            // Only a try tells that there is memory again.
            assert_eq!(engine.write(group, &[7; 100], 0), Some(Taken::All));
            assert!(!engine.hold(group, 0, u64::MAX, 1));
            assert!(engine.finish(group));
        }
        engine.advance(5);
        assert_eq!(engine.pop_woken(), Some(1));
        assert_eq!(engine.write(group, &[7; 100], 0), None);
        REFUSES.set(false);
        assert_eq!(engine.group_size(track, 0) > 0, recovers);
        engine.end();
    }
}
