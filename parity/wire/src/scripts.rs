//! Compares the parts without wire messages, on random scripts, and the resolved announcements.

use rand::{Rng, RngExt, SeedableRng};
use rand_pcg::Pcg64Mcg;

use moq_net::fuzz::Announced;
use moq_net::open;

use crate::codec::{hex, mutate};

type Run = fn(&[u8]) -> Vec<u8>;

/// A name, what the real crates answer, and what the translation of the port does.
pub type Script = (&'static str, Run, Run);

pub const WIRE: &[Script] = &[
    ("clock", open::clock::run, |it| {
        moq_wire::clock(it).bytes().to_vec()
    }),
    ("ledger", open::ledger::run, |it| {
        moq_wire::ledger(it).bytes().to_vec()
    }),
    ("paths", open::paths::run, |it| {
        moq_wire::paths(it).bytes().to_vec()
    }),
    ("times", open::times::run, |it| {
        moq_wire::times(it).bytes().to_vec()
    }),
    ("codes", open::codes::run, |it| {
        moq_wire::codes(it).bytes().to_vec()
    }),
    ("objects", open::objects::run, |it| {
        moq_wire::objects(it).bytes().to_vec()
    }),
    ("options", open::options::run, |it| {
        moq_wire::options(it).bytes().to_vec()
    }),
    ("ranges", open::ranges::run, |it| {
        moq_wire::ranges(it).bytes().to_vec()
    }),
    ("requests", open::requests::run, |it| {
        moq_wire::requests(it).bytes().to_vec()
    }),
    ("adverts", open::adverts::run, |it| {
        moq_wire::adverts(it).bytes().to_vec()
    }),
    ("sessions", open::sessions::run, |it| {
        moq_wire::sessions(it).bytes().to_vec()
    }),
];

pub const MODEL: &[Script] = &[
    ("hashed", open::tables::hashed, |it| {
        moq_model::hashed(it).bytes().to_vec()
    }),
    ("sorted", open::tables::sorted, |it| {
        moq_model::sorted(it).bytes().to_vec()
    }),
    ("delivered", open::reader::delivered, |it| {
        moq_model::delivered(it).bytes().to_vec()
    }),
    ("skips", open::reader::skips, |it| {
        moq_model::skips(it).bytes().to_vec()
    }),
    ("record", open::reader::record, |it| {
        moq_model::record(it).bytes().to_vec()
    }),
    ("expiry", open::pacing::expiry, |it| {
        moq_model::expiry(it).bytes().to_vec()
    }),
    ("pace", open::pacing::pace, |it| {
        moq_model::pace(it).bytes().to_vec()
    }),
];

/// An eighth of this many random scripts for each.
pub fn fuzz(scripts: &[Script], count: u64) {
    let threads = 8;
    std::thread::scope(|scope| {
        for (index, &(name, real, port)) in scripts.iter().enumerate() {
            for part in 0..threads / 4 {
                scope.spawn(move || {
                    let mut random = Pcg64Mcg::seed_from_u64(index as u64 * 100 + part);
                    for _ in 0..count / 8 / (threads / 4) {
                        let mut script = vec![0; random.random_range(0..160)];
                        random.fill_bytes(&mut script);
                        let (real, port) = (real(&script), port(&script));
                        if real != port {
                            let at = real.iter().zip(&port).take_while(|it| it.0 == it.1).count();
                            panic!(
                                "{name} differs at byte {at} of {} and {}: {script:?}",
                                real.len(),
                                port.len()
                            );
                        }
                    }
                });
            }
        }
    });
    println!(
        "scripts: the same answers to {} of each of {:?}",
        count / 8,
        scripts.iter().map(|it| it.0).collect::<Vec<_>>()
    );
}

fn put(out: &mut Vec<u8>, number: u64) {
    out.extend_from_slice(&number.to_le_bytes());
}

/// The events of moq-net, as the port writes them.
pub fn announces(bytes: &[u8], compress: bool) -> Vec<u8> {
    let mut out = Vec::new();
    let put_hops = |out: &mut Vec<u8>, hops: Vec<u64>| {
        put(out, hops.len() as u64);
        for hop in hops {
            put(out, hop);
        }
    };
    for event in moq_net::fuzz::decode_announces(bytes, compress) {
        match event {
            Announced::Start(suffix, hops) => {
                out.push(1);
                put(&mut out, suffix.as_str().len() as u64);
                out.extend_from_slice(suffix.as_str().as_bytes());
                put_hops(&mut out, hops);
            }
            Announced::Update(id, hops) => {
                out.push(2);
                put(&mut out, id);
                put_hops(&mut out, hops);
            }
            Announced::End(id) => {
                out.push(3);
                put(&mut out, id);
            }
        }
    }
    out
}

/// A stream in which most suffixes extend one before, and most ids are there.
pub fn announce_stream(random: &mut Pcg64Mcg, compress: bool) -> Vec<u8> {
    let mut live = Vec::new();
    let mut all = Vec::new();
    let mut next = 0;
    let mut suffix = String::new();
    for _ in 0..random.random_range(1..20) {
        let hops: Vec<u64> = (1..random.random_range(1..4)).map(|it| it * 7).collect();
        match random.random_range(0..5) {
            0 if !live.is_empty() => all.push(Announced::Update(
                live[random.random_range(0..live.len())],
                hops,
            )),
            1 if !live.is_empty() => {
                all.push(Announced::End(
                    live.swap_remove(random.random_range(0..live.len())),
                ));
            }
            _ => {
                let part = ["room", "a", "video", "cam/1", "é"][random.random_range(0..5)];
                suffix = match random.random_range(0..4) {
                    1.. if !suffix.is_empty() && suffix.len() < 40 => format!("{suffix}/{part}"),
                    _ => part.to_string(),
                };
                all.push(Announced::Start(
                    moq_net::Path::new(&suffix).expect("short"),
                    hops,
                ));
                live.push(next);
                next += 1;
            }
        }
    }
    moq_net::fuzz::encode_announces(&all, compress)
}

pub fn fuzz_announces(count: u64) {
    let mut random = Pcg64Mcg::seed_from_u64(5);
    let seeds: Vec<_> = moq_net::fuzz::seeds()
        .into_iter()
        .filter(|it| it.target == "announce")
        .collect();
    let mut events = 0;
    for index in 0..count {
        let compress = index % 2 == 0;
        let mut bytes = match seeds.get(index as usize / 2) {
            Some(seed) => seed.data.clone(),
            None => announce_stream(&mut random, compress),
        };
        if index % 8 > 1 && index as usize / 2 >= seeds.len() {
            mutate(&mut random, &mut bytes);
        }
        let real = announces(&bytes, compress);
        let port = moq_wire::announces(if compress { 7 } else { 6 }, &bytes).expect("a version");
        assert_eq!(
            real,
            port.bytes(),
            "the real one, and the port, on {compress} {}",
            hex(&bytes)
        );
        events += real.len();
    }
    println!("announcements: the same answers to {count} streams, with {events} bytes of events");
}
