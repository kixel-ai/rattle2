//! Compares the translations of `rattle/aac_bits_spike` and `rattle/aac_dsp_spike` with oxideav-aac, on random inputs and inside
//! its decoder, and with FFmpeg.

pub mod bits;
pub mod errors;
pub mod ffmpeg;
pub mod filters;
pub mod hooks;
pub mod vectors;
#[path = "../../words.rs"]
mod words;

use words::Work;

/// Compares that many random inputs of a crate, as `snek parity` asks, or decodes all streams in a folder: `vectors FOLDER`.
pub fn main() {
    let folder: Vec<_> = std::env::args().skip(1).collect();
    if let [word, folder] = &folder[..]
        && word == "vectors"
    {
        return vectors::compare(folder.as_ref());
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
