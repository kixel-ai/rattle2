//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and with the real `kodecs-opus`,
//! which `just kodecs-syntax-record` wrote.

use opus_range::Decoder;

mod script;

fn bytes(hex: &str) -> Box<[u8]> {
    (0..hex.len() / 2)
        .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
        .collect()
}

/// Rattle's own script gives what the interpreter gave.
#[test]
fn range_cases() {
    let cases = include_str!("../../../rattle/opus_range/mir/cases.txt");
    let answers = include_str!("../../../rattle/opus_range/mir/range_cases.txt");
    assert_eq!(cases.lines().count(), answers.lines().count());
    assert!(answers.lines().count() > 100);
    for (index, (case, answer)) in cases.lines().zip(answers.lines()).enumerate() {
        // Miri would take hours for all.
        if cfg!(miri) && index % 8 != 0 {
            continue;
        }
        assert_eq!(
            opus_range::range_cases(&bytes(case)).to_string(),
            answer,
            "{case}"
        );
    }
}

/// The same calls from safe Rust give what kodecs gave.
#[test]
fn real_opus_agrees() {
    let lines = include_str!("../../../rattle/opus_range/kodecs.txt").lines();
    let mut count = 0;
    for (index, line) in lines.enumerate() {
        count += 1;
        // Miri would take hours for all.
        if cfg!(miri) && index % 8 != 4 {
            continue;
        }
        let [_, hex, answer] = line.split(' ').collect::<Vec<_>>()[..] else {
            panic!("{line} has other than 3 parts")
        };
        let input = bytes(hex);
        let (script, frame) = script::parts(&input);
        let answers = script::answers(script, Decoder::new(frame));
        // Rattle's own script says the same.
        assert_eq!(script::hash(&answers), opus_range::range_cases(&input));
        let said = script::fnv(answers.iter().flatten().flat_map(|it| it.to_le_bytes()));
        assert_eq!(said.to_string(), answer, "{line}\n{answers:?}");
    }
    assert!(count > 100);
}

/// What kodecs asserts, a caller learns from the answer.
#[test]
fn wrong_calls_change_nothing() {
    let mut decoder = Decoder::new(&[0x5a, 0x17, 0xc3]);
    let before = (decoder.range(), decoder.tell_frac());
    assert!(decoder.decode(0).is_none());
    assert!(decoder.decode(u32::MAX).is_none());
    assert!(decoder.decode_bin(32).is_none());
    assert!(decoder.uint(1).is_none());
    assert!(decoder.bits(26).is_none());
    assert!(decoder.icdf(&[255, 254], 8).is_none() || decoder.range() != before.0);
    let mut decoder = Decoder::new(&[0x5a, 0x17, 0xc3]);
    let symbol = decoder.decode(10).expect("a symbol");
    assert!(!decoder.update(symbol, symbol.index() + 1, 11));
    assert!(!decoder.update(symbol, 3, 3));
    assert_eq!((decoder.range(), decoder.tell_frac()), before);
}

/// RFC 6716, section 4.1: "the decoder can read past the end", and gets zeros.
#[test]
fn past_the_end_are_zeros() {
    let mut short = Decoder::new(&[0x91]);
    let mut long = Decoder::new(&[0x91, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    for _ in 0..20 {
        assert_eq!(short.icdf(&[200, 100, 0], 8), long.icdf(&[200, 100, 0], 8));
        assert_eq!(short.range(), long.range());
    }
    assert_eq!(Decoder::new(&[]).bits(25), Some(0));
}
