//! That `kio` does what `rattle/clock` promises of it. The numbers here are what its `ensures` say.

use stand_ins::clock::{after, since};

/// Numbers near each power of two and each end.
fn numbers() -> impl Iterator<Item = u64> + Clone {
    (0..64)
        .step_by(if cfg!(miri) { 9 } else { 1 })
        .flat_map(|shift| {
            let power = 1u64 << shift;
            [
                power - 1,
                power,
                power + 1,
                u64::MAX - power,
                u64::MAX - (power - 1),
            ]
        })
}

#[test]
fn it_keeps_the_contracts() {
    for at in numbers() {
        for other in numbers() {
            let sum = u128::from(at) + u128::from(other);
            assert_eq!(u128::from(after(at, other)), sum.min(18446744073709551615));
            let difference = i128::from(at) - i128::from(other);
            assert_eq!(i128::from(since(at, other)), difference.max(0));
        }
    }
}
