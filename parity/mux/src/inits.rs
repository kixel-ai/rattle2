//! Init segments of one track as moq-mux's importer publishes them, with fields of all sorts.

use std::path::PathBuf;
use std::sync::LazyLock;

use mp4_atom::{Any, DecodeMaybe, Encode, FixedPoint, Ftyp, Moov, Mvex, Trak, Trex};
use rand::{RngExt, SeedableRng};
use rand_pcg::Pcg64Mcg;

use crate::inputs::bytes;
use crate::{loose, scripts};

/// The tracks of moq-mux's own files.
static FIXTURES: LazyLock<Vec<Moov>> = LazyLock::new(|| {
    let mut files = vec![PathBuf::from(".tmp/mux/moq/rs/moq-mux/src/container")];
    let mut all = Vec::new();
    while let Some(path) = files.pop() {
        if path.is_dir() {
            let entries = std::fs::read_dir(&path).expect("a folder");
            files.extend(entries.map(|it| it.expect("an entry").path()));
        } else if path.extension().is_some_and(|it| it == "mp4") {
            all.extend(moov(&std::fs::read(&path).expect("a file")));
        }
    }
    all.sort_by_key(|it| format!("{it:?}"));
    assert!(all.len() > 4, "{}", all.len());
    all
});

fn moov(mut data: &[u8]) -> Option<Moov> {
    while let Ok(Some(atom)) = Any::decode_maybe(&mut data) {
        if let Any::Moov(moov) = atom {
            return Some(moov);
        }
    }
    None
}

/// Of a file, or of the codecs that moq-mux declares itself.
fn track(random: &mut Pcg64Mcg) -> Moov {
    if random.random_bool(0.3) {
        return FIXTURES[random.random_range(0..FIXTURES.len())].clone();
    }
    // Opus has priming, which has to come back as an edit.
    let is_opus = random.random_bool(0.2);
    loop {
        let init = moq_mux::open_writer::init(&scripts::renditions(random));
        let has_edit = init.windows(4).any(|it| it == b"edts");
        if init.len() > 1 && (has_edit || !is_opus) {
            return moov(&init).expect("a moov");
        }
    }
}

/// Mostly small, or any.
fn number(random: &mut Pcg64Mcg) -> u32 {
    match random.random_range(0..4) {
        0 => 0,
        1 => random.random_range(0..5),
        2 => random.random_range(0..100_000),
        _ => random.random(),
    }
}

fn long(random: &mut Pcg64Mcg) -> u64 {
    if random.random_bool(0.2) {
        random.random()
    } else {
        number(random).into()
    }
}

/// How long something lasts, or `None` if nobody knows.
fn length(random: &mut Pcg64Mcg) -> Option<u64> {
    Some(long(random)).filter(|it| *it != u64::MAX && random.random_bool(0.8))
}

fn change(random: &mut Pcg64Mcg, trak: &mut Trak) {
    let tkhd = &mut trak.tkhd;
    tkhd.track_id = number(random);
    if random.random_bool(0.5) {
        tkhd.creation_time = long(random);
        tkhd.modification_time = long(random);
        tkhd.duration = length(random);
        tkhd.layer = number(random) as u16;
        tkhd.alternate_group = number(random) as u16;
        tkhd.volume = FixedPoint::new(random.random(), random.random());
        tkhd.enabled = random.random();
        tkhd.in_movie = random.random();
        tkhd.size_is_aspect_ratio = random.random();
    }
    if random.random_bool(0.3) {
        tkhd.width = FixedPoint::new(random.random(), random.random());
        tkhd.height = FixedPoint::new(random.random(), random.random());
    }
    // Quarter turns, mirrors, ones between two turns, and others.
    let ones = [0, 0, 1 << 16, -(1 << 16), 1, -1, i32::MIN, i32::MAX];
    let kind = random.random_range(0..4);
    if kind != 0 {
        let mut one = || match kind {
            3 => random.random(),
            _ => ones[random.random_range(0..ones.len())],
        };
        let it = &mut tkhd.matrix;
        (it.a, it.b, it.c, it.d) = (one(), one(), one(), one());
        (it.x, it.y, it.u, it.v, it.w) = (one(), one(), one(), one(), one());
    }
    let mdhd = &mut trak.mdia.mdhd;
    if random.random_bool(0.5) {
        mdhd.creation_time = long(random);
        mdhd.modification_time = long(random);
        mdhd.duration = length(random);
        mdhd.timescale = number(random);
    }
    if random.random_bool(0.5) {
        let letters = match random.random_range(0..4) {
            0 => vec![b'`'; 3],
            1 => b"ger".to_vec(),
            2 => (0..3).map(|_| random.random_range(b'`'..128)).collect(),
            _ => (0..3).map(|_| random.random_range(b'a'..=b'z')).collect(),
        };
        mdhd.language = String::from_utf8(letters).expect("ASCII");
    }
    if random.random_bool(0.1) {
        trak.udta = Some(mp4_atom::Udta::default());
    }
}

/// As `Import::container` publishes it, but now and then with no track, or with two.
fn publish(random: &mut Pcg64Mcg) -> Vec<u8> {
    let mut source = track(random);
    let mut trak = source
        .trak
        .swap_remove(random.random_range(0..source.trak.len()));
    change(random, &mut trak);
    let mut trex = Trex {
        track_id: trak.tkhd.track_id,
        default_sample_description_index: 1,
        ..Default::default()
    };
    if random.random_bool(0.5) {
        trex.default_sample_description_index = number(random);
        trex.default_sample_duration = number(random);
        trex.default_sample_size = number(random);
        trex.default_sample_flags = number(random);
    }
    // The importer leaves the edit out, but `extract_init` does too.
    if random.random_bool(0.9) {
        trak.edts = None;
    }
    let mut ftyp = Ftyp {
        major_brand: b"isom".into(),
        minor_version: 0x200,
        compatible_brands: vec![b"isom".into(), b"iso6".into(), b"mp41".into()],
    };
    if random.random_bool(0.2) {
        ftyp.minor_version = number(random);
        ftyp.compatible_brands.truncate(random.random_range(0..4));
    }
    let count = [0, 2, 1, 1, 1, 1, 1, 1, 1, 1][random.random_range(0..10)];
    let moov = Moov {
        mvhd: source.mvhd,
        trak: vec![trak; count],
        mvex: Some(Mvex {
            mehd: None,
            trex: vec![trex],
        }),
        ..Default::default()
    };
    let mut out = Vec::new();
    ftyp.encode(&mut out).expect("a small box");
    moov.encode(&mut out).expect("a small box");
    out
}

/// Those of other packagers.
static OTHERS: LazyLock<Vec<(String, Vec<u8>)>> = LazyLock::new(loose::files);

/// How long the script for a rendition is, ahead of its init segment. `pass` of `cases.rt` splits there.
const SCRIPT: usize = 64;

/// A script for a rendition, and mostly its init segment.
pub fn pass(random: &mut Pcg64Mcg) -> Vec<u8> {
    let mut data = bytes(random, SCRIPT);
    if random.random_bool(0.9) {
        let mut init = if random.random_bool(0.5) {
            OTHERS[random.random_range(0..OTHERS.len())].1.clone()
        } else {
            publish(random)
        };
        if random.random_bool(0.7) {
            init = loose::loosen(random, &init);
        }
        data.append(&mut init);
    }
    if random.random_bool(0.02) {
        data.truncate(random.random_range(0..=data.len()));
    }
    data
}

/// Each file of another packager as it is, for renditions of all sorts. The port refuses none of them.
pub fn files(port: fn(&[u8]) -> Vec<u8>, real: fn(&[u8]) -> Vec<u8>) {
    let mut random = Pcg64Mcg::seed_from_u64(3);
    let mut taken = 0;
    for (name, init) in OTHERS.iter() {
        for _ in 0..200 {
            let input = [bytes(&mut random, SCRIPT), init.clone()].concat();
            let answer = port(&input);
            assert!(!is_refused("pass", &answer), "the port refuses {name}");
            assert!(answer == real(&input), "{name}");
            taken += usize::from(answer.windows(4).any(|it| it == b"moov"));
        }
    }
    assert!(taken > 100 * OTHERS.len());
    println!(
        "pass of {} files of other packagers: {taken} init segments",
        OTHERS.len()
    );
}

/// A script and a segment with stray bytes after an Opus track's mapping family 0, which has no table, but which would be one
/// (https://github.com/kixel-ai/rattle2/issues/351). `rattle/moq_mux_fmp4/cases.py` has the interpreter read it too.
const PINNED: &str = include_str!("../pinned/pass-opus-family-0-table.hex");

/// What random inputs hardly reach: moq-mux fails on this one, so the port has to refuse it.
pub fn pinned(port: fn(&[u8]) -> Vec<u8>, real: fn(&[u8]) -> Vec<u8>) {
    let input: Vec<u8> = PINNED
        .trim_end()
        .as_bytes()
        .chunks(2)
        .map(|it| u8::from_str_radix(str::from_utf8(it).expect("ASCII"), 16).expect("hex"))
        .collect();
    let answer = real(&input);
    // Its error 21, alone and by a `Muxer`, and then the one for two tracks.
    assert!(
        answer.ends_with(&[21, 21, 255]),
        "moq-mux takes it: {}",
        crate::hex(&answer)
    );
    let answer = port(&input);
    assert!(
        is_refused("pass", &answer),
        "the port takes it: {}",
        crate::hex(&answer)
    );
    println!("pass of a pinned segment: both refuse it");
}

/// Whether the port says that moq-mux wouldn't publish this segment. Then it matters not what moq-mux makes of it.
pub fn is_refused(name: &str, answer: &[u8]) -> bool {
    name == "pass" && answer == [70]
}
