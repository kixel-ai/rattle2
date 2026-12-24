//! Compares the audio ring with a queue of blocks, and counts what it allocates. Rattle proves that no sample comes twice,
//! late or torn, and that neither end allocates. It proves neither that all samples arrive, nor anything of this Rust.

use lock_free::audio;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::VecDeque;

struct Counting;

thread_local! {
    static CALLS: Cell<u64> = const { Cell::new(0) };
}

// SAFETY: `System` does it all.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        CALLS.set(CALLS.get() + 1);
        // SAFETY: As the caller promises.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        CALLS.set(CALLS.get() + 1);
        // SAFETY: As the caller promises.
        unsafe { System.dealloc(at, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

const BLOCK: usize = 128;

/// SplitMix64.
struct Random(u64);

impl Random {
    fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut it = self.0;
        it = (it ^ (it >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        it = (it ^ (it >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((it ^ (it >> 31)) % end as u64) as usize
    }
}

#[test]
fn it_is_a_queue_of_blocks() {
    let steps = if cfg!(miri) { 60 } else { 4000 };
    let (mut full, mut empty, mut wrapped) = (0, 0, 0);
    let seeds = if cfg!(miri) { 6 } else { 40 };
    for seed in 0..seeds {
        let mut random = Random(seed);
        let blocks = 1 + random.below(6);
        let (mut writer, mut reader) = audio(blocks).expect("not 0");
        let mut sizes: VecDeque<usize> = VecDeque::new();
        let (mut held, mut written, mut read) = (0, 0_u32, 0_u32);
        let mut samples = [0; 5 * BLOCK];
        let mut out = [0; 5 * BLOCK];
        let before = CALLS.get();
        // The queue's own room, so that only the ring counts.
        sizes.reserve(8);
        let own = CALLS.get() - before;
        for _ in 0..steps {
            // Often small, and often a whole number of blocks.
            let count = match random.below(4) {
                0 => random.below(4),
                1 => BLOCK * random.below(6),
                _ => random.below(5 * BLOCK),
            };
            if random.below(2) == 0 {
                let mut next = written;
                samples[..count].fill_with(|| {
                    next += 1;
                    next - 1
                });
                let mut left = count;
                while left > 0 && sizes.len() < blocks {
                    sizes.push_back(left.min(BLOCK));
                    left -= left.min(BLOCK);
                }
                full += u32::from(left > 0);
                assert_eq!(writer.push(&samples[..count]), count - left);
                written += (count - left) as u32;
            } else {
                let mut left = count;
                while left > 0 {
                    if held == 0 {
                        let Some(next) = sizes.pop_front() else { break };
                        held = next;
                    }
                    let some = held.min(left);
                    held -= some;
                    left -= some;
                }
                empty += u32::from(left > 0);
                let got = reader.read(&mut out[..count]);
                assert_eq!(got, count - left);
                for sample in &out[..got] {
                    assert_eq!(*sample, read);
                    read += 1;
                }
            }
        }
        wrapped += u32::from(written as usize > 20 * blocks * BLOCK);
        assert_eq!(CALLS.get() - before - own, 0, "it allocated or freed");
    }
    assert!(full > 0 && empty > 0);
    assert!(cfg!(miri) || wrapped == seeds as u32);
}

#[test]
fn a_ring_of_none_is_none() {
    assert!(audio(0).is_none());
}
