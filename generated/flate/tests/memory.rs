//! What a decoder keeps from group to group.

use flate::{Decoder, Encoder};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Counting;

thread_local! {
    static LARGE: Cell<usize> = const { Cell::new(0) };
}

/// Neither a frame nor a segment of this test has as much.
const WINDOW: usize = 16 * 1024;

// SAFETY: `System` does it all.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        LARGE.set(LARGE.get() + usize::from(layout.size() >= WINDOW));
        // SAFETY: As the caller promises.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        // SAFETY: As the caller promises.
        unsafe { System.dealloc(at, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

#[test]
fn a_reset_keeps_the_window() {
    // Together they fill more than a window.
    let frames: Vec<_> = (0..40_u8).map(|it| vec![it; 4000]).collect();
    let mut writer = Encoder::new();
    let sent: Vec<_> = frames.iter().map(|it| writer.frame(it)).collect();
    let mut decoder = Decoder::new();
    let mut group = || {
        decoder.reset();
        let before = LARGE.get();
        for (frame, sent) in frames.iter().zip(&sent) {
            let mut segments = decoder.frame(sent, frame.len()).expect("whole");
            assert!(segments.next().as_ref() == Some(frame) && segments.next().is_none());
        }
        LARGE.get() - before
    };
    assert!(group() > 0, "the first makes a window");
    assert_eq!([group(), group()], [0, 0], "the others have it");
}
