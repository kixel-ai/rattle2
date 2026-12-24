//! Random inputs that are mostly good, so that they get past the first check.

use std::sync::OnceLock;

use rand::{Rng, RngExt};
use rand_pcg::Pcg64Mcg;

fn bytes(random: &mut Pcg64Mcg, count: usize) -> Vec<u8> {
    let mut all = vec![0; count];
    random.fill_bytes(&mut all);
    all
}

fn pick<T: Copy>(random: &mut Pcg64Mcg, all: &[T]) -> T {
    all[random.random_range(0..all.len())]
}

/// Changes, repeats or cuts off a few bytes.
fn damage(random: &mut Pcg64Mcg, data: &mut Vec<u8>) {
    for _ in 0..random.random_range(1..4) {
        if data.is_empty() {
            return;
        }
        let at = random.random_range(0..data.len());
        let end = (at + random.random_range(1..9)).min(data.len());
        match random.random_range(0..5) {
            0 => data[at] = random.random(),
            1 => data[at] ^= 1 << random.random_range(0..8),
            2 => data.truncate(at),
            3 => {
                let part = data[at..end].to_vec();
                data.splice(at..at, part);
            }
            _ => drop(data.drain(at..end)),
        }
    }
}

/// Any bytes are a script. A few steps only go past a bound when there are many.
fn steps(random: &mut Pcg64Mcg, most: usize) -> Vec<u8> {
    let most = pick(random, &[8, 32, 100, most]);
    let count = random.random_range(1..=most);
    bytes(random, count)
}

/// Few sessions and sources, so that they meet, or one session that signs for every source.
pub fn mux(random: &mut Pcg64Mcg) -> Vec<u8> {
    let mut script = steps(random, 600);
    let (sources, kinds) = match random.random_range(0..4) {
        0 => (20, vec![1, 1, 1, 1, 12, 9]),
        1 => (2, (0..16).collect()),
        2 => (4, vec![1, 2, 3, 6, 8, 9, 11, 12, 13, 14]),
        _ => return script,
    };
    for step in script[1..].chunks_exact_mut(2) {
        step[0] = pick(random, &kinds) + step[0] / 16 * 16;
        step[1] %= sources;
    }
    script
}

pub fn paths(random: &mut Pcg64Mcg) -> Vec<u8> {
    let mut script = steps(random, 200);
    let few = random.random_range(1..=20);
    script
        .iter_mut()
        .for_each(|it| *it = *it % few * 5 % 80 + *it / 80 * 80 % 176);
    script
}

pub fn driver(random: &mut Pcg64Mcg) -> Vec<u8> {
    let mut script = steps(random, 1200);
    if random.random_bool(0.5) {
        // Checks and their answers, past what a connection remembers.
        script = vec![0, 1];
        for _ in 0..random.random_range(1..200) {
            let (id, dst) = (random.random_range(0..16), random.random_range(0..20));
            script.extend([pick(random, &[67, 67, 68, 127, 27, 47]), id, dst]);
            if random.random_bool(0.7) {
                script.extend([33, id, dst]);
            }
        }
        script.extend([18, 18]);
        script.extend(steps(random, 30));
    }
    script
}

pub fn history(random: &mut Pcg64Mcg) -> Vec<u8> {
    let mut script = steps(random, 300);
    if random.random_bool(0.5) {
        // Packets and their repairs alone, with few numbers.
        script = vec![0, pick(random, &[3, 4, 6]), 3];
        let step = random.random_range(0..32_u8) * 8;
        for _ in 0..random.random_range(1..80) {
            let step = if random.random_bool(0.9) {
                step
            } else {
                random.random()
            };
            script.extend([
                step & 0xf8 | pick(random, &[4, 5, 6, 7]),
                random.random_range(0..12),
            ]);
        }
    }
    script
}

pub fn egress(random: &mut Pcg64Mcg) -> Vec<u8> {
    let mut script = steps(random, 600);
    if random.random_bool(0.5) {
        // A frame of audio and one of video, again and again.
        script = vec![0, pick(random, &[0, 3, 4, 5, 6, 7]), 1, 0, 3];
        for _ in 0..random.random_range(1..30) {
            if random.random_bool(0.6) {
                script.extend([4, random.random(), 5, random.random(), random.random(), 5]);
                (0..random.random_range(0..3)).for_each(|_| script.extend([6, random.random()]));
                script.push(9);
            }
            (0..random.random_range(0..4))
                .for_each(|_| script.extend([7, random.random(), random.random()]));
            script.push(9 + 16);
            (0..random.random_range(0..6))
                .for_each(|_| script.push(12 + 16 * random.random_range(0..16_u8) & 0xfc));
            script.extend([
                0,
                random.random_range(3..7),
                random.random(),
                random.random(),
            ]);
        }
    }
    script
}

/// An answer that is a STUN message, signed or not.
pub fn answer(random: &mut Pcg64Mcg) -> Vec<u8> {
    let mut data = vec![1, 1, 0, 0, 0x21, 0x12, 0xa4, 0x42];
    data.extend(bytes(random, 12));
    for _ in 0..random.random_range(0..4) {
        let kind: u16 = pick(random, &[0x20, 6, 0x24, 0x8022, 0x8028, 8, 0, 0xffff]);
        if kind == 0x20 && random.random_bool(0.7) {
            continue;
        }
        let len = random.random_range(0..12_u16);
        data.extend(kind.to_be_bytes());
        data.extend(len.to_be_bytes());
        let value = bytes(random, usize::from(len).next_multiple_of(4));
        data.extend(value);
    }
    if random.random_bool(0.9) {
        let len = data.len() as u16 + 24 - 20;
        data[2..4].copy_from_slice(&len.to_be_bytes());
        let mac = moq_webrtc::open::mac(pick(random, &[b"one", b"two", b"ten"]), &data);
        data.extend([0, 8, 0, 20]);
        data.extend(mac);
        if random.random_bool(0.6) {
            data.extend([0x80, 0x28, 0, 4, 1, 2, 3, 4]);
        }
    }
    let len = data.len() as u16 - 20;
    data[2..4].copy_from_slice(&len.to_be_bytes());
    if random.random_bool(0.3) {
        damage(random, &mut data);
    }
    data
}

pub fn payload(random: &mut Pcg64Mcg) -> Vec<u8> {
    let count = random.random_range(1..12);
    let mut data = bytes(random, count);
    if let Some(last) = data.last_mut()
        && random.random_bool(0.8)
    {
        *last %= 14;
    }
    data
}

/// moq-webrtc's fuzz corpus of offers, and what its fuzzer found.
fn offers() -> &'static [String] {
    static OFFERS: OnceLock<Vec<String>> = OnceLock::new();
    OFFERS.get_or_init(|| {
        let seeds = moq_webrtc::fuzz::seeds().into_iter();
        let mut all: Vec<_> = seeds
            .filter(|it| it.target == "sdp")
            .map(|it| it.data)
            .collect();
        let found = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../.tmp/webrtc/moq/rs/moq-webrtc/fuzz/regressions/sdp"
        );
        for file in std::fs::read_dir(found).expect("what the fuzzer found") {
            let text = std::fs::read_to_string(file.expect("a file").path()).expect("a text");
            let bytes = text.split_whitespace();
            all.push(
                bytes
                    .map(|it| u8::from_str_radix(it, 16).expect("a byte"))
                    .collect(),
            );
        }
        let texts = all.into_iter();
        texts
            .map(|it| String::from_utf8(it[1..].to_vec()).expect("a text"))
            .collect()
    })
}

/// Lines that mean something to moq-webrtc, or nearly.
const LINES: [&str; 34] = [
    "m=audio 9 UDP/TLS/RTP/SAVPF 111",
    "m=video 9 UDP/TLS/RTP/SAVPF 96 97",
    "m=video 0 UDP/TLS/RTP/SAVPF",
    "m=audio 0 UDP/TLS/RTP/SAVPF 0",
    "m=application 9 UDP/DTLS/SCTP webrtc-datachannel",
    "m=audio",
    "m=text 9",
    "m=text 9 X",
    "m=",
    "c=IN IP4 0.0.0.0",
    "a=mid:0",
    "a=mid:1",
    "a=mid:2",
    "a=mid: 3 ",
    "a=group:BUNDLE 0 1 2",
    "a=group:BUNDLE 2",
    "a=group:BUNDLE",
    "a=group:LS 0 1",
    "a=ice-ufrag:abcd",
    "a=ice-pwd:abcdefghijklmnopqrstuvwx",
    "a=ice-pwd:",
    "a=ice-options:trickle",
    "a=setup:actpass",
    "a=fingerprint:sha-256 00:11",
    "a=candidate:1 1 udp 1 192.0.2.1 9 typ host",
    "a=end-of-candidates",
    "a=msid-semantic: WMS stream",
    "a=msid:- track",
    "a=msid:alone",
    "a=ssrc:12 msid:one two three",
    "a=ssrc:12 cname:x",
    "a=ssrc:12",
    "a=inactive",
    "",
];

fn lines(random: &mut Pcg64Mcg, text: &mut Vec<u8>, count: usize) {
    for _ in 0..count {
        text.extend_from_slice(pick(random, &LINES).as_bytes());
        text.extend_from_slice(
            pick(
                random,
                &[
                    "\r\n",
                    "\r\n",
                    "\r\n",
                    "\r\n",
                    "\n",
                    "\r",
                    "\r\r\n",
                    " \r\n",
                    "\u{a0}\r\n",
                ],
            )
            .as_bytes(),
        );
    }
}

fn description(random: &mut Pcg64Mcg) -> Vec<u8> {
    let offers = offers();
    let mut text = Vec::new();
    match random.random_range(0..10) {
        0..=3 => {
            let count = random.random_range(0..30);
            lines(random, &mut text, count);
        }
        4..=8 => {
            // A line here and there of a good one is gone, moved, or another.
            let offer = &offers[random.random_range(0..offers.len())];
            let mut parts: Vec<_> = offer
                .split_inclusive('\n')
                .map(|it| it.as_bytes().to_vec())
                .collect();
            for _ in 0..random.random_range(0..4) {
                let (at, other) = (
                    random.random_range(0..parts.len()),
                    random.random_range(0..parts.len()),
                );
                match random.random_range(0..4) {
                    0 => parts.swap(at, other),
                    1 => parts[at] = Vec::new(),
                    2 => lines(random, &mut parts[at], 1),
                    _ => parts[at] = parts[other].clone(),
                }
            }
            text = parts.concat();
        }
        _ => {
            // Around the most sections that an answer may accept.
            let count = random.random_range(250..264);
            let line = pick(
                random,
                &[
                    "m=audio 9 X 1\r\n",
                    "m=video 9 X 1\na=mid:0\n",
                    "m=x 9 X 1\r\na=mid:1\r\n",
                ],
            );
            text.extend_from_slice(line.repeat(count).as_bytes());
            let more = random.random_range(0..4);
            lines(random, &mut text, more);
        }
    }
    if random.random_bool(0.2) {
        damage(random, &mut text);
    }
    text
}

pub fn sdp(random: &mut Pcg64Mcg) -> Vec<u8> {
    let mut input = bytes(random, 3);
    input.extend(description(random));
    if random.random_bool(0.7) {
        input.push(0);
        input.extend(description(random));
    }
    input
}

pub fn codec(random: &mut Pcg64Mcg) -> Vec<u8> {
    let count = random.random_range(1..160);
    let mut input = bytes(random, count);
    if random.random_bool(0.5) {
        // No configuration record is long enough to be short of bytes.
        input.extend(bytes(random, 200));
    }
    input
}
