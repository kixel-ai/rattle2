//! Compares the codec with zlib-rs, on a few of moq's frames and on random ones. `just parity flate` does it for far more.

mod compare;

use compare::{Theirs, both_ways, explore};
use flate::{Decoder, Encoder};
use std::collections::BTreeMap;

fn bytes(hex: &str) -> Vec<u8> {
    let digits = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).expect("hexadecimal");
    (0..hex.len()).step_by(2).map(digits).collect()
}

#[test]
#[cfg_attr(miri, ignore = "it would take hours")]
fn moqs_frames() {
    let mut groups: BTreeMap<&str, [Vec<Vec<u8>>; 2]> = BTreeMap::new();
    for line in include_str!("../../../../rattle/flate/frames.txt").lines() {
        let mut words = line.split(' ');
        let mut next = || words.next().expect("a name, what was sent, and the frame");
        let [sent, plain] = groups.entry(next()).or_default();
        sent.push(bytes(next()));
        plain.push(bytes(next()));
    }
    assert!(groups.len() >= 7);
    let (mut writer, mut reader, mut theirs) = (Encoder::new(), Decoder::new(), Theirs::default());
    for [recorded, frames] in groups.values() {
        let [ours, other] = both_ways(&mut writer, &mut reader, &mut theirs, 6, frames);
        assert_eq!(&other, recorded);
        // Not only right, but as small, give or take a few bytes.
        let size = |sent: &[Vec<u8>]| sent.iter().map(Vec::len).sum::<usize>();
        assert!(size(&ours) <= size(&other) + size(&other) / 50 + 8);
    }
}

#[test]
#[cfg_attr(miri, ignore = "it would take hours")]
fn random_groups() {
    let seen = explore(150, 1);
    // It sees every kind of answer.
    let has_all = seen.frames > 2000 && seen.refused > 500 && seen.inside > 50;
    assert!(has_all, "{seen:?}");
}
