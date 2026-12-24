//! Scripts for the writer and the jitter buffer, whose bytes are choices.

use crate::inputs::{bytes, fragment};
use rand::RngExt;
use rand_pcg::Pcg64Mcg;

/// A script for frames. Most of the choices are its bytes' own.
pub fn writer(random: &mut Pcg64Mcg) -> Vec<u8> {
    let count = random.random_range(20..120);
    bytes(random, count)
}

pub fn remux(random: &mut Pcg64Mcg) -> Vec<u8> {
    // No scale of its own, nor cadence, so that the fragment starts at the same place.
    let options = random.random::<u8>() & 0b1100_1111 | 0b0010_1000;
    let mut data = vec![options, random.random(), random.random_range(0..15)];
    data.extend(bytes(random, 9));
    data.append(&mut fragment(random));
    data
}

/// Short and long ones: some states take minutes of frames.
pub fn jitter(random: &mut Pcg64Mcg) -> Vec<u8> {
    let count = match random.random_range(0..4) {
        0 => random.random_range(12..40),
        1 | 2 => random.random_range(40..160),
        _ => random.random_range(160..600),
    };
    bytes(random, count)
}
