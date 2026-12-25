//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and with the real kodecs-h264,
//! which `just record h264_cabac_spike` wrote.

use h264_cabac_spike::{Context, Engine, Terminated};

mod script;

/// In a block of its own, so that a sanitizer sees a read past the end.
fn bytes(hex: &str) -> Box<[u8]> {
    (0..hex.len() / 2)
        .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
        .collect()
}

/// Rattle's own script gives what the interpreter gave.
#[test]
fn engine_cases() {
    let cases = include_str!("../../../rattle/h264_cabac_spike/mir/cases.txt");
    let answers = include_str!("../../../rattle/h264_cabac_spike/mir/engine_cases.txt");
    assert_eq!(cases.lines().count(), answers.lines().count());
    assert!(answers.lines().count() > 100);
    for (index, (case, answer)) in cases.lines().zip(answers.lines()).enumerate() {
        // Miri would take minutes for all.
        if cfg!(miri) && index % 8 != 0 {
            continue;
        }
        let said = h264_cabac_spike::engine_cases(&bytes(case));
        assert_eq!(said.to_string(), answer, "{case}");
    }
}

/// FNV-1a.
fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, it| {
        (hash ^ u64::from(*it)).wrapping_mul(0x100_0000_01b3)
    })
}

/// The same calls from safe Rust give what kodecs gave.
#[test]
fn kodecs_agrees() {
    let lines = include_str!("../../../rattle/h264_cabac_spike/kodecs.txt").lines();
    assert!(lines.clone().count() > 100);
    for (index, line) in lines.enumerate() {
        // Miri would take minutes for all.
        if cfg!(miri) && index % 16 != 0 {
            continue;
        }
        let [_, hex, answer] = line.split(' ').collect::<Vec<_>>()[..] else {
            panic!("{line} has other than 3 parts")
        };
        let said = script::answers::<Engine>(&bytes(hex)).map_or(0, |it| hash(&it));
        assert_eq!(said.to_string(), answer, "{line}");
    }
}

/// What the contracts say of any bytes, on some of them.
#[test]
fn registers_stay_in_range() {
    let data: Vec<u8> = (0..64u32).map(|it| (it * it * 37) as u8).collect();
    let mut engine = Engine::start(&data, 0).expect("an engine");
    let mut ctx = Context::new(0);
    for _ in 0..2000 {
        let before = engine.consumed();
        engine.decision(&mut ctx);
        assert!((256..512).contains(&engine.range()) && engine.offset() < engine.range());
        assert!(engine.consumed() <= before + 7);
    }
    assert!(engine.consumed() > 8 * data.len() as u64);
}

/// No engine is left after a 1.
#[test]
fn the_end_is_the_last_bit() {
    // `codIOffset` is 509, of a range of 510.
    let data = [0xfe, 0x80];
    let engine = Engine::start(&data, 0).expect("an engine");
    assert_eq!(engine.offset(), 509);
    assert!(matches!(engine.terminate(), Terminated::End(9)));
    assert!(Engine::start(&[0xff, 0], 0).is_none());
    assert!(Engine::resume(&data, 9, 300, 255).is_none());
    assert!(Engine::resume(&data, 9, 300, 300).is_none());
}
