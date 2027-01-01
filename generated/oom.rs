//! Fail each allocation of a generated operation in turn, on the calling test thread only.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::TryReserveError;

#[derive(Clone, Copy, Default)]
struct Counts {
    fail: usize,
    attempts: usize,
    freed: usize,
}

thread_local! {
    static COUNTS: Cell<Option<Counts>> = const { Cell::new(None) };
}

#[global_allocator]
static ALLOCATOR: Failing = Failing;

struct Failing;

// SAFETY: Forward every layout unchanged to System, except for returning null on
// the selected attempt. The default realloc and alloc_zeroed also go through alloc.
unsafe impl GlobalAlloc for Failing {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if let Some(mut counts) = COUNTS.get() {
            counts.attempts += 1;
            COUNTS.set(Some(counts));
            if counts.attempts == counts.fail {
                return std::ptr::null_mut();
            }
        }
        // SAFETY: The caller supplies a valid layout.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if let Some(mut counts) = COUNTS.get() {
            counts.freed += 1;
            COUNTS.set(Some(counts));
        }
        // SAFETY: Every successful allocation came from System.
        unsafe { System.dealloc(ptr, layout) }
    }
}

pub fn sweep<T>(build: impl Fn() -> Result<T, TryReserveError>, minimum: usize) -> T {
    let run = |fail| {
        COUNTS.set(Some(Counts {
            fail,
            ..Counts::default()
        }));
        let result = build();
        let counts = COUNTS.take().unwrap();
        (result, counts)
    };
    let (success, counts) = run(0);
    let value = success.unwrap();
    assert!(counts.attempts >= minimum);
    for fail in 1..=counts.attempts {
        let (result, counts) = run(fail);
        assert!(result.is_err(), "ignored failure at {fail}");
        assert_eq!(counts.attempts, fail, "continued after failure");
        assert_eq!(counts.freed, fail - 1, "leaked at {fail}");
    }
    value
}
