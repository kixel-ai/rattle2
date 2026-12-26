//! Compares the translations of `rattle/aac_bits_spike` and `rattle/aac_dsp_spike` with oxideav-aac, on random inputs and inside
//! its decoder, and with FFmpeg.

pub mod bits;
pub mod books;
pub mod errors;
pub mod ffmpeg;
pub mod filters;
pub mod frames;
pub mod hooks;
pub mod vectors;
#[path = "../../words.rs"]
mod words;

use words::Work;

/// Compares that many random inputs of a crate, as `snek parity` asks, or decodes all streams in a folder: `vectors FOLDER`.
/// `time` says how long each benchmark takes where swole can't, which is in wasmtime.
pub fn main() {
    let words: Vec<_> = std::env::args().skip(1).collect();
    match &words.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["vectors", folder] => return vectors::compare(folder.as_ref()),
        ["time"] => return time(),
        _ => {}
    }
    match words::asked() {
        (name, Work::Compare(count)) => match name.as_str() {
            "aac_bits_spike" => bits::compare(count),
            "aac_dsp_spike" => filters::compare(count),
            _ => panic!("this compares no {name}"),
        },
        // `cases.py` has the inputs, and Rattle's interpreter alone answers them.
        (_, Work::Record) => {}
    }
}

fn time() {
    frames::cases()
        .into_iter()
        .for_each(|it| least(&it, frames::work(it), |it| f64::from(frames::run(it))));
    books::cases()
        .into_iter()
        .for_each(|it| least(&it, books::work(it), |it| f64::from(books::run(it))));
}

/// Prints the least time a call of 200 samples, each of about a millisecond.
fn least<T>(name: &impl std::fmt::Display, mut work: T, run: fn(&mut T) -> f64) {
    let mut calls = 1;
    let mut sample = |calls: u32| {
        let start = std::time::Instant::now();
        for _ in 0..calls {
            std::hint::black_box(run(&mut work));
        }
        start.elapsed()
    };
    while sample(calls).as_micros() < 1000 {
        calls *= 2;
    }
    let least = (0..200).map(|_| sample(calls)).min().expect("some samples");
    println!(
        "{name:28} {:9.0} ns",
        least.as_nanos() as f64 / f64::from(calls)
    );
}
