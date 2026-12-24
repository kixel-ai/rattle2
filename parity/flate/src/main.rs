//! `parity-flate compare flate COUNT` compares `rattle/flate` with zlib-rs in both directions, on moq's own frames and on this
//! many groups of random ones. `parity-flate record flate` prints a few of moq's frames as zlib-rs sends them, for
//! `rattle/flate/frames.txt`.
//!
//! For `native.py`, `parity-flate tracks FOLDER` writes each track to a file, and
//! `parity-flate ours|zlib-rs deflate|inflate TIMES TRACK` does what `rattle/flate/flate_bench` does.

use parity_flate::compare::{Seen, Theirs, both_ways, deflated, explore};
use parity_flate::frames;
use parity_flate::run::{By, deflate, inflate};
use parity_flate::tracks::tracks;
use std::fmt::Write;

/// How many frames of each track to record.
const RECORDED: usize = 3;

fn record() -> String {
    let hex = |bytes: &[u8]| {
        bytes.iter().fold(String::new(), |mut out, it| {
            let _ = write!(out, "{it:02x}");
            out
        })
    };
    let mut out = String::new();
    for (name, groups) in frames::tracks() {
        let frames = groups.iter().enumerate().flat_map(|(group, frames)| {
            let sent = deflated(6, frames);
            frames
                .iter()
                .cloned()
                .zip(sent)
                .map(move |(plain, sent)| (group, plain, sent))
        });
        for (group, plain, sent) in frames.take(RECORDED) {
            let _ = writeln!(out, "{name}/{group} {} {}", hex(&sent), hex(&plain));
        }
    }
    out
}

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    match &words.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["record", "flate"] => print!("{}", record()),
        ["tracks", folder] => {
            for it in tracks() {
                std::fs::write(format!("{folder}/{}", it.name), it.bytes()).expect("a folder");
            }
        }
        [by, what, times, track] => {
            let by = if *by == "ours" { By::Ours } else { By::ZlibRs };
            let run = if *what == "deflate" { deflate } else { inflate };
            let track = tracks().into_iter().find(|it| it.name == *track);
            let frames = track.expect("one of moq's tracks").frames;
            println!("{}", run(by, &frames, times.parse().expect("a count")));
        }
        ["compare", "flate", count] => compare(count.parse().expect("a count")),
        _ => panic!("no such command"),
    }
}

fn compare(count: u64) {
    let (mut writer, mut reader, mut theirs) = (
        flate::Encoder::new(),
        flate::Decoder::new(),
        Theirs::default(),
    );
    println!(
        "{:10} {:>6} {:>8} {:>8} {:>8}",
        "track", "frames", "bytes", "zlib-rs", "ours"
    );
    for (name, groups) in frames::tracks() {
        let (mut frames, mut plain, mut sizes) = (0, 0, [0, 0]);
        for group in &groups {
            let sent = both_ways(&mut writer, &mut reader, &mut theirs, 6, group);
            frames += group.len();
            plain += group.iter().map(Vec::len).sum::<usize>();
            for (size, sent) in sizes.iter_mut().zip(sent) {
                *size += sent.iter().map(Vec::len).sum::<usize>();
            }
        }
        println!(
            "{name:10} {frames:6} {plain:8} {:8} {:8}",
            sizes[1], sizes[0]
        );
    }
    let mut all = Seen::default();
    std::thread::scope(|scope| {
        let runs: Vec<_> = (0..4)
            .map(|seed| scope.spawn(move || explore(count.div_ceil(4), seed)))
            .collect();
        for run in runs {
            all += run.join().expect("they agree");
        }
    });
    println!("{count} random groups: {all:?}");
}
