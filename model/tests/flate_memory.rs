//! What a frame can make a decoder allocate. Rattle proves a bound for the segments and the window; this measures all of
//! it, with this Rust and the allocator.

use rattle_model::{Decoder, Encoder, Error};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Counting;

thread_local! {
    static CALLS: Cell<usize> = const { Cell::new(0) };
    static HELD: Cell<isize> = const { Cell::new(0) };
    static MOST: Cell<isize> = const { Cell::new(0) };
}

// SAFETY: `System` does it all.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        CALLS.set(CALLS.get() + 1);
        HELD.set(HELD.get() + layout.size() as isize);
        MOST.set(MOST.get().max(HELD.get()));
        // SAFETY: As the caller promises.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        HELD.set(HELD.get() - layout.size() as isize);
        // SAFETY: As the caller promises.
        unsafe { System.dealloc(at, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// How often `run` allocates, and how much it holds at most beyond what was there before.
fn allocated<T>(run: impl FnOnce() -> T) -> (T, usize, usize) {
    let (calls, held) = (CALLS.get(), HELD.get());
    MOST.set(held);
    let result = run();
    (result, CALLS.get() - calls, (MOST.get() - held) as usize)
}

const KIB: usize = 1024;
const MIB: usize = 1024 * KIB;

/// Empty stored blocks and then a last few bytes, in a frame of at most this size.
fn hollow(len: usize) -> Vec<u8> {
    let few = b"\x00\x03\x00\xfc\xffmoq\x00";
    let mut sent = [0, 0, 0, 0xff, 0xff].repeat((len - few.len()) / 5);
    sent.extend(few);
    sent
}

#[test]
fn a_frame_costs_what_it_holds() {
    let mut decoder = Decoder::new();
    let sent = hollow(32 * KIB);
    let (answer, _, most) = allocated(|| decoder.frame(&sent, 32 * MIB));
    assert_eq!(answer, Err(Error::WrongSize));
    println!("{} bytes that say 32 MiB and give 3: {most}", sent.len());
    // A window, which is all that is there for as long as the frame gives nothing.
    assert!(most < sent.len() + 112 * KIB, "{most}");
}

#[test]
fn a_frame_too_short_for_its_size_costs_nothing() {
    let mut decoder = Decoder::new();
    let sent = hollow(16 * KIB);
    let (answer, calls, _) = allocated(|| decoder.frame(&sent, 32 * MIB));
    assert_eq!((answer, calls), (Err(Error::WrongSize), 0));
}

#[test]
#[cfg_attr(miri, ignore = "it would take hours")]
fn more_costs_in_proportion() {
    for given in [
        0,
        1,
        KIB,
        40 * KIB,
        65 * KIB,
        MIB / 2 + 1,
        MIB - 1,
        MIB + 1,
        5 * MIB / 2,
        9 * MIB,
    ] {
        let sent = Encoder::new()
            .frame(&vec![7; given])
            .expect("it compresses");
        let mut decoder = Decoder::new();
        let (answer, _, most) = allocated(|| decoder.frame(&sent, given));
        let answer = answer.expect("whole");
        assert_eq!(answer.iter().map(|it| it.len()).sum::<usize>(), given);
        println!("{} bytes that give {given}: {most}", sent.len());
        assert!(most <= sent.len() + 3 * given + 192 * KIB, "{most}");
    }
}

#[test]
fn fixed_codes_need_no_tables() {
    // A stored block, one with the fixed codes, and one with its own.
    let stored = b"\x00\x03\x00\xfc\xffmoq\x00".to_vec();
    let fixed = Encoder::new().frame(b"moq").expect("it compresses");
    assert_eq!(fixed[0] >> 1 & 3, 1);
    let own: Vec<u8> = (0..4096u32)
        .map(|it| (it.wrapping_mul(2_654_435_761) >> 24) as u8 % 23)
        .collect();
    let made = Encoder::new().frame(&own).expect("it compresses");
    assert_eq!(made[0] >> 1 & 3, 2);
    let calls = |sent: &[u8], size| {
        let mut decoder = Decoder::new();
        let (answer, calls, _) = allocated(|| decoder.frame(sent, size));
        assert!(answer.is_ok());
        calls
    };
    assert_eq!(calls(&fixed, 3), calls(&stored, 3));
    assert!(calls(&made, own.len()) > calls(&fixed, 3));
}
