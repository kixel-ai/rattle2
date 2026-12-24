//! Real streams whose size changes, which `parity/mux/streams/make.sh` made. Each joins the files of a codec.

use std::collections::BTreeMap;
use std::path::Path;

use crate::Run;
use crate::video::{crowds, outcome, put};

/// Splits Annex B in front of each delimiter.
fn access_units(data: &[u8], delimiter: &[u8]) -> Vec<Vec<u8>> {
    let starts: Vec<usize> = (0..data.len())
        .filter(|&at| data[at..].starts_with(delimiter))
        .chain([data.len()])
        .collect();
    assert_eq!(starts[0], 0);
    starts
        .windows(2)
        .map(|it| data[it[0]..it[1]].to_vec())
        .collect()
}

fn ivf(data: &[u8]) -> Vec<Vec<u8>> {
    let mut rest = &data[32..];
    let mut all = Vec::new();
    while !rest.is_empty() {
        let size = u32::from_le_bytes(rest[..4].try_into().expect("4 bytes")) as usize;
        all.push(rest[12..12 + size].to_vec());
        rest = &rest[12 + size..];
    }
    all
}

/// The frames of each stream, behind the number of its codec.
fn all() -> Vec<(u8, Vec<Vec<u8>>)> {
    let mut all: BTreeMap<u8, Vec<Vec<u8>>> = BTreeMap::new();
    let mut files: Vec<_> = Path::new("parity/mux/streams")
        .read_dir()
        .expect("a folder")
        .map(|it| it.expect("an entry").path())
        .collect();
    files.sort();
    for path in files {
        let name = path.file_name().expect("a name").to_string_lossy();
        let data = || std::fs::read(&path).expect("a file");
        let (codec, frames) = match name.split(['.', '-']).collect::<Vec<_>>()[..] {
            [.., "h264"] => (0, access_units(&data(), b"\0\0\0\x01\x09")),
            [.., "h265"] => (1, access_units(&data(), b"\0\0\0\x01\x46")),
            ["av1", .., "ivf"] => (2, ivf(&data())),
            ["vp8", .., "ivf"] => (3, ivf(&data())),
            ["vp9", .., "ivf"] => (4, ivf(&data())),
            _ => continue,
        };
        // Eight pictures, or sixteen fields.
        assert!(frames.len() >= 8, "{name}");
        all.entry(codec).or_default().extend(frames);
    }
    assert_eq!(all.len(), 5);
    all.into_iter().collect()
}

/// Scripts of each target that run these streams, whole and without any one frame, and some with more sets than fit.
pub fn scripts(target: &str) -> Vec<Vec<u8>> {
    let mut scripts = if target == "sets" {
        crowds()
    } else {
        Vec::new()
    };
    for (codec, frames) in all() {
        for options in 0..=1 {
            for left_out in 0..=frames.len() {
                let mut script = match target {
                    "sets" if codec < 2 => vec![codec + 2 * options],
                    "muxer" => vec![codec, 0, 0, 0],
                    _ => continue,
                };
                for (at, frame) in frames.iter().enumerate() {
                    if at != left_out {
                        script.push(if target == "sets" {
                            u8::from(at % 4 == 0)
                        } else {
                            2 + options
                        });
                        put(&mut script, frame);
                    }
                }
                scripts.push(script);
            }
        }
        if target == "sizes" {
            for frame in &frames {
                scripts.push([&[codec, 0, 0, 0][..], frame].concat());
            }
        }
    }
    scripts
}

pub fn compare(target: &str, port: Run, real: Run) {
    let scripts = scripts(target);
    for script in &scripts {
        assert!(port(script) == real(script), "{target}: {script:02x?}");
    }
    if !scripts.is_empty() {
        let mut outcomes = BTreeMap::<String, u32>::new();
        for script in &scripts {
            *outcomes.entry(outcome(target, &real(script))).or_default() += 1;
        }
        println!("{target} of real streams: {outcomes:?}");
    }
}
