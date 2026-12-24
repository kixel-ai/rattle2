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

/// What becomes of a rendition beside its groups, with all the bytes that `cases.rt` reads for it.
fn event(random: &mut impl Rng, out: &mut Vec<u8>) {
    let any: u8 = random.random();
    let few = random.random_range(0..4);
    match random.random_range(0..112) {
        // The catalog has another config, mostly with the size that keyframes have by now.
        0..45 => {
            let change = (any & 0xf8) + if random.random_bool(0.8) { 0 } else { few + 4 };
            out.extend([22, change]);
            if change / 32 % 4 != 0 {
                out.push(random.random());
            }
            // Neither another interval nor a max age.
            out.extend([0, 0, few, random.random_range(0..12)]);
        }
        45..55 => out.extend([26, few, any]),
        55..62 => out.extend([27, 1, any]),
        62..68 => out.extend([14, any]),
        68..73 => out.extend([19, any]),
        73..80 => out.extend([20, any, 0]),
        80..86 => out.push(21),
        86..94 => out.extend([29, few, any]),
        94..97 => out.push(30),
        97 => out.extend([28, [1, 2, 7, 1][usize::from(few)]]),
        // It fails. Then the publisher may restart, and the next track have the size that the picture changed to.
        98 => {
            if random.random_bool(0.3) {
                // Its first group is the last one's newest again, whose picture changed.
                out.extend([0, 5, 0, 0, 17, 22, 6 + any % 2, 0, 0, 1, 1, 28, 5, 1, 1]);
            }
            out.extend([28, 3]);
            if random.random_bool(0.7) {
                out.extend([27, 1, any, 22, 0, 0, 0, few, random.random_range(0..12)]);
            }
        }
        // The catalog drops it, and has it once more.
        99..103 => {
            out.extend([28, 1]);
            if random.random_bool(0.5) {
                out.extend([0, few, 0, 0, 0]);
            }
            if random.random_bool(0.3) {
                out.extend([27, 1, any]);
            }
            out.extend([22, 0, 0, 0, few, random.random(), random.random(), any]);
        }
        103 => out.extend([28, 5, 0, 0]),
        // Another recording, or the same reads more or less at once.
        104..107 => out.extend([28, 8, pace(random)]),
        _ => out.extend([28, 12, pace(random)]),
    }
}

/// How many segments a recording reads after each step, and seldom that the track no longer serves them.
fn pace(random: &mut impl Rng) -> u8 {
    let count = [0, 1, 2, 7][random.random_range(0..4)];
    count + if random.random_bool(0.1) { 8 } else { 0 }
}

/// What becomes of the parts: mostly a few more of the newest segments that wait for them, or all.
fn cuts(random: &mut impl Rng, out: &mut Vec<u8>) {
    for _ in 0..random.random_range(0..4) {
        // Mostly after the newest group came.
        let op =
            128 + 32 * random.random_range(0..4) + if random.random_bool(0.1) { 16 } else { 0 };
        let any: u8 = random.random();
        match random.random_range(0..40) {
            0 => out.extend([op + 10, any % 4]),
            1 => out.push(op + 11),
            2 => out.extend([op + 12, any]),
            3 => out.extend([op + 13, any]),
            4..8 => out.push(op + 14),
            _ => {
                let which = [0, 0, 0, 1, 2, any][random.random_range(0..6)];
                let count = random.random_range(0..5) + 5 * random.random_range(0..4);
                let is_many = random.random_bool(0.002);
                out.extend([op + any % 10, which]);
                out.push(if is_many { 0xab } else { count });
                // About half a second, or anything.
                match random.random_range(0..12) {
                    0 => out.extend([1 + 8 * (any % 32), any]),
                    1 => out.extend([any, any, any]),
                    2..5 => out.extend([4 + 8 * 15, any]),
                    _ => out.extend([34, any]),
                }
                if is_many {
                    out.push(0xcd);
                }
            }
        }
    }
}

/// Tracks that are replaced, between groups that are mostly regular.
pub fn replace(random: &mut impl Rng) -> Vec<u8> {
    tracks(random, false)
}

/// The same with the parts of segments.
pub fn low_latency(random: &mut impl Rng) -> Vec<u8> {
    tracks(random, true)
}

fn tracks(random: &mut impl Rng, has_parts: bool) -> Vec<u8> {
    if random.random_bool(0.2) {
        return any(random);
    }
    let mut out = bytes(random, 8);
    if has_parts {
        out.push(random.random_range(0..8));
    }
    if random.random_bool(0.5) {
        out.extend([28, 8, pace(random)]);
    }
    let step: u8 = random.random();
    let is_ended = random.random_bool(0.5);
    let often = [0.05, 0.2, 0.5][random.random_range(0..3)];
    for _ in 0..random.random_range(0..60) {
        let step = if random.random_bool(0.05) {
            random.random()
        } else {
            step
        };
        let late = if random.random_bool(0.03) { 255 } else { 0 };
        out.extend([0, step, 0, late]);
        if late == 255 {
            out.push(random.random());
        }
        // A keyframe may have another size, and the start another step.
        out.push(match random.random_range(0..20) {
            0..3 => 1 + 16 * random.random_range(0..8),
            3 => random.random(),
            _ => 0,
        });
        if is_ended {
            out.extend([16, step]);
        }
        while random.random_bool(often) {
            event(random, &mut out);
        }
        if has_parts {
            cuts(random, &mut out);
        }
    }
    out.extend(bytes(random, 4));
    out
}
