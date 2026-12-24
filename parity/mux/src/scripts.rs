//! Scripts for the writer and the jitter buffer, whose bytes are choices.

use crate::inputs::{bytes, fragment};
use rand::RngExt;
use rand_pcg::Pcg64Mcg;

/// A script for frames. Most of the choices are its bytes' own.
pub fn writer(random: &mut Pcg64Mcg) -> Vec<u8> {
    let count = random.random_range(20..120);
    bytes(random, count)
}

/// A script for a stream of up to three tracks.
pub fn stream(random: &mut Pcg64Mcg) -> Vec<u8> {
    let count = random.random_range(20..300);
    bytes(random, count)
}

/// A script for a broadcast whose catalog changes.
pub fn catalog(random: &mut Pcg64Mcg) -> Vec<u8> {
    let count = random.random_range(30..500);
    bytes(random, count)
}

/// Up to three renditions of a catalog.
pub fn renditions(random: &mut Pcg64Mcg) -> Vec<u8> {
    let count = random.random_range(40..240);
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

/// Random steps, or a feed that runs steadily for minutes and lags now and then.
pub fn jitter(random: &mut Pcg64Mcg) -> Vec<u8> {
    let count = match random.random_range(0..4) {
        0 => random.random_range(12..40),
        1 | 2 => random.random_range(40..160),
        _ => return steady(random),
    };
    bytes(random, count)
}

/// As `Run::step` in `rattle/moq_jitter/src/cases.rt` reads them.
fn steady(random: &mut Pcg64Mcg) -> Vec<u8> {
    let mut script = bytes(random, 13);
    // At most 32 MiB, and one frame in 100 to 1,000 ms.
    script[0] = script[0] & 0b0111_1111 | 0b1000;
    script.extend([16 + 32 * random.random_range(4..8), 0, random.random()]);
    let paces = random.random_range(2..12);
    let mut pace = random.random();
    for _ in 0..paces {
        if random.random_range(0..4) == 0 {
            pace = random.random();
        }
        let tracks = 32 * random.random_range(0..8);
        script.extend([8 + tracks, 0, random.random_range(60..=255), 2, pace]);
        match random.random_range(0..6) {
            // One track jumps, or all, with no word of it.
            0..3 => {
                // So many times 10 or 100 ms.
                let span = 8 * random.random_range(1..32) + [3, 5][random.random_range(0..2)];
                script.extend([14 + 32 * random.random_range(6..8), random.random(), span]);
            }
            3 => script.extend(bytes(random, 4)),
            _ => {}
        }
    }
    script
}
