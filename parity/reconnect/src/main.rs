//! Compares moq-net's policy for the connection to one peer with our translation of the port, on random scripts. `fetch.sh` adds
//! `moq-net/real.rs` to moq-net, which does a script's steps with moq's own policy.
//!
//! `parity-reconnect COUNT` compares, and `parity-reconnect record COUNT` prints the scripts with moq's answers.

use std::collections::BTreeMap;

use moq_net::reconnect::parity::real;

/// SplitMix64.
struct Random(u64);

impl Random {
    fn below(&mut self, end: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut it = self.0;
        it = (it ^ (it >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        it = (it ^ (it >> 27)).wrapping_mul(0x94d049bb133111eb);
        (it ^ (it >> 31)) % end
    }

    fn pick(&mut self, all: &[u8]) -> u8 {
        all[self.below(all.len() as u64) as usize]
    }
}

/// Six bytes of options, and steps that lead somewhere.
fn script(random: &mut Random) -> Vec<u8> {
    let mut script = Vec::new();
    for _ in 0..6 {
        let option = random.below(256) as u8;
        script.push(random.pick(&[0, 0, option]));
    }
    // How often something else comes between the steps of an exchange.
    let noise = random.pick(&[0, 1, 1, 4]);
    for _ in 0..random.below(8) + 1 {
        for &(step, rest) in exchange(random) {
            while random.below(8) < noise.into() {
                script.extend([random.below(256) as u8, random.below(256) as u8]);
            }
            // `ANY` leaves the rest open, and else it has the bits that count.
            let any = random.below(256) as u8;
            script.extend([
                step + 16 * random.below(16) as u8,
                if rest == ANY { any } else { rest },
            ]);
        }
    }
    script
}

const ANY: u8 = 255;

/// Steps that belong together, with what a caller or a peer would say.
fn exchange(random: &mut Random) -> &'static [(u8, u8)] {
    // Each of these ends with a session that serves, if a dial is due.
    const SERVES: &[(u8, u8)] = &[(0, ANY), (10, 0), (0, ANY), (7, 0), (11, 1), (0, ANY)];
    const FALLS_BACK: &[(u8, u8)] = &[(0, ANY), (10, 0), (0, ANY), (7, 2), (11, 1), (0, ANY)];
    match random.below(16) {
        0..=2 => SERVES,
        3 => FALLS_BACK,
        // A peer that can't answer the credential, and one that refuses it.
        4 => &[(0, ANY), (7, 1), (4, ANY)],
        5 => &[(0, ANY), (7, ANY), (13, 0), (0, ANY)],
        // Peers that send us to each other, before and after a healthy time.
        6 => &[
            (12, 8),
            (0, ANY),
            (4, ANY),
            (7, 0),
            (11, 1),
            (0, ANY),
            (12, 0),
            (0, ANY),
            (4, ANY),
            (7, 0),
            (11, 1),
            (0, ANY),
        ],
        7 => &[
            (6, 6),
            (12, 8),
            (0, ANY),
            (7, 0),
            (11, 1),
            (0, ANY),
            (6, 6),
            (12, 0),
            (0, ANY),
            (7, 0),
            (11, 1),
            (0, ANY),
        ],
        8 => &[(12, ANY), (0, ANY), (4, ANY)],
        // It restarts where it is.
        9 => &[(12, 128), (0, ANY), (4, ANY), (7, 0), (11, 0), (0, ANY)],
        // The caller wants another session, and the old one runs dry.
        10 => &[
            (15, 0),
            (0, ANY),
            (10, 0),
            (0, ANY),
            (4, ANY),
            (7, 0),
            (11, 1),
            (0, ANY),
            (14, 2),
            (0, ANY),
            (13, 1),
            (0, ANY),
        ],
        // A probe is due, has its credentials, and gets through or not.
        11 => &[
            (4, ANY),
            (10, 0),
            (0, ANY),
            (9, 1),
            (0, ANY),
            (7, 0),
            (11, 1),
            (0, ANY),
        ],
        12 => &[(4, ANY), (10, ANY), (0, ANY), (9, 0), (0, ANY), (4, ANY)],
        13 => &[(8, ANY), (0, ANY), (4, ANY)],
        14 => &[(4, ANY), (4, ANY)],
        _ => &[(ONE, ANY), (13, ANY), (ONE, ANY), (5, ANY), (0, ANY)],
    }
}

/// Only the first thing that a caller sees.
const ONE: u8 = 3;

/// `moq_reconnect`'s hash of an answer.
fn hash(text: &str) -> u64 {
    text.bytes().fold(1, |hash: u64, it| {
        hash.wrapping_mul(31).wrapping_add(it.into())
    })
}

fn main() {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let is_record = arguments.first().is_some_and(|it| it == "record");
    let count: u64 = arguments
        .last()
        .and_then(|it| it.parse().ok())
        .expect("how many scripts");
    let mut random = Random(count);
    // What the policy did, to see that the scripts lead somewhere.
    let mut words = BTreeMap::<String, u64>::new();
    for _ in 0..count {
        let script = script(&mut random);
        let answer = real(&script);
        let hexadecimal: String = script.iter().map(|it| format!("{it:02x}")).collect();
        if is_record {
            println!("{hexadecimal} {}", hash(&answer));
            continue;
        }
        for word in answer
            .split_whitespace()
            .filter(|it| it.parse::<u64>().is_err())
        {
            *words.entry(word.to_string()).or_default() += 1;
        }
        let ours = port::reconnect(&script);
        let ours = std::str::from_utf8(ours.bytes()).expect("text");
        if answer != ours {
            let same = answer
                .lines()
                .zip(ours.lines())
                .take_while(|(one, two)| one == two)
                .count();
            let step = |text: &str| text.lines().nth(same).unwrap_or("nothing").to_string();
            let before: Vec<_> = answer.lines().take(same).collect();
            panic!(
                "{hexadecimal}\n{}\nmoq:  {}\nours: {}",
                before.join("\n"),
                step(&answer),
                step(ours)
            );
        }
    }
    if !is_record {
        println!("{count} scripts agree: {words:?}");
    }
}
