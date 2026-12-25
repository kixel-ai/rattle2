//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and with the real `kodecs-opus`,
//! which `just record opus_range` wrote.

use opus_range::Decoder;

mod script;

const CASES: &str = include_str!("../../../rattle/opus_range/mir/cases.txt");

record::agree! { CASES, opus_range: range_cases; range }

/// The same calls from safe Rust give what kodecs gave.
#[test]
fn range() {
    record::replay(CASES, "range", |input| {
        let (script, frame) = script::parts(input);
        let answers = script::answers(script, Decoder::new(frame));
        // Rattle's own script says the same.
        assert_eq!(script::hash(&answers), opus_range::range_cases(input));
        script::fnv(answers.iter().flatten().flat_map(|it| it.to_le_bytes()))
    });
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
