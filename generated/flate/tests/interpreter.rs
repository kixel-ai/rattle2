//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.
//!
//! This reads each case as `rattle/flate/src/cases.rt` does, but in Rust, and calls only the safe functions.

use flate::{Decoder, Encoder, Refused};

struct Hash(u64);

impl Hash {
    fn add(&mut self, value: u64) {
        self.0 = (self.0 ^ value).wrapping_mul(0x100000001b3).rotate_left(5);
    }

    fn bytes(&mut self, bytes: &[u8]) {
        self.add(bytes.len() as u64);
        for it in bytes {
            self.add(u64::from(*it));
        }
    }

    fn read(&mut self, decoder: &mut Decoder, sent: &[u8], size: usize) {
        match decoder.frame(sent, size) {
            Ok(mut segments) => {
                while let Some(part) = segments.next() {
                    self.bytes(&part);
                }
            }
            Err(Refused::WrongSize) => self.add(1 << 32),
            Err(Refused::Malformed) => self.add(2 << 32),
        }
        self.add(decoder.held() as u64);
    }
}

fn answer(mut case: &[u8]) -> u64 {
    let (mut encoder, mut decoder, mut hash) = (Encoder::new(), Decoder::new(), Hash(0));
    while let Some(([step, header @ ..], rest)) = case.split_first_chunk::<5>() {
        let word = |at: usize| usize::from(u16::from_le_bytes([header[at], header[at + 1]]));
        let (size, (given, rest)) = (word(0), rest.split_at(word(2)));
        case = rest;
        // In a block of its own, so that a sanitizer sees a read past the end.
        let given: Box<[u8]> = given.into();
        match step {
            0 => {
                encoder.reset();
                decoder.reset();
            }
            1 => {
                let frame: Box<[u8]> = given.iter().copied().cycle().take(size).collect();
                let sent = encoder.frame(&frame).into_boxed_slice();
                hash.bytes(&sent);
                hash.add(encoder.held() as u64);
                hash.read(&mut decoder, &sent, size);
            }
            2 => hash.read(&mut decoder, &given, size),
            _ => hash.read(&mut decoder, &given, size * 16),
        }
    }
    hash.0
}

#[test]
fn flate_cases() {
    let cases = include_str!("../../../rattle/flate/mir/cases.txt");
    let answers = include_str!("../../../rattle/flate/mir/flate_cases.txt");
    assert_eq!(cases.lines().count(), answers.lines().count());
    assert!(cases.lines().count() > 200);
    for (index, (case, expected)) in cases.lines().zip(answers.lines()).enumerate() {
        // Miri would take hours for all.
        if cfg!(miri) && (index % 12 != 0 || case.len() > 2 * 400) {
            continue;
        }
        let bytes: Vec<u8> = (0..case.len() / 2)
            .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        assert_eq!(answer(&bytes).to_string(), expected, "case {index}: {case}");
    }
}
