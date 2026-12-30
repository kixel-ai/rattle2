//! Independent Rust expectations for both pointer widths, scalar alignments and byte orders.

use mir2rs_portability::{Bulk, Number, Sample, Wide, bytes, replace, tagged};

#[test]
fn vectors_keep_their_allocations_and_read_native_slices() {
    let a = vec![0, 5];
    let b = vec![0.0, 7.0];
    let blocks = (a.as_ptr(), b.as_ptr());
    let word = 0xfedc_ba98_7654_3210;
    let (a, b) = replace(&[word], &[-2.5], a, b);
    assert_eq!(blocks, (a.as_ptr(), b.as_ptr()));
    assert_eq!(a, [word, 5]);
    assert_eq!(b, [-2.5, 7.0]);
}

#[test]
fn plain_struct_stride_and_enum_payloads() {
    let align = align_of::<u64>();
    assert_eq!(align_of::<Sample>(), align);
    assert_eq!(size_of::<Sample>(), 17usize.next_multiple_of(align));
    let sample = Sample {
        flag: false,
        word: 0x0102_0304_0506_0708,
        real: -2.5,
    };
    let samples = [
        sample,
        Sample {
            flag: true,
            ..sample
        },
    ];
    let word = sample.word;
    let bits = sample.real.to_bits();
    for (value, low) in [
        (Number::Real(sample.real), bits),
        (Number::Word(word), word),
    ] {
        for (start, high) in [(0, bits), (1, word), (2, 0)] {
            assert_eq!(
                tagged(value, &samples[start..]),
                Wide {
                    flag: start != 2,
                    bits: u128::from(high) << 64 | u128::from(low),
                }
            );
        }
    }
}

#[test]
fn scalar_and_vector_byte_order() {
    let input = [1, 2, 3, 4, 5, 6, 7, 8];
    let (little, big, lanes, read) = bytes(input);
    assert_eq!(little, u64::from_le_bytes(input).to_be_bytes());
    assert_eq!(big, u64::from_be_bytes(input).to_le_bytes());
    assert_eq!(lanes, [4, 3, 2, 1, 8, 7, 6, 5]);
    assert_eq!(read, [0x0403_0201, 0x0807_0605]);
}

/// What proven code finds in a value that it didn't make, and does to it.
fn use_bulk(bulk: &mut Bulk) {
    assert_eq!(bulk.mark(0x23, 5), (false, false));
    assert_eq!(bulk.mark(0x23, 5), (true, true));
    assert_eq!(bulk.mark(0x32, 5), (false, true));
    // Miri would take minutes for all of them.
    let count = if cfg!(miri) { 100 } else { 65536 };
    for word in 0..count {
        assert_eq!(bulk.swap(word + 1), 0);
    }
    if !cfg!(miri) {
        // It starts again.
        assert_eq!(bulk.swap(0), 0);
        assert_eq!((bulk.swap(9), bulk.swap(9)), (1, 2));
    }
}

#[test]
fn zeros_in_place() {
    let run = || {
        const { assert!(size_of::<Bulk>() > 512 << 10) };
        use_bulk(&mut Bulk::zeroed_box());
        let mut all = Bulk::zeroed_vec(3);
        assert_eq!((all.len(), all.capacity()), (3, 3));
        use_bulk(&mut all[2]);
        use_bulk(&mut all[0]);
        assert!(Bulk::zeroed_vec(0).is_empty());
    };
    // The default stack of a wasm32 program has no room for two of them either.
    if cfg!(target_family = "wasm") {
        run();
        return;
    }
    // A worker's stack, half as large as one of them.
    let worker = std::thread::Builder::new().stack_size(256 << 10);
    worker.spawn(run).unwrap().join().unwrap();
}
