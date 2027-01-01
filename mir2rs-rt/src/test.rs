//! The parts of the runtime that no translated crate's cases reach, or only on another target.

mod simd;

use crate::rt;
use core::mem::size_of;
use std::time::{Duration, Instant};

#[test]
fn allocations_preserve_alignment_and_contents_across_resizes() {
    let block = rt::allocate(8, 16, true);
    assert!(!block.is_null() && block.addr().is_multiple_of(16));
    // SAFETY: each operation uses the live block and its current layout.
    unsafe {
        assert_eq!(block.cast::<u64>().read(), 0);
        block.write(42);
        assert!(rt::reallocate(block, 8, usize::MAX, 16).is_null());
        let large = rt::reallocate(block, 8, 32, 16);
        assert!(!large.is_null() && large.addr().is_multiple_of(16));
        assert_eq!(large.read(), 42);
        let empty = rt::reallocate(large, 32, 0, 16);
        assert_eq!(empty.addr(), 16);
        let small = rt::reallocate(empty, 0, 1, 16);
        assert!(!small.is_null());
        small.write(7);
        rt::deallocate(small, 1, 16);
        rt::deallocate(rt::allocate(0, 16, false), 0, 16);
    }
}

#[test]
fn vec_parts_transfer_ownership_and_items_use_the_source_stride() {
    unsafe fn read(start: *const u8) -> u32 {
        // SAFETY: the iterator visits elements of the u16 vector below.
        u32::from(unsafe { start.cast::<u16>().read() })
    }
    let mut values = Vec::with_capacity(8);
    values.extend([1u16, 500, 3, 4]);
    let cap = values.capacity();
    let (start, capacity, len) = rt::vec_parts(values);
    assert_eq!((capacity, len), (cap, 4));
    // SAFETY: ownership is returned exactly once with the original type and layout.
    let values = unsafe { Vec::from_raw_parts(start.cast::<u16>(), len, capacity) };
    // SAFETY: values is live and unchanged throughout the iteration.
    let mut items = unsafe { rt::Items::new(values.as_ptr(), len, read) };
    assert_eq!(items.array(), [1, 500, 3, 4]);
    assert_eq!(items.next_back(), Some(4));
    assert_eq!(items.nth(1), Some(500));
    assert_eq!(items.len(), 1);
    assert_eq!(items.next(), Some(3));
    assert!(items.is_empty());
    assert_eq!(items.next_back(), None);
    assert_eq!(items.nth(usize::MAX), None);
}

#[test]
fn unaligned_tags_change_only_the_requested_bytes() {
    for size in [1, 2, 4, 8] {
        let mut words = [u64::MAX; 2];
        let start = words.as_mut_ptr().cast::<u8>();
        let tag = 0x0123_4567_89ab_cdef;
        // SAFETY: even the widest tag and the adjacent bytes fit in the initialized array.
        unsafe {
            rt::put_tag(start, 1, size, tag, false);
            let mask = u64::MAX >> (64 - size * 8);
            assert_eq!(rt::tag(start, 1, size, false), tag & mask);
            assert_eq!(start.read(), 255);
            assert_eq!(start.add(1 + size).read(), 255);
        }
    }
}

#[test]
fn no_unwind_returns_the_owned_result() {
    assert_eq!(rt::no_unwind(|| String::from("ok")), "ok");
}

#[test]
#[cfg(all(unix, not(miri), panic = "unwind"))]
fn no_unwind_aborts_on_panic() {
    use std::os::unix::process::ExitStatusExt;
    const CHILD: &str = "MIR2RS_PANIC_CHILD";
    if std::env::var_os(CHILD).is_some() {
        rt::no_unwind(|| panic!("cannot unwind through MIR"));
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "test::no_unwind_aborts_on_panic"])
        .env(CHILD, "1")
        .output()
        .unwrap();
    assert_eq!(output.status.signal(), Some(6), "{output:?}");
}

#[test]
fn pointer_provenance_survives_a_blob_copy() {
    #[derive(Clone, Copy)]
    #[repr(C, align(32))]
    struct Wide {
        pointer: *mut u8,
        number: u128,
    }

    type Pair = rt::Aligned16<Option<(*mut u8, u128)>>;
    type Narrow = rt::Aligned8<Option<(*mut u8, u64)>>;
    let mut byte = 7u8;
    let pointer = &raw mut byte;

    // SAFETY: a blob accepts any bytes, including padding. Each copy is read back at its original type while byte is live.
    unsafe {
        let pair = rt::Aligned16(Some((pointer, 0xfeed_u128)));
        let blob: rt::Blob<16, { size_of::<Pair>() / 16 }, true> = rt::transmute(pair);
        let pair: Pair = rt::transmute(std::hint::black_box(blob));
        let (at, number) = pair.0.unwrap();
        assert_eq!((*at, number), (7, 0xfeed));
        *at = 8;

        let narrow = rt::Aligned8(Some((pointer, 0xbeef_u64)));
        let blob: rt::Blob<8, { size_of::<Narrow>() / 8 }, true> = rt::transmute(narrow);
        let narrow: Narrow = rt::transmute(std::hint::black_box(blob));
        let (at, number) = narrow.0.unwrap();
        assert_eq!((*at, number), (8, 0xbeef));
        *at = 9;

        let wide = Wide {
            pointer,
            number: 0xcafe,
        };
        let blob: rt::Blob<32, 1, true> = rt::transmute(wide);
        let wide: Wide = rt::transmute(std::hint::black_box(blob));
        assert_eq!((*wide.pointer, wide.number), (9, 0xcafe));
    }
}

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

/// The ends are exact, whether or not the float has room for the greatest integer. What doesn't fit stops, as tests/runs.rs has.
#[test]
fn floats_lose_their_fraction() {
    // SAFETY: each fits without its fraction.
    unsafe {
        assert_eq!(rt::float_to_int!(-0.9f64, f64, u8), 0);
        assert_eq!(rt::float_to_int!(255.9f32, f32, u8), 255);
        assert_eq!(rt::float_to_int!(2147483647.9f64, f64, i32), i32::MAX);
        assert_eq!(rt::float_to_int!(-2147483648.9f64, f64, i32), i32::MIN);
        let below = (1u64 << 63) as f32;
        assert_eq!(rt::float_to_int!(-below, f32, i64), i64::MIN);
        assert_eq!(rt::float_to_int!(below, f32, u64), 1 << 63);
        assert_eq!(
            rt::float_to_int!(f32::MAX, f32, u128),
            u128::MAX << 104 // Its 24 bits are the greatest.
        );
        assert_eq!(rt::float_to_int!(-7.5f64, f64, isize), -7);
    }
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
fn bit_and_carryless_operations_match_reference_vectors() {
    assert_eq!(rt::move_bits::<true>(0x36ee7c87, 0xbcd2f4d9), 0xa4d22019);
    assert_eq!(rt::move_bits::<false>(0x36ee7c87, 0xbcd2f4d9), 0x375f1);
    assert_eq!(
        rt::carryless::<32>(0x36ee7c87, 0xbcd2f4d9).0 as u32,
        0x742dfe8f
    );
    let (low, high) = rt::carryless::<32>(0x36ee7c87, 0xbcd2f4d9);
    let mut reference = 0u64;
    for bit in 0..32 {
        if (0xbcd2f4d9u32 >> bit) & 1 != 0 {
            reference ^= (0x36ee7c87u64) << bit;
        }
    }
    assert_eq!(
        (low as u32, high as u32),
        (reference as u32, (reference >> 32) as u32)
    );
}

#[test]
fn sha_dispatch_matches_scalar_fips_schedule_steps() {
    let state = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let words = [0x61626380, 0, 0, 0];
    assert_eq!(
        rt::sha256_rounds(state, words),
        rt::sha256_rounds_scalar(state, words)
    );
    let schedule = std::array::from_fn(|index| (index as u32).wrapping_mul(0x01020304));
    assert_eq!(
        rt::sha256_schedule(schedule),
        rt::sha256_schedule_scalar(schedule)
    );
}

/// As in Rattle, whose `Bulk.antt` asks nothing of a pointer to no bytes. Miri runs this too.
#[test]
fn null_has_no_bytes_to_copy_or_fill() {
    use std::ptr::{null, null_mut};
    let mut bytes = [1u8, 2, 3];
    let own = bytes.as_mut_ptr();
    // SAFETY: there are no bytes, and then as many as each pointer has.
    unsafe {
        for (from, to) in [
            (null(), null_mut()),
            (null(), own),
            (own.cast_const(), null_mut()),
        ] {
            rt::copy_bytes(from, to, 0);
            rt::copy_bytes_nonoverlapping(from, to, 0);
            rt::fill_bytes(to, 9, 0);
        }
        rt::copy_bytes(own, own.add(1), 2);
        rt::copy_bytes_nonoverlapping([7u8].as_ptr(), own, 1);
        rt::fill_bytes(own.add(2), 9, 1);
    }
    assert_eq!(bytes, [7, 1, 9]);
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
        rt::wake(word.as_ptr().cast(), 1);
    });
}

#[test]
fn a_futex_wakes_by_itself_when_its_time_is_up() {
    let word = std::sync::atomic::AtomicU32::new(1);
    // Zero only yields. With no wake, any that slept without a timeout would hang this.
    for nanoseconds in [0, 1, 2_000_000] {
        // SAFETY: the word outlives the call.
        unsafe {
            rt::wait(
                word.as_ptr().cast(),
                1,
                Some(Duration::from_nanos(nanoseconds)),
            )
        };
    }
}

#[cfg(not(all(target_os = "linux", not(miri))))]
#[test]
#[ignore = "only Linux's own futexes say how many they woke"]
fn a_futex_wakes_as_many_as_asked_and_only_of_its_word() {}

#[cfg(all(target_os = "linux", not(miri)))]
#[test]
fn a_futex_wakes_as_many_as_asked_and_only_of_its_word() {
    use std::sync::atomic::{AtomicU32, Ordering};
    let (word, other) = (AtomicU32::new(0), AtomicU32::new(0));
    let sleep = |word: &AtomicU32| {
        while word.load(Ordering::Acquire) == 0 {
            // SAFETY: the word outlives the call.
            unsafe { rt::wait(word.as_ptr().cast(), 0, None) };
        }
    };
    let wake = |word: &AtomicU32, count| rt::sleepers::wake(word.as_ptr(), count);
    /// Whether a wake ever has exactly this many, and none before it has more.
    fn reaches(count: u8, wake: impl Fn(u32) -> std::ffi::c_long) -> bool {
        loop {
            let woken = wake(count.into());
            if woken == std::ffi::c_long::from(count) {
                return true;
            }
            if !(0..count.into()).contains(&woken) {
                return false;
            }
            std::thread::yield_now();
        }
    }
    let is_exact = std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| sleep(&word));
        }
        scope.spawn(|| sleep(&other));
        // Each goes back to sleep, so all four sleep at once again. The fifth is never one of them.
        let is_exact = [4, 1, 2, 3, 1, 4]
            .repeat(100)
            .into_iter()
            .all(|count| reaches(count, |it| wake(&word, it)))
            && reaches(1, |it| wake(&other, it));
        for word in [&word, &other] {
            word.store(1, Ordering::Release);
            wake(word, u32::MAX);
        }
        is_exact
    });
    assert!(is_exact, "it woke more than it was asked to");
}

#[test]
fn the_two_halves_of_bit_strings_meet_at_bit_64() {
    let top = 1u128 << 127;
    let boundary = 1u128 << 64;
    for mask in [
        0,
        1,
        top,
        top | 1,
        boundary - 1,
        boundary,
        u128::MAX,
        !0 / 3,
    ] {
        for x in [0, 1, top, boundary, boundary - 1, !0] {
            let packed = rt::move_bits::<false>(x, mask);
            assert_eq!(packed, rt::move_bits_scalar::<false>(x, mask));
            assert_eq!(rt::move_bits::<true>(packed, mask), x & mask);
            assert_eq!(
                rt::move_bits::<true>(x, mask),
                rt::move_bits_scalar::<true>(x, mask)
            );
            let mut expected = (0u128, 0u128);
            for i in 0..128 {
                if mask & (1 << i) != 0 {
                    expected.0 ^= x << i;
                    if i != 0 {
                        expected.1 ^= x >> (128 - i);
                    }
                }
            }
            assert_eq!(rt::carryless::<128>(x, mask), expected);
        }
    }
}

#[test]
#[cfg_attr(target_family = "wasm", ignore = "it has no threads")]
fn zeros_right_on_the_heap() {
    #[repr(align(64))]
    struct Lines([u8; 3 << 18]);
    struct Nothing;

    // A thread with less room than one value has. Miri sees each byte that nothing wrote.
    let small = std::thread::Builder::new().stack_size(256 << 10);
    let run = || {
        // SAFETY: zeros are numbers, and a value without any byte.
        unsafe {
            let mut one = rt::zeroed_box::<Lines>();
            assert!((&raw const *one).addr().is_multiple_of(64));
            assert_eq!((one.0[0], one.0[(3 << 18) - 1]), (0, 0));
            one.0[5] = 1;
            let mut some = rt::zeroed_vec::<Lines>(2);
            assert_eq!((some.len(), some.capacity(), some[1].0[7]), (2, 2, 0));
            some.shrink_to_fit();
            assert_eq!(rt::zeroed_vec::<u64>(0).capacity(), 0);
            drop(rt::try_zeroed_box::<Nothing>().unwrap());
            assert_eq!(rt::try_zeroed_vec::<Nothing>(5).unwrap().len(), 5);
            let one = rt::try_zeroed_box::<Lines>().unwrap();
            assert!((&raw const *one).addr().is_multiple_of(64));
            assert_eq!(one.0[(3 << 18) - 1], 0);
            drop(rt::zeroed_box::<Nothing>());
            assert_eq!(rt::zeroed_vec::<Nothing>(5).len(), 5);
        }
    };
    small.spawn(run).unwrap().join().unwrap();
}

#[test]
#[cfg_attr(target_family = "wasm", ignore = "a panic ends the program")]
#[should_panic = "capacity overflow"]
fn more_zeros_than_a_block_can_have() {
    // SAFETY: zeros are numbers.
    drop(unsafe { rt::zeroed_vec::<u64>(usize::MAX / 4) });
}
