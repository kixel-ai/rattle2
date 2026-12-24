//! moq-net's own priority queue, which `rattle/moq_priority` ports, under the cases that the port has.

#[path = "../../../.tmp/priority/cases.rs"]
pub mod cases;
#[path = "../../../.tmp/priority/priority.rs"]
#[allow(clippy::all, dead_code, unfulfilled_lint_expectations)]
mod priority;
#[path = "../../../.tmp/priority/track.rs"]
mod track;
#[path = "../../words.rs"]
mod words;

// The port's cases name it as a module of their crate.
use ::kio;
use rand::{Rng, RngExt, SeedableRng};
use rand_pcg::Pcg64Mcg;
use words::Work;

/// Runs that many random scripts on both, and compares the ranks, the send orders and the wakes.
pub fn run() {
    let (_, Work::Compare(count)) = words::asked() else {
        panic!("moq_priority records no answers");
    };
    let mut steps = 0;
    for seed in 0..count {
        let bytes = script(seed);
        steps += bytes.len() / 3;
        let (moq, ours) = (cases::queue_cases(&bytes), port::queue_cases(&bytes));
        assert_eq!(
            moq, ours,
            "moq-net's hash and ours of seed {seed}: {bytes:?}"
        );
    }
    println!("{count} scripts with {steps} steps agree");
}

/// Three bytes for each step. Half of the scripts open and close about as many streams, so that they stay near the 255 places,
/// and the others pass them by far, or never reach them.
fn script(seed: u64) -> Vec<u8> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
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
    bytes
}
