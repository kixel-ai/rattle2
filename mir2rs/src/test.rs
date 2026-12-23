//! The parts of the runtime that no translated crate's cases reach, or only on another target.

use crate::rt;
use std::time::{Duration, Instant};

#[test]
fn casts_stop_at_the_ends_of_a_type() {
    assert_eq!(rt::saturate!(-1i32, i32, u8), 0);
    assert_eq!(rt::saturate!(300i32, i32, u8), 255);
    assert_eq!(rt::saturate!(7i32, i32, u8), 7);
    assert_eq!(rt::saturate!(i128::MIN, i128, i64), i64::MIN);
    assert_eq!(rt::saturate!(u128::MAX, u128, i128), i128::MAX);
    assert_eq!(rt::saturate!(u64::MAX, u64, i64), i64::MAX);
    assert_eq!(rt::saturate!(-1isize, isize, u128), 0);
    // SAFETY: it fits.
    assert_eq!(unsafe { rt::exact!(200i32, i32, u8) }, 200u8);
}

#[test]
fn a_bitmask_has_each_lane() {
    fn check<const LANES: usize>() {
        let last = if LANES == 64 {
            u64::MAX
        } else {
            (1 << LANES) - 1
        };
        for bits in [0, 1, last, last & 0xa5c3_9669_5a3c_f00f, 1 << (LANES - 1)] {
            let bytes: [i8; LANES] =
                core::array::from_fn(|i| if bits >> i & 1 == 1 { -128 } else { 127 });
            assert_eq!(rt::bitmask(bytes, |it| it < 0), bits, "{LANES} lanes");
            let bools: [bool; LANES] = core::array::from_fn(|i| bits >> i & 1 == 1);
            assert_eq!(rt::bitmask(bools, |it| it), bits, "{LANES} lanes");
            let words: [i64; LANES] =
                core::array::from_fn(|i| if bits >> i & 1 == 1 { -1 } else { 1 });
            assert_eq!(rt::bitmask(words, |it| it < 0), bits, "{LANES} lanes");
        }
    }
    check::<1>();
    check::<4>();
    check::<16>();
    check::<17>();
    check::<32>();
    check::<64>();
}

#[test]
fn minimum_and_maximum_of_floats() {
    use rt::float64::{canonical, maximum, minimum};
    assert!(minimum(1.0, f64::NAN).is_nan() && maximum(f64::NAN, 1.0).is_nan());
    assert!(minimum(0.0, -0.0).is_sign_negative() && maximum(-0.0, 0.0).is_sign_positive());
    assert_eq!((minimum(1.0, 2.0), maximum(1.0, 2.0)), (1.0, 2.0));
    assert_eq!(canonical(-f64::NAN).to_bits(), 0x7ff8_0000_0000_0000);
    assert_eq!(canonical(-1.5), -1.5);
}

#[test]
fn bytes_compare_in_order_and_without_a_sign() {
    let compare = |left: &[u8], right: &[u8]| {
        assert_eq!(left.len(), right.len());
        // SAFETY: both have that many bytes.
        unsafe { rt::compare_bytes(left.as_ptr(), right.as_ptr(), left.len()) }
    };
    assert_eq!(compare(b"ab", b"ac"), -1);
    assert_eq!(compare(b"\xff", b"\x01"), 1);
    assert_eq!(compare(b"same", b"same"), 0);
    assert_eq!(compare(b"", b""), 0);
}

#[test]
fn a_futex_sleeps_only_while_its_word_is_the_same() {
    use std::sync::atomic::{AtomicU32, Ordering};
    let word = AtomicU32::new(1);
    let long = Duration::from_secs(60);
    let start = Instant::now();
    // SAFETY: the word outlives the call.
    unsafe { rt::wait(word.as_ptr().cast(), 2, Some(long)) };
    assert!(
        start.elapsed() < long,
        "it slept although the word had changed"
    );

    std::thread::scope(|scope| {
        scope.spawn(|| {
            while word.load(Ordering::Acquire) == 1 {
                // SAFETY: as above.
                unsafe { rt::wait(word.as_ptr().cast(), 1, None) };
            }
        });
        word.store(2, Ordering::Release);
        rt::wake(word.as_ptr().cast());
    });
}
