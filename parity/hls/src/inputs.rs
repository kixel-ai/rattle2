//! Random scripts for `rattle/hls_export/src/cases.rt`.

use rand::{Rng, RngExt};

/// Bytes of which many are alike, so that a script repeats its steps as a track does.
fn bytes(random: &mut impl Rng, count: usize) -> Vec<u8> {
    let kinds = random.random_range(1..12);
    let kinds: Vec<u8> = (0..kinds).map(|_| random.random()).collect();
    let share = random.random_range(0.0..1.0);
    let byte = |_| match random.random_bool(share) {
        true => kinds[random.random_range(0..kinds.len())],
        false => random.random(),
    };
    (0..count).map(byte).collect()
}

fn any(random: &mut impl Rng) -> Vec<u8> {
    let most = [12, 60, 400][random.random_range(0..3)];
    let count = random.random_range(0..most);
    bytes(random, count)
}

/// A group, and most often its end or a frame of it, for each step of a track that is mostly regular.
///
/// `reach` is what follows a group's media, `others` the other steps, and `crowds` how often many groups come at once.
fn steps(random: &mut impl Rng, out: &mut Vec<u8>, reach: &[u8], others: &[u8], crowds: f64) {
    let step: u8 = random.random();
    let is_ended = random.random_bool(0.4);
    // How far from its group media starts, for some groups in a row.
    let far: u8 = random.random();
    let mut is_far = false;
    for _ in 0..random.random_range(0..120) {
        let step = if random.random_bool(0.05) {
            random.random()
        } else {
            step
        };
        is_far = random.random_bool(if is_far { 0.6 } else { 0.02 });
        let late = match random.random_range(0..40) {
            _ if is_far => vec![255, far],
            0 => vec![random.random()],
            1 => vec![255, random.random()],
            _ => vec![0],
        };
        out.extend([0, step, 0]);
        out.extend(late);
        out.extend(reach);
        let is_crowd = random.random_bool(crowds);
        out.extend(if is_crowd { &[0xab, 0xcd][..] } else { &[0] });
        if is_ended || random.random_bool(0.1) {
            // As long as the step to the next group, or not.
            let end = if random.random_bool(0.9) {
                step
            } else {
                random.random()
            };
            out.extend([others[0], end]);
        }
        if random.random_bool(0.1) {
            out.extend([
                others[random.random_range(0..others.len())],
                random.random(),
            ]);
        }
    }
}

pub fn grid(random: &mut impl Rng) -> Vec<u8> {
    if random.random_bool(0.3) {
        return any(random);
    }
    let mut out = bytes(random, 3);
    steps(random, &mut out, &[], &[10, 8, 13, 14, 15], 0.00001);
    out.extend(bytes(random, 4));
    out
}

pub fn export(random: &mut impl Rng) -> Vec<u8> {
    if random.random_bool(0.3) {
        return any(random);
    }
    let mut out = bytes(random, 12);
    steps(
        random,
        &mut out,
        &[0],
        &[18, 16, 22, 23, 24, 25, 25, 25, 28, 30, 31],
        0.001,
    );
    out.extend(bytes(random, 6));
    out
}

pub fn text(random: &mut impl Rng) -> Vec<u8> {
    any(random)
}
