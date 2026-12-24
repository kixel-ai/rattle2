//! Runs random calls on moq-net's own priority queue and on the translation of its port, and compares the ranks, the send
//! orders and the wakes, for `just priority`.

use parity_priority::real::cases;
use rand::{Rng, RngExt, SeedableRng};
use rand_pcg::Pcg64Mcg;

fn main() {
    let count: u64 = std::env::args().nth(1).map_or(1000, |it| it.parse().expect("a number"));
    let mut steps = 0;
    for seed in 0..count {
        let mut rng = Pcg64Mcg::seed_from_u64(seed);
        // Three bytes for each step. Half of the scripts open and close about as many streams, so that they stay near the 255
        // places, and the others pass them by far, or never reach them.
        let mut bytes = vec![0; 3 * rng.random_range(1..=300)];
        rng.fill_bytes(&mut bytes);
        if seed % 2 == 0 {
            for step in bytes.chunks_exact_mut(3) {
                // One in 40 opens 50 streams at once.
                step[0] = match rng.random_range(0..40) {
                    0 => 3,
                    it @ 1..15 => it % 3,
                    15..30 => 4,
                    it => (it % 3) as u8 + 5 + (step[0] & 0xf8),
                };
            }
        }
        steps += bytes.len() / 3;
        let (moq, ours) = (cases::queue_cases(&bytes), moq_priority::queue_cases(&bytes));
        assert_eq!(moq, ours, "seed {seed}: {bytes:?}");
    }
    println!("{count} scripts with {steps} steps agree");
}
