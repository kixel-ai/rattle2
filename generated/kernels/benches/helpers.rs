//! What each of `core`'s small helpers saves, and what a window of bytes and bits could save `kuic_buffer`.

use kernels::*;
use std::hint::black_box;
use swole::bench;

const LEN: usize = 1200;

fn words() -> Vec<u64> {
    let mut state = 1u64;
    (0..LEN)
        .map(|_| {
            state = state
                .wrapping_mul(0x5851f42d4c957f2d)
                .wrapping_add(0x14057b7ef767814f);
            state ^ (state >> 29)
        })
        .collect()
}

fn bytes() -> Vec<u8> {
    (0..LEN).map(|it| (it % 250) as u8 + 3).collect()
}

fn floats() -> Vec<f64> {
    (0..LEN).map(|it| it as f64 * 1.7).collect()
}

macro_rules! benches {
    ($($name:ident($setup:ident) = $run:expr;)*) => {$(
        #[bench(setup = $setup)]
        fn $name(it: &mut Vec<benches!(@ $setup)>) -> u64 {
            let run: fn(&mut Vec<benches!(@ $setup)>) -> u64 = $run;
            run(black_box(it))
        }
    )*};
    (@ words) => { u64 };
    (@ bytes) => { u8 };
    (@ floats) => { f64 };
}

benches! {
    cbrt_nearest(floats) = |it| { cube_roots(it); 0 };
    cbrt_std(floats) = |it| { it.iter_mut().for_each(|it| *it = it.cbrt()); 0 };
    disjoint_helper(words) = |it| { for at in 0..100 { swap_disjoint(it, at, black_box(at + 7)); } 0 };
    disjoint_split(words) = |it| { for at in 0..100 { swap_split(it, at, black_box(at + 7)); } 0 };
    bits_lowest_one(words) = |it| places_lowest(it);
    bits_trailing_zeros(words) = |it| places_zeros(it);
    wide_carrying(words) = |it| scale_carrying(it, black_box(977));
    wide_u128(words) = |it| scale_wide(it, black_box(977));
    choice_select(words) = |it| below_select(it, black_box(1 << 63));
    choice_if(words) = |it| below_if(it, black_box(1 << 63));
    equal_in_bulk(bytes) = |it| { let other = it.clone(); u64::from(equal_bulk(it, black_box(&other))) };
    equal_by_loop(bytes) = |it| { let other = it.clone(); u64::from(equal_loop(it, black_box(&other))) };
    copy_in_bulk(bytes) = |it| copy_bulk(it).len() as u64;
    copy_by_loop(bytes) = |it| copy_loop(it).len() as u64;
    last_rfind_byte(bytes) = |it| last_bulk(it, 1).map_or(0, |it| it as u64);
    last_by_loop(bytes) = |it| last_loop(it, 1).map_or(0, |it| it as u64);
}

// ---- The window of a stream assembler with very many gaps

/// As in `parity/kuic/benches/buffer.rs`: every other frame, those between them, and then all is read.
const GAPS: usize = 2100;
const FRAME: usize = 600;

/// By hand: the bytes, and a bit for each that came.
#[derive(Default)]
struct Window {
    bytes: Vec<u8>,
    came: Vec<u64>,
    buffered: u64,
}

impl Window {
    fn write(&mut self, start: usize, bytes: &[u8]) {
        let end = start + bytes.len();
        if self.bytes.len() < end {
            self.bytes.resize(end, 0);
            self.came.resize(end.div_ceil(64), 0);
        }
        let mut at = start;
        while at < end {
            let (word, low) = (at / 64, at % 64);
            let count = (64 - low).min(end - at);
            let mask = (u64::MAX >> (64 - count)) << low;
            let old = self.came[word] & mask;
            let from = &bytes[at - start..][..count];
            if old == 0 {
                self.bytes[at..][..count].copy_from_slice(from);
            } else {
                // The first byte that came for a place stays.
                for (k, byte) in from.iter().enumerate() {
                    if old >> (low + k) & 1 == 0 {
                        self.bytes[at + k] = *byte;
                    }
                }
            }
            self.came[word] |= mask;
            self.buffered += u64::from((mask & !old).count_ones());
            at += count;
        }
    }

    /// Up to the first gap.
    fn read(&mut self) -> Vec<u8> {
        let full = self.came.iter().take_while(|it| **it == u64::MAX).count();
        let more = self.came.get(full).map_or(0, |it| it.trailing_ones() as usize);
        let count = (64 * full + more).min(self.bytes.len());
        self.buffered -= count as u64;
        self.bytes[..count].to_vec()
    }
}

fn frame() -> Vec<u8> {
    vec![7; FRAME]
}

#[bench(setup = frame)]
fn window_of_bits(it: &mut Vec<u8>) -> usize {
    let mut window = Window::default();
    for first in [1, 0] {
        for index in 0..GAPS {
            window.write((2 * index + first) * FRAME, it);
        }
    }
    let count = window.read().len();
    assert_eq!((count, window.buffered), (2 * GAPS * FRAME, 0));
    count
}

fn main() {
    swole::main();
}
