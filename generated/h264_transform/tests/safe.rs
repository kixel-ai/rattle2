//! That safe Rust can't make a value which Rattle's proof doesn't cover.

use h264_transform::{
    Qp, forward4x4, forward16x4, satd4x4, satd16x4, satd16x16, scalar_forward4x4, scalar_satd4x4,
};

#[test]
fn only_52_quantizers() {
    for value in 0..=u8::MAX {
        assert_eq!(Qp::try_from(value).is_ok(), value < 52);
    }
}

#[test]
fn a_block_needs_all_of_its_rows() {
    let samples = [9; 300];
    let has = |rows: usize, width: usize, stride: usize, len: usize| {
        let last = stride.checked_mul(rows - 1);
        last.and_then(|it| it.checked_add(width))
            .is_some_and(|it| it <= len)
    };
    for stride in [
        0,
        1,
        4,
        17,
        20,
        21,
        usize::MAX / 3,
        usize::MAX / 2 + 1,
        usize::MAX,
    ] {
        for len in 0..=samples.len() {
            // Miri would take a quarter of an hour for all, so it gets those next to where an answer changes.
            let answers =
                |len| [(4, 4), (4, 16), (16, 16)].map(|(rows, it)| has(rows, it, stride, len));
            if cfg!(miri)
                && answers(len) == answers(len + 1)
                && answers(len) == answers(len.max(1) - 1)
            {
                continue;
            }
            let short: Box<[u8]> = samples[..len].into();
            let [enough, strip, macroblock] = answers(len);
            for (src, pred) in [
                ((&*short, stride), (&samples[..], 16)),
                ((&samples[..], 16), (&*short, stride)),
            ] {
                assert_eq!(satd4x4(src.0, src.1, pred.0, pred.1), enough.then_some(0));
                assert_eq!(
                    scalar_satd4x4(src.0, src.1, pred.0, pred.1),
                    enough.then_some(0)
                );
                assert_eq!(forward4x4(src.0, src.1, pred.0, pred.1).is_some(), enough);
                assert_eq!(
                    scalar_forward4x4(src.0, src.1, pred.0, pred.1).is_some(),
                    enough
                );
                let costs = satd16x4(src.0, src.1, pred.0, pred.1);
                assert_eq!(costs, strip.then_some([0; 4]));
                assert_eq!(forward16x4(src.0, src.1, pred.0, pred.1).is_some(), strip);
                let cost = satd16x16(src.0, src.1, pred.0, pred.1);
                assert_eq!(cost, macroblock.then_some(0));
            }
        }
    }
}
