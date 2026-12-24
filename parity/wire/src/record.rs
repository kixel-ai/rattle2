//! Writes inputs and the real crates' answers, as the hashes that the `*_cases` functions of `rattle/moq_wire`
//! and `rattle/moq_route` give.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use rand::{Rng, RngExt, SeedableRng};
use rand_pcg::Pcg64Mcg;

use crate::codec::{Pool, hex, mutate_message, real, subscribe};
use crate::scripts::{MODEL, ROUTES, Run, SCRIPTS, TRACK, announce_stream, announces};

fn mix(hash: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(hash, |hash, &it| {
        hash.wrapping_mul(31).wrapping_add(u64::from(it))
    })
}

pub fn unhex(text: &str) -> Vec<u8> {
    (0..text.len() / 2)
        .map(|it| u8::from_str_radix(&text[2 * it..2 * it + 2], 16).expect("hexadecimal"))
        .collect()
}

fn answer(target: &str, data: &[u8]) -> u64 {
    match real(target, data) {
        None => 0,
        Some((consumed, written)) => {
            mix(consumed as u64, &written.map_or(vec![1], |it| unhex(&it)))
        }
    }
}

/// The files in a folder of moq-net's fuzz regressions.
fn regressions(root: &Path, target: &str) -> Vec<Vec<u8>> {
    let folder = std::fs::read_dir(root.join("fuzz/regressions").join(target)).expect("a folder");
    let mut paths: Vec<_> = folder.map(|it| it.expect("a file").path()).collect();
    paths.sort();
    paths
        .iter()
        .map(|it| std::fs::read(it).expect("a file"))
        .collect()
}

fn fixtures(root: &Path, name: &str) -> Vec<serde_json::Value> {
    let text = std::fs::read(root.join("fixtures").join(name)).expect("a file");
    serde_json::from_slice(&text).expect("JSON")
}

/// moq-net's fixtures, which name a message where its fuzz targets have a number.
fn named(root: &Path) -> Vec<(&'static str, Vec<u8>)> {
    let name = |target, selector: &[u8]| {
        let record = serde_json::to_value(moq_net::fuzz::record(target, selector)).expect("JSON");
        (record["version"].to_string(), record["message"].to_string())
    };
    let mut numbers = BTreeMap::new();
    for version in 0..24 {
        for kind in 0..33 {
            for (target, versions, kinds) in [("lite", 0..7, 33), ("ietf", 0..24, 27)] {
                if versions.contains(&version) && kind < kinds {
                    numbers
                        .entry(name(target, &[version, kind]))
                        .or_insert((target, version, kind));
                }
            }
        }
    }
    let mut all = Vec::new();
    for case in fixtures(root, "lite.json") {
        let name = (case["version"].to_string(), case["message"].to_string());
        // A few are of messages that the fuzz targets don't have.
        let Some(&(target, version, kind)) = numbers.get(&name) else {
            eprintln!("no fuzz target reads the fixture {}", case["name"]);
            continue;
        };
        let mut data = vec![version, kind];
        data.extend(unhex(case["hex"].as_str().expect("text")));
        all.push((target, data));
    }
    for case in fixtures(root, "fuzz.json") {
        let target = ["lite", "ietf"]
            .into_iter()
            .find(|it| case["target"] == *it);
        let (Some(target), Some(selector)) = (target, case["selector"].as_array()) else {
            continue;
        };
        let mut data: Vec<u8> = selector
            .iter()
            .map(|it| it.as_u64().expect("a byte") as u8)
            .collect();
        data.extend(unhex(case["observation"]["hex"].as_str().expect("text")));
        all.push((target, data));
    }
    for target in ["lite", "ietf"] {
        if root.join("fuzz/regressions").join(target).exists() {
            all.extend(regressions(root, target).into_iter().map(|it| (target, it)));
        }
    }
    all
}

pub fn print() {
    let root = Path::new(".tmp/wire/moq/rs/moq-net");
    let mut random = Pcg64Mcg::seed_from_u64(9);
    let mut inputs: BTreeSet<(&str, Vec<u8>)> = named(root).into_iter().collect();
    // Messages of each kind and version, and of each kind a few that are changed.
    let (pool, _, _) = crate::codec::explore(400_000, 77);
    for ((target, _), known) in &pool as &Pool {
        let mut versions: BTreeMap<u8, Vec<&Vec<u8>>> = BTreeMap::new();
        for data in known {
            versions.entry(data[0]).or_default().push(data);
        }
        for known in versions.values() {
            for _ in 0..3 {
                let data = known[random.random_range(0..known.len())];
                // The interpreter is slow.
                if data.len() < 100 {
                    inputs.insert((target, data.clone()));
                }
            }
        }
        for _ in 0..3 {
            let mut data = known[random.random_range(0..known.len())].clone();
            mutate_message(&mut random, &mut data);
            data.truncate(100);
            inputs.insert((target, data));
        }
    }
    for _ in 0..12 {
        inputs.insert(("lite", subscribe(&mut random)));
    }
    for (target, data) in &inputs {
        println!("{target} {} {}", hex(data), answer(target, data));
    }
    let mut streams: Vec<_> = regressions(root, "announce")
        .into_iter()
        .map(|it| (true, it))
        .collect();
    for index in 0..40 {
        let compress = index % 3 > 0;
        streams.push((compress, announce_stream(&mut random, compress)));
    }
    for (compress, stream) in streams {
        let version = if compress { 7 } else { 6 };
        println!(
            "announces {version:02x}{} {}",
            hex(&stream),
            mix(1, &announces(&stream, compress))
        );
    }
    print_scripts(&mut random, &SCRIPTS, 120, 90);
}

/// The same for the route layer, which needs longer scripts.
pub fn print_routes() {
    print_scripts(&mut Pcg64Mcg::seed_from_u64(10), &ROUTES, 120, 200);
}

/// The same for moq-net's model.
pub fn print_model() {
    let mut random = Pcg64Mcg::seed_from_u64(10);
    print_scripts(&mut random, &MODEL, 60, 90);
    // More runs than `Skipped` keeps, which random ones rarely have.
    let mut script = vec![0; 90];
    random.fill_bytes(&mut script);
    script[..6].copy_from_slice(&[1, 1, 11, 0, 77, 0]);
    let (name, run, _) = MODEL[3];
    println!("{name} {} {}", hex(&script), mix(1, &run(&script)));
}

/// The same for moq-net's cache.
pub fn print_track() {
    print_scripts(&mut Pcg64Mcg::seed_from_u64(10), &TRACK, 160, 90);
    // What random ones rarely do: a route that fails a group for good, and a group that comes back below one that is gone.
    for (wanted, script) in [
        (
            "moves",
            "0000040006000e00040006000e00040006000e00040006000e000000",
        ),
        ("late", "2d0000000000000000002a0000100a00ce90"),
    ] {
        let script = unhex(script);
        for (name, run, _) in TRACK.iter().filter(|it| it.0 == wanted) {
            println!("{name} {} {}", hex(&script), mix(1, &run(&script)));
        }
    }
}

fn print_scripts(
    random: &mut Pcg64Mcg,
    scripts: &[(&str, Run, Run)],
    count: usize,
    longest: usize,
) {
    for (name, run, _) in scripts {
        for _ in 0..count {
            // Of a few, the one that gives the most, since most texts are refused.
            let script = (0..12)
                .map(|_| {
                    let mut script = vec![0; random.random_range(4..longest)];
                    random.fill_bytes(&mut script);
                    script
                })
                .max_by_key(|it| run(it).len())
                .expect("a few");
            println!("{name} {} {}", hex(&script), mix(1, &run(&script)));
        }
    }
}
