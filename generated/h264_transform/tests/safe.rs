//! That safe Rust can't make a value which Rattle's proof doesn't cover.

use h264_transform::{Qp, forward4x4, satd4x4, scalar_forward4x4, scalar_satd4x4};

#[test]
fn only_52_quantizers() {
    for value in 0..=u8::MAX {
        assert_eq!(Qp::try_from(value).is_ok(), value < 52);
    }
}

#[test]
fn a_block_needs_all_of_its_rows() {
    let samples = [9; 64];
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
            let short: Box<[u8]> = samples[..len].into();
            let enough = stride
                .checked_mul(3)
                .and_then(|it| it.checked_add(4))
                .is_some_and(|it| it <= len);
            for (src, pred) in [
                ((&*short, stride), (&samples[..], 4)),
                ((&samples[..], 4), (&*short, stride)),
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
            }
        }
    }
}
