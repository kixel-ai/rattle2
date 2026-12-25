//! The arithmetic decoding engine.

use h264_cabac_spike::Engine;
use kodecs_h264::spike::Bins as Real;
use rand::RngExt;
use rand::rngs::StdRng;

use crate::run::Target;

#[path = "../../../generated/h264_cabac_spike/tests/script/mod.rs"]
mod script;

use script::{Bins, answers};

pub const TARGETS: &[Target] = &[Target {
    name: "engine",
    real: |bytes| answers::<Real>(bytes),
    ours: |bytes| answers::<Engine>(bytes),
    input,
    label,
    recorded: 60,
}];

fn label(answer: &[u8]) -> String {
    let end = if answer.last() == Some(&2) {
        "has no next engine"
    } else {
        "goes on"
    };
    format!("{end}, {} bytes", answer.len().next_power_of_two())
}

fn input(rng: &mut StdRng) -> Vec<u8> {
    let count: u8 = rng.random_range(1..60);
    let kinds: &[u8] = [
        &[0, 1, 2, 3, 4][..],
        &[0, 5],
        &[0, 5, 6],
        &[0, 1, 2, 3, 4, 5, 6, 7],
        &[7],
    ][rng.random_range(0..5)];
    let steps = (0..count)
        .map(|_| kinds[rng.random_range(0..kinds.len())] | rng.random_range(0..32u8) << 3);
    let mut bytes: Vec<u8> = std::iter::once(count)
        .chain(steps.collect::<Vec<_>>())
        .collect();
    bytes.extend((0..16).map(|_| rng.random::<u8>()));
    let size = [0, 1, 7, 8, 9, 40, 200][rng.random_range(0..7)];
    // The most that bypass bins can be, or the least, or neither.
    let kind = rng.random_range(0..4);
    bytes.extend((0..size).map(|_| match kind {
        0 => 0,
        1 => 0xfd,
        _ => rng.random(),
    }));
    bytes
}

impl<'a> Bins<'a> for Real<'a> {
    type Context = u8;

    fn context(state: u8) -> u8 {
        state
    }

    fn state(context: &u8) -> u8 {
        context & 0x7f
    }

    fn start(data: &'a [u8], at: usize) -> Option<Self> {
        Real::start(data, at)
    }

    fn resume(data: &'a [u8], consumed: u64, offset: u64, range: u64) -> Option<Self> {
        Some(Real::resume(data, consumed as usize, offset, range))
    }

    fn consumed(&self) -> u64 {
        Real::consumed(self) as u64
    }

    fn offset(&self) -> u64 {
        Real::offset(self)
    }

    fn range(&self) -> u64 {
        Real::range(self)
    }

    fn decision(&mut self, ctx: &mut u8) -> bool {
        Real::decision(self, ctx)
    }

    fn bypass(&mut self) -> bool {
        Real::bypass(self)
    }

    fn terminate(mut self) -> Result<Self, u64> {
        if Real::terminate(&mut self) {
            Err(Real::consumed(&self) as u64)
        } else {
            Ok(self)
        }
    }

    fn exp_golomb(&mut self, k: u32) -> Option<u32> {
        Real::exp_golomb(self, k)
    }
}
