//! The loops of `kernels` beside hand-written Rust, for `just simd-bench`.

use kernels::{fill_bulk, fill_loop, find, move_bulk, move_loop};
use std::hint::black_box;
use std::fmt;
use swole::bench;

#[derive(Clone, Copy)]
struct Length(usize);

impl fmt::Display for Length {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}B", self.0)
    }
}

/// A parameter set, a small frame and a large one.
const UNITS: [Length; 3] = [Length(24), Length(1200), Length(30_000)];

/// A unit of H.264 as an encoder writes it, so any bytes but `0 0 0` to `0 0 3`, up to the next start code.
fn unit(length: Length) -> Box<[u8]> {
    let mut state = 1u64;
    let mut bytes: Vec<u8> = (0..length.0 - 3)
        .map(|_| {
            state = state
                .wrapping_mul(0x5851f42d4c957f2d)
                .wrapping_add(0x14057b7ef767814f);
            (state >> 33) as u8
        })
        .collect();
    for at in 2..bytes.len() {
        if bytes[at - 2..at] == [0, 0] && bytes[at] <= 3 {
            bytes[at] = 4;
        }
    }
    // Or the code would begin a place early.
    *bytes.last_mut().expect("a byte") = 0x80;
    bytes.extend([0, 0, 1]);
    bytes.into()
}

#[bench(args = UNITS, setup = unit)]
fn code_simd(it: &mut Box<[u8]>) -> Option<usize> {
    find(it)
}

/// What `moq_mux_core` does.
#[bench(args = UNITS, setup = unit)]
fn code_loop(it: &mut Box<[u8]>) -> Option<usize> {
    moq_mux_core::find_start_code(it).map(|it| it.at())
}

/// What moq does. It picks AVX2 as it runs.
#[bench(args = UNITS, setup = unit)]
fn code_memchr(it: &mut Box<[u8]>) -> Option<usize> {
    memchr::memmem::find(it, &[0, 0, 1])
}

/// Bytes that an attacker would pick: each 1 could end a start code.
fn ones(length: Length) -> Box<[u8]> {
    vec![1; length.0].into()
}

#[bench(args = UNITS, setup = ones)]
fn ones_simd(it: &mut Box<[u8]>) -> Option<usize> {
    find(it)
}

#[bench(args = UNITS, setup = ones)]
fn ones_loop(it: &mut Box<[u8]>) -> Option<usize> {
    moq_mux_core::find_start_code(it).map(|it| it.at())
}

#[bench(args = UNITS, setup = ones)]
fn ones_memchr(it: &mut Box<[u8]>) -> Option<usize> {
    memchr::memmem::find(it, &[0, 0, 1])
}

// ---- Slots, 1,200 words

fn words() -> Box<[u64]> {
    (0..1200).collect()
}

#[bench(setup = words)]
fn slots_fill_bulk(it: &mut Box<[u64]>) {
    fill_bulk(black_box(it), black_box(7));
}

#[bench(setup = words)]
fn slots_fill_loop(it: &mut Box<[u64]>) {
    fill_loop(black_box(it), black_box(7));
}

#[bench(setup = words)]
fn slots_move_bulk(it: &mut Box<[u64]>) -> u64 {
    move_bulk(black_box(it))
}

#[bench(setup = words)]
fn slots_move_loop(it: &mut Box<[u64]>) -> u64 {
    move_loop(black_box(it))
}

fn main() {
    swole::main();
}
