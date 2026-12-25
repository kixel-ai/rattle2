use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

/// Rust's allocator, which has no memory for a thread while that is in [`starved`], and counts what each thread holds. A test
/// installs it: `#[global_allocator] static HEAP: sim::FaultAlloc = sim::FaultAlloc;`.
pub struct FaultAlloc;

thread_local! {
    static IS_STARVED: Cell<bool> = const { Cell::new(false) };
    /// How often there was no memory.
    static REFUSED: Cell<usize> = const { Cell::new(0) };
    /// The bytes that this thread took and didn't give back. Less than 0 if it freed what another took.
    static HELD: Cell<isize> = const { Cell::new(0) };
}

fn is_refused() -> bool {
    let is_starved = IS_STARVED.get();
    if is_starved {
        REFUSED.set(REFUSED.get().wrapping_add(1));
    }
    is_starved
}

fn hold(bytes: usize) {
    HELD.set(HELD.get().wrapping_add_unsigned(bytes));
}

/// Counts a new block, if it is one.
fn counted(block: *mut u8, layout: Layout) -> *mut u8 {
    if !block.is_null() {
        hold(layout.size());
    }
    block
}

// SAFETY: `System` does it all, and a null pointer says that there is no memory.
unsafe impl GlobalAlloc for FaultAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if is_refused() {
            return std::ptr::null_mut();
        }
        // SAFETY: As the caller promises.
        counted(unsafe { System.alloc(layout) }, layout)
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if is_refused() {
            return std::ptr::null_mut();
        }
        // SAFETY: As the caller promises.
        counted(unsafe { System.alloc_zeroed(layout) }, layout)
    }

    unsafe fn realloc(&self, block: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        if is_refused() {
            return std::ptr::null_mut();
        }
        // SAFETY: As the caller promises.
        let new = unsafe { System.realloc(block, layout, size) };
        if !new.is_null() {
            hold(size);
            HELD.set(HELD.get().wrapping_sub_unsigned(layout.size()));
        }
        new
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        HELD.set(HELD.get().wrapping_sub_unsigned(layout.size()));
        // SAFETY: As the caller promises.
        unsafe { System.dealloc(block, layout) }
    }
}

/// The bytes that this thread took and didn't give back, to see a leak. Always 0 without [`FaultAlloc`].
pub fn held() -> isize {
    HELD.get()
}

/// Calls this while each allocation of this thread fails, and says how many did. Only what never aborts for that may be called, so
/// have the adapter's own bookkeeping outside. A panic aborts too, as it takes memory.
///
/// It panics if [`FaultAlloc`] isn't the global allocator, as nothing would fail then.
pub fn starved<T>(act: impl FnOnce() -> T) -> (T, usize) {
    assert!(!IS_STARVED.get(), "it is starved already");
    IS_STARVED.set(true);
    let layout = Layout::new::<u64>();
    // SAFETY: The size isn't 0.
    let probe = std::hint::black_box(unsafe { std::alloc::alloc(layout) });
    if !probe.is_null() {
        IS_STARVED.set(false);
        // SAFETY: It is from there, with this layout.
        unsafe { std::alloc::dealloc(probe, layout) };
        panic!("FaultAlloc isn't the global allocator, so no allocation fails");
    }
    let before = REFUSED.get();
    let result = act();
    IS_STARVED.set(false);
    (result, REFUSED.get().wrapping_sub(before))
}
