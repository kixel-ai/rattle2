//! Compares the translation with the answers of Rattle's interpreter, which `rattle/mir.sh` wrote.
//!
//! This reads each case as `rattle/comb/src/cases.rt` does, but in Rust, and calls only the safe functions.

use comb::{Tapset, Window, comb, fade, filter, filter_in_place, filter_into};

struct Hash(u64);

impl Hash {
    fn add(&mut self, value: u64) {
        self.0 = (self.0 ^ value).wrapping_mul(0x100000001b3).rotate_left(5);
    }

    fn samples(&mut self, samples: &[f32]) {
        for it in samples {
            // Which NaN it is may differ from run to run.
            self.add(if it.is_nan() {
                1
            } else {
                u64::from(it.to_bits())
            });
        }
    }
}

fn answer(case: &[u8]) -> u64 {
    let (header, bytes) = case.split_at(15);
    let word = |at: usize| u16::from_le_bytes([header[at], header[at + 1]]);
    let gain = |at: usize| f32::from_bits(u32::from(word(at)) << 16);
    let has = |flag: u8| header[0] & flag != 0;
    let (Ok(old), Ok(new)) = (Tapset::try_from(header[1]), Tapset::try_from(header[2])) else {
        return 1;
    };
    let old = filter(word(3).into(), gain(11), old);
    let new = filter(word(5).into(), gain(13), new);
    let (at, n) = (usize::from(word(7)), usize::from(word(9)));

    let weights: [f32; 120] = std::array::from_fn(|it| (it + 1) as f32 / 121.0);
    let window = has(1).then(|| Window::try_from(&weights[..]).expect("120 weights"));
    let Some(comb) = comb(fade(old, new, window), at, n) else {
        return 3;
    };

    let samples: Vec<f32> = if has(2) {
        let (pairs, _) = bytes.as_chunks();
        pairs
            .iter()
            .map(|it| f32::from(i16::from_le_bytes(*it)) / 32768.0)
            .collect()
    } else {
        let (words, _) = bytes.as_chunks();
        words.iter().map(|it| f32::from_le_bytes(*it)).collect()
    };
    // In blocks of their own, so that a sanitizer sees a read past the end.
    let count = at + n - usize::from(has(4));
    let mut buf: Box<[f32]> = samples.iter().copied().cycle().take(count).collect();
    let mut out = vec![7.0; if has(8) { n - 1 } else { n + 1 }].into_boxed_slice();
    let mut hash = Hash(0);
    hash.add(filter_into(&buf, comb, &mut out).is_ok().into());
    hash.samples(&out);
    hash.add(filter_in_place(&mut buf, comb).is_ok().into());
    hash.samples(&buf);
    hash.0
}

#[test]
fn comb_cases() {
    let cases = include_str!("../../../rattle/comb/mir/cases.txt");
    let answers = include_str!("../../../rattle/comb/mir/comb_cases.txt");
    assert_eq!(cases.lines().count(), 186);
    assert_eq!(answers.lines().count(), 186);
    for (case, expected) in cases.lines().zip(answers.lines()) {
        let bytes: Vec<u8> = (0..case.len() / 2)
            .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        assert_eq!(answer(&bytes).to_string(), expected, "{case}");
    }
}
