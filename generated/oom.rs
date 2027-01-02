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

fn run<T>(fail: usize, build: impl FnOnce() -> T) -> (T, Counts) {
    COUNTS.set(Some(Counts {
        fail,
        ..Counts::default()
    }));
    let result = build();
    (result, COUNTS.take().unwrap())
}

pub fn counted<T>(build: impl FnOnce() -> T) -> (T, usize) {
    let (result, counts) = run(0, build);
    (result, counts.attempts)
}

pub fn sweep<T>(build: impl Fn() -> Result<T, TryReserveError>, minimum: usize) -> T {
    let (success, attempts) = counted(&build);
    let value = success.unwrap();
    assert!(attempts >= minimum);
    for fail in 1..=attempts {
        let (result, counts) = run(fail, &build);
        assert!(result.is_err(), "ignored failure at {fail}");
        assert_eq!(counts.attempts, fail, "continued after failure");
        assert_eq!(counts.freed, fail - 1, "leaked at {fail}");
    }
    value
}
