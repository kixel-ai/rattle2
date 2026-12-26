//! That `write_hex` does what `rattle/codec` says, and takes no memory for it, whatever it is given.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use stand_ins::codec::write_hex;

thread_local! {
    static TAKEN: Cell<usize> = const { Cell::new(0) };
}

struct Counting;

// SAFETY: it hands all to `System`, and counts in a `Cell` that needs no memory and no destructor.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        TAKEN.set(TAKEN.get() + 1);
        // SAFETY: the caller keeps what `alloc` asks.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        // SAFETY: it came from `System`, with this layout.
        unsafe { System.dealloc(at, layout) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// Gives what it answers, and checks that it took no memory.
fn write(bytes: &[u8], out: &mut [u8]) -> Result<usize, usize> {
    let before = TAKEN.get();
    let result = write_hex(bytes, out);
    assert_eq!(TAKEN.get(), before);
    result
}

#[test]
fn every_byte_has_its_digits() {
    let bytes: Vec<u8> = (0..=255).collect();
    let digits: String = bytes.iter().map(|it| format!("{it:02x}")).collect();
    let mut out = [b'.'; 513];
    assert_eq!(write(&bytes, &mut out), Ok(512));
    assert_eq!(out[..512], *digits.as_bytes());
    assert_eq!(out[512], b'.');
}

#[test]
fn what_does_not_fit_is_not_written() {
    for len in 0..6 {
        for room in 0..12 {
            let mut out = vec![b'.'; room];
            let result = write(&vec![0xa5; len], &mut out);
            if len * 2 <= room {
                assert_eq!(result, Ok(len * 2));
                assert_eq!(
                    out,
                    ["a5".repeat(len), ".".repeat(room - len * 2)]
                        .concat()
                        .as_bytes()
                );
            } else {
                assert_eq!(result, Err(room / 2));
                assert_eq!(out, vec![b'.'; room]);
            }
        }
    }
    // The digits of these would take 32 MiB.
    let many = vec![7; if cfg!(miri) { 1 << 10 } else { 1 << 24 }];
    assert_eq!(write(&many, &mut [0; 9]), Err(4));
}
