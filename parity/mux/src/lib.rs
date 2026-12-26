//! Compares `rattle/moq_mux_core`, `rattle/moq_mux_fmp4` and `rattle/moq_jitter` with moq-mux itself. Both run `src/cases.rt` of each.

mod changes;
mod inits;
mod inputs;
mod loose;
mod scripts;
mod streams;
mod video;
#[path = "../../words.rs"]
mod words;

use std::collections::{BTreeMap, BTreeSet};
use std::panic::catch_unwind;

use rand::SeedableRng;
use rand_pcg::Pcg64Mcg;
use words::Work;

pub type Run = fn(&[u8]) -> Vec<u8>;

pub struct Target {
    /// Of the port, in `rattle/`.
    pub folder: &'static str,
    pub name: &'static str,
    pub real: Run,
    pub port: Run,
    input: fn(&mut Pcg64Mcg) -> Vec<u8>,
}

pub const TARGETS: [Target; 16] = [
    Target {
        folder: "moq_mux_core",
        name: "annexb",
        real: moq_mux::open::annexb,
        port: moq_mux_core::annexb,
        input: inputs::annexb,
    },
    Target {
        folder: "moq_mux_core",
        name: "av1",
        real: moq_mux::open::av1,
        port: moq_mux_core::av1,
        input: inputs::av1,
    },
    Target {
        folder: "moq_mux_core",
        name: "fmp4",
        real: moq_mux::open::fmp4,
        port: moq_mux_core::fmp4,
        input: inputs::fmp4,
    },
    Target {
        folder: "moq_mux_core",
        name: "times",
        real: moq_mux::open::times,
        port: moq_mux_core::times,
        input: inputs::times,
    },
    Target {
        folder: "moq_mux_fmp4",
        name: "write",
        real: moq_mux::open_writer::write,
        port: moq_mux_fmp4::write,
        input: scripts::writer,
    },
    Target {
        folder: "moq_mux_fmp4",
        name: "segment",
        real: moq_mux::open_writer::segment,
        port: moq_mux_fmp4::segment,
        input: scripts::writer,
    },
    Target {
        folder: "moq_mux_fmp4",
        name: "remux",
        real: moq_mux::open_writer::remux,
        port: moq_mux_fmp4::remux,
        input: scripts::remux,
    },
    Target {
        folder: "moq_mux_fmp4",
        name: "scale",
        real: moq_mux::open_writer::scale,
        port: moq_mux_fmp4::scale,
        input: scripts::renditions,
    },
    Target {
        folder: "moq_mux_fmp4",
        name: "init",
        real: moq_mux::open_writer::init,
        port: moq_mux_fmp4::init,
        input: scripts::renditions,
    },
    Target {
        folder: "moq_mux_fmp4",
        name: "pass",
        real: moq_mux::open_writer::pass,
        port: moq_mux_fmp4::pass,
        input: inits::pass,
    },
    Target {
        folder: "moq_mux_fmp4",
        name: "stream",
        real: moq_mux::open_writer::stream,
        port: moq_mux_fmp4::stream,
        input: scripts::stream,
    },
    Target {
        folder: "moq_mux_fmp4",
        name: "catalog",
        real: moq_mux::open_writer::catalog,
        port: moq_mux_fmp4::catalog,
        input: scripts::catalog,
    },
    Target {
        folder: "moq_mux_fmp4",
        name: "sets",
        real: moq_mux::open_codec::sets,
        port: moq_mux_fmp4::sets,
        input: video::sets,
    },
    Target {
        folder: "moq_mux_fmp4",
        name: "sizes",
        real: moq_mux::open_codec::sizes,
        port: moq_mux_fmp4::sizes,
        input: video::sizes,
    },
    Target {
        folder: "moq_mux_fmp4",
        name: "muxer",
        real: moq_mux::open_codec::muxer,
        port: moq_mux_fmp4::muxer,
        input: video::muxer,
    },
    Target {
        folder: "moq_jitter",
        name: "jitter",
        real: moq_mux::open_jitter::jitter,
        port: moq_jitter::jitter,
        input: scripts::jitter,
    },
];

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|it| format!("{it:02x}")).collect()
}

/// As `mix` in `rattle/moq_mux_core/src/main.rt`.
fn mix(bytes: &[u8]) -> u64 {
    bytes.iter().fold(1, |hash: u64, &it| {
        hash.wrapping_mul(31).wrapping_add(u64::from(it))
    })
}

/// What an answer says, so that we see that the inputs reach each: the error of a fragment, or how many fragments were written.
fn outcome(name: &str, answer: &[u8]) -> String {
    let written = answer.windows(4).filter(|it| it == b"moof").count();
    match answer.last() {
        Some(error) if name == "fmp4" && answer.len() < 28 => format!("error {error}"),
        _ if name == "fmp4" => "read".into(),
        Some(error) if name == "write" && written == 0 => format!("error {error}"),
        Some(error) if name == "segment" && written == 0 => format!("none, error {error}"),
        Some(error) if name == "remux" && answer.len() == 1 => format!("error {error}"),
        _ if matches!(name, "write" | "segment" | "remux") => match written {
            0..4 => format!("{written} written"),
            _ => "4 or more written".into(),
        },
        Some(error) if name == "init" && answer.len() == 1 => format!("error {error}"),
        _ if name == "init" => {
            let entries = [
                "avc1", "avc3", "hvc1", "hev1", "av01", "vp08", "vp09", "Opus", "mp4a", "fLaC",
            ];
            let has = |it: &&str| answer.windows(4).any(|word| word == it.as_bytes());
            let found: Vec<&str> = entries.into_iter().filter(has).collect();
            match found[..] {
                [one] => one.into(),
                _ => format!("{} codecs", found.len()),
            }
        }
        _ if name == "pass" => match answer.windows(4).filter(|it| it == b"trak").count() {
            0 => format!("error {}", answer[answer.len() - 1]),
            tracks if answer.windows(4).any(|it| it == b"edts") => {
                format!("{tracks} tracks, edited")
            }
            tracks if answer.windows(4).any(|it| it == b"sv3d" || it == b"vexu") => {
                format!("{tracks} tracks, spatial")
            }
            tracks => format!("{tracks} tracks"),
        },
        _ if name == "catalog" => changes::outcome(answer),
        _ if matches!(name, "sets" | "sizes" | "muxer") => video::outcome(name, answer),
        Some(error) if name == "stream" && !matches!(error, 0 | 3) => format!("error {error}"),
        _ if name == "stream" => {
            // A track's number is in each `tfhd`.
            let tracks = answer.windows(12).filter(|it| &it[..4] == b"tfhd");
            let order: Vec<u8> = tracks.map(|it| it[11]).collect();
            match order.windows(2).filter(|it| it[0] != it[1]).count() {
                0 if order.is_empty() => "0 written".into(),
                0 => "one track".into(),
                turns @ 1..=5 => format!("{turns} turns"),
                _ => "6 or more turns".into(),
            }
        }
        _ if name == "scale" => match u64::from_le_bytes(answer[..8].try_into().expect("8")) {
            90_000 if answer.len() == 9 => "the usual".into(),
            0..=0xffff_ffff => "a scale".into(),
            _ => "too large a scale".into(),
        },
        _ if name == "jitter" => match answer.len() {
            0..500 => "a short log".into(),
            500..2000 => "a log".into(),
            2000..8000 => "a long log".into(),
            8000..30_000 => "minutes".into(),
            _ => "many minutes".into(),
        },
        _ => "answered".into(),
    }
}

/// Every fragment in moq-mux's own files, written again in many ways.
fn fixtures(target: &Target) {
    let mut files = vec![std::path::PathBuf::from(
        ".tmp/mux/moq/rs/moq-mux/src/container",
    )];
    let mut count = 0;
    let mut written = 0;
    while let Some(path) = files.pop() {
        if path.is_dir() {
            let all = std::fs::read_dir(&path).expect("a folder");
            files.extend(all.map(|it| it.expect("an entry").path()));
            continue;
        }
        if path.extension().is_none_or(|it| it != "mp4") {
            continue;
        }
        let data = std::fs::read(&path).expect("a file");
        let mut rest = &data[..];
        let mut moof: &[u8] = &[];
        while rest.len() >= 8 {
            let size = u32::from_be_bytes(rest[..4].try_into().expect("4 bytes")) as usize;
            let (atom, after) = rest.split_at(size.clamp(8, rest.len()));
            rest = after;
            match &atom[4..8] {
                b"moof" => moof = atom,
                b"mdat" if !moof.is_empty() => {
                    count += 1;
                    let fragment = [moof, atom].concat();
                    // Each kind of track, with and without the durations, and ends, steps and caps of all sorts.
                    for script in 0..4096_u32 {
                        let mut input = vec![(script as u8 & 0b1100_1111) | 0b0010_1000];
                        let mix = script.wrapping_mul(0x9e37_79b1).to_le_bytes();
                        input.extend([mix[1], (script >> 8) as u8 % 15, mix[0]]);
                        input.extend(script.wrapping_mul(0x85eb_ca6b).to_le_bytes());
                        input.extend(script.wrapping_mul(0xc2b2_ae35).to_le_bytes());
                        input.extend(&fragment);
                        let real = (target.real)(&input);
                        assert!(real == (target.port)(&input), "{path:?} {}", hex(&input));
                        written += u64::from(real.windows(4).any(|it| it == b"moof"));
                    }
                }
                _ => {}
            }
        }
    }
    assert!(count > 0 && written > 0);
    println!(
        "{} of moq-mux's {count} fragments: {written} answers with a fragment",
        target.name
    );
}

/// Leaves out parts of an input for as long as the answers differ.
fn shrink(target: &Target, mut input: Vec<u8>) -> Vec<u8> {
    let mut size = input.len();
    while size > 0 {
        let mut at = 0;
        while at < input.len() {
            let mut less = input.clone();
            less.drain(at..(at + size).min(input.len()));
            let real = catch_unwind(|| (target.real)(&less));
            let port = (target.port)(&less);
            if !inits::is_refused(target.name, &port) && real.is_ok_and(|it| it != port) {
                input = less;
            } else {
                at += size;
            }
        }
        size /= 2;
    }
    input
}

fn fuzz(target: &Target, count: u64) {
    let threads = std::thread::available_parallelism().map_or(1, |it| it.get() as u64);
    let mut outcomes: BTreeMap<String, u64> = BTreeMap::new();
    std::thread::scope(|scope| {
        let part = |seed| {
            move || {
                let mut random = Pcg64Mcg::seed_from_u64(seed);
                let mut outcomes: BTreeMap<String, u64> = BTreeMap::new();
                for _ in 0..count.div_ceil(threads) {
                    let input = (target.input)(&mut random);
                    let port = (target.port)(&input);
                    if inits::is_refused(target.name, &port) {
                        *outcomes.entry("refused".into()).or_default() += 1;
                        continue;
                    }
                    let real = catch_unwind(|| (target.real)(&input));
                    let Ok(real) = real else {
                        panic!("moq-mux panics: {} {}", target.name, hex(&input));
                    };
                    if real != port {
                        let input = shrink(target, input);
                        let (real, port) = ((target.real)(&input), (target.port)(&input));
                        let same = real.iter().zip(&port).take_while(|it| it.0 == it.1);
                        panic!(
                            "{} {}\nmoq-mux {}\nport    {}\nfrom byte {}",
                            target.name,
                            hex(&input),
                            hex(&real),
                            hex(&port),
                            same.count()
                        );
                    }
                    *outcomes.entry(outcome(target.name, &real)).or_default() += 1;
                }
                outcomes
            }
        };
        let parts: Vec<_> = (0..threads).map(|it| scope.spawn(part(it))).collect();
        for it in parts {
            let Ok(part) = it.join() else {
                std::process::exit(1);
            };
            for (outcome, count) in part {
                *outcomes.entry(outcome).or_default() += count;
            }
        }
    });
    println!("{}: {outcomes:?}", target.name);
}

/// Prints inputs and moq-mux's answers: of each outcome a few, since most changed fragments fail alike.
fn record(target: &Target) {
    let mut random = Pcg64Mcg::seed_from_u64(9);
    let mut inputs = BTreeSet::new();
    let mut outcomes: BTreeMap<String, usize> = BTreeMap::new();
    for _ in 0..100_000 {
        let input = (target.input)(&mut random);
        // The interpreter is slow.
        if input.len() > if target.name == "pass" { 1400 } else { 300 } {
            continue;
        }
        if inits::is_refused(target.name, &(target.port)(&input)) {
            continue;
        }
        let outcome = outcome(target.name, &(target.real)(&input));
        let most = match (target.name, outcome.contains("minutes")) {
            ("jitter", true) => 40,
            ("jitter", false) => 400,
            ("scale", _) => 40,
            ("catalog", _) => 4,
            ("sizes" | "muxer", _) if !outcome.contains("error") => 60,
            ("sets" | "sizes" | "muxer", _) => 12,
            ("init" | "pass" | "stream", _) => 8,
            _ if outcome.contains("error") => 12,
            ("write" | "segment" | "remux", _) => 80,
            _ => 250,
        };
        let count = outcomes.entry(outcome).or_default();
        if *count < most && inputs.insert(input) {
            *count += 1;
        }
    }
    for it in inputs {
        let answer = (target.real)(&it);
        // The interpreter can't finish one that takes minutes.
        let kind = if outcome(target.name, &answer).contains("minutes") {
            "long"
        } else {
            "cases"
        };
        println!("{}_{kind} {} {}", target.name, hex(&it), mix(&answer));
    }
}

/// Compares that many random inputs of each kind that a crate takes, or records inputs and what moq-mux answers, for the tests
/// that can't download it.
pub fn run() {
    let (name, work) = words::asked();
    let targets: Vec<_> = TARGETS.iter().filter(|it| it.folder == name).collect();
    assert!(!targets.is_empty(), "no port in rattle/{name}");
    for target in targets {
        match work {
            Work::Compare(count) => {
                if target.name == "remux" {
                    fixtures(target);
                }
                if target.name == "pass" {
                    inits::pinned(target.port, target.real);
                    inits::files(target.port, target.real);
                }
                streams::compare(target.name, target.port, target.real);
                fuzz(target, count);
            }
            Work::Record => record(target),
        }
    }
}
