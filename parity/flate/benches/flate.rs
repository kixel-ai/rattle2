//! What moq's frames cost with our codec and with zlib-rs, for `snek rs bench`. Each writes, or reads what zlib-rs sent
//! for, all frames of a track once.

use parity_flate::run::{By, deflate, inflate};
use parity_flate::tracks::{Track, extremes, tracks};
use std::fmt;
use swole::bench;

#[derive(Clone, Copy)]
struct Case {
    /// Which of the tracks.
    track: usize,
    by: By,
}

/// The names of the tracks and how many frames each has.
const TRACKS: [(&str, usize); 12] = [
    ("telemetry", 256),
    ("routes", 256),
    ("stats", 256),
    ("log", 256),
    ("catalog", 64),
    ("inflate", 32),
    ("updates", 32),
    ("tiny1", 256),
    ("tiny4", 256),
    ("tiny32", 256),
    ("text", 1),
    ("noise", 1),
];

impl fmt::Display for Case {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (name, frames) = TRACKS[self.track];
        write!(f, "{name}x{frames}/{:?}", self.by)
    }
}

fn cases() -> Vec<Case> {
    let ways = [
        By::ZlibRs,
        By::ZlibRsNew,
        By::Ours,
        By::OursNew,
        By::Model,
        By::ModelNew,
    ];
    let each = |track| ways.map(|by| Case { track, by });
    (0..TRACKS.len()).flat_map(each).collect()
}

fn track(case: Case) -> (By, Track) {
    let mut all = tracks();
    all.extend(extremes());
    let track = all.swap_remove(case.track);
    assert_eq!((track.name, track.frames.len()), TRACKS[case.track]);
    (case.by, track)
}

#[bench(args = cases(), setup = track)]
fn write((by, track): &(By, Track)) -> usize {
    deflate(*by, &track.frames, 1)
}

#[bench(args = cases(), setup = track)]
fn read((by, track): &(By, Track)) -> usize {
    inflate(*by, &track.frames, 1)
}

fn main() {
    swole::main();
}
