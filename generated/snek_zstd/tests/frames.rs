//! Differential tests of the translated MIR, separate from the Rattle safety proof.
use ruzstd::decoding::StreamingDecoder;
use snek_zstd::{decode, decoder_scratch_size, encode, encode_bound, encode_scratch_size};
use std::io::Read;
#[cfg(not(target_arch = "wasm32"))]
use std::io::Write;

fn check(frame: &[u8], data: &[u8]) {
    let mut dst = vec![0xaa; data.len() + 1];
    let n = decode(frame, &mut dst, data.len()).expect("valid frame");
    assert_eq!(n, data.len());
    assert_eq!(&dst[..n], data);
    assert_eq!(dst[n], 0xaa);
    if n != 0 {
        dst[n - 1] = 0xaa;
        assert!(decode(frame, &mut dst, n - 1).is_err());
        assert_eq!(dst[n - 1], 0xaa);
    }
}

fn roundtrip(data: &[u8]) {
    for level in 1..=3 {
        let mut buf = vec![0; encode_bound(data.len()).unwrap()];
        let mut scratch = vec![0; encode_scratch_size(data.len(), level).unwrap()];
        let n = encode(data, &mut buf, &mut scratch, level).expect("compression");
        let frame = &buf[..n];
        check(frame, data);
        #[cfg(not(target_arch = "wasm32"))]
        assert_eq!(zstd::decode_all(frame).unwrap(), data);
        let mut theirs = Vec::new();
        StreamingDecoder::new(frame)
            .unwrap()
            .read_to_end(&mut theirs)
            .unwrap();
        assert_eq!(theirs, data);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut c = zstd::Encoder::new(Vec::new(), level.into()).unwrap();
            c.include_checksum(true).unwrap();
            c.write_all(data).unwrap();
            let mut packed = c.finish().unwrap();
            check(&packed, data);
            *packed.last_mut().unwrap() ^= 1;
            assert!(decode(&packed, &mut buf, data.len()).is_err());
        }
    }
}

#[test]
fn differential() {
    let mut state = 12345u32;
    for n in [0, 1, 7, 31, 32, 127, 256, 4096, 32768, 131073] {
        let data: Vec<_> = (0..n)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                (state % 17) as u8
            })
            .collect();
        roundtrip(&data);
    }
    roundtrip(&[b'x'; 131072]);
    let source = include_bytes!("../../../rattle/snek_zstd/mir/cases.txt").repeat(512);
    roundtrip(&source);
    let rust = ruzstd::encoding::compress_to_vec(
        source.as_slice(),
        ruzstd::encoding::CompressionLevel::Fastest,
    );
    check(&rust, &source);
    let mut buf = vec![0; encode_bound(source.len()).unwrap()];
    let mut scratch = vec![0; encode_scratch_size(source.len(), 3).unwrap()];
    assert!(encode(&source, &mut buf, &mut scratch, 3).unwrap() < source.len());
    assert_eq!(decoder_scratch_size(32768).unwrap(), 32768 + 31 + 32768);
    assert_eq!(
        decoder_scratch_size(1_048_576).unwrap(),
        1_048_576 + 31 + 131_072
    );
}

#[test]
fn aggregate_limit_and_truncation() {
    #[cfg(not(target_arch = "wasm32"))]
    let frame = zstd::encode_all(&b"abc"[..], 3).unwrap();
    #[cfg(target_arch = "wasm32")]
    let frame = {
        let mut f = vec![0; encode_bound(3).unwrap()];
        let mut sc = vec![0; encode_scratch_size(3, 3).unwrap()];
        let n = encode(b"abc", &mut f, &mut sc, 3).unwrap();
        f.truncate(n);
        f
    };
    for n in 0..frame.len() {
        assert!(decode(&frame[..n], &mut [0; 3], 3).is_err());
    }
    let skip = [0x50, 0x2a, 0x4d, 0x18, 1, 0, 0, 0, 42];
    check(&[frame.as_slice(), &skip, &frame].concat(), b"abcabc");
    let two_blocks = [40, 181, 47, 253, 32, 4, 16, 0, 0, 97, 98, 19, 0, 0, 99];
    check(&two_blocks, b"abcc");
    let mut incremental = vec![4];
    incremental.extend(two_blocks);
    assert_ne!(snek_zstd::replay(&incremental), 0);
    incremental[0] = 0;
    assert_eq!(
        snek_zstd::replay(&incremental),
        snek_zstd::replay(&[&[4][..], &two_blocks].concat())
    );
    let bomb = [40, 181, 47, 253, 0, 56, 3, 0, 16, 42]; // RLE of 131072, no declared frame size.
    check(&bomb, &vec![42; 131072]);
    let mut buf = [0x55; 32];
    assert!(decode(&bomb, &mut buf, 31).is_err());
    assert_eq!(buf, [0x55; 32]);
    for bad in [
        &[40, 181, 47, 253, 8, 0][..],
        &[40, 181, 47, 253, 33, 1, 0, 1, 0, 0],
        &[40, 181, 47, 253, 0, 56, 29, 0, 0, 0, 128, 0],
        &[40, 181, 47, 253, 32, 0, 7, 0, 0],
        &[40, 181, 47, 253, 32, 4, 25, 0, 0, 1, 2, 3],
    ] {
        assert!(decode(bad, &mut buf, 32).is_err());
    }
    let mut small_scratch = vec![0; encode_scratch_size(3, 1).unwrap()];
    for level in [0, 4] {
        assert!(encode_scratch_size(3, level).is_err());
        assert!(encode(b"abc", &mut buf, &mut small_scratch, level).is_err());
    }
    assert!(encode(b"abc", &mut buf[..5], &mut small_scratch, 1).is_err());
    assert!(encode(b"abc", &mut buf, &mut small_scratch[..10], 1).is_err());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn retain_history_and_checksum() {
    let data: Vec<_> = (0..4012)
        .map(|i| ((i % 1024 * 29 + i % 11) % 251) as u8)
        .collect();
    let mut c = zstd::Encoder::new(Vec::new(), 3).unwrap();
    c.window_log(10).unwrap();
    c.include_checksum(true).unwrap();
    for chunk in data.chunks(501) {
        c.write_all(chunk).unwrap();
        c.flush().unwrap();
    }
    let frame = c.finish().unwrap();
    check(&frame, &data);
    assert_eq!(frame[5], 0, "1 KiB window");
    let mut probe = vec![4];
    probe.extend(frame);
    let result = snek_zstd::replay(&probe);
    assert_ne!(result, 0);
    probe[0] = 0;
    assert_eq!(result, snek_zstd::replay(&probe));
    probe[0] = 4;
    *probe.last_mut().unwrap() ^= 1;
    assert_eq!(snek_zstd::replay(&probe), 0);
}

#[test]
fn cross_block_huffman_and_negative_controls() {
    use snek_zstd::Error;

    // 1. Incompressible 200 KiB random data (exercises full 256-byte range, raw fallback, >128 KiB blocks).
    let mut state = 0x9e3779b9u32;
    let random: Vec<u8> = (0..200_000)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            (state >> 24) as u8
        })
        .collect();
    roundtrip(&random);

    // 2. Skewed full-byte-range input (>128 bytes included) to exercise FSE-compressed Huffman weights.
    let mut skewed = Vec::with_capacity(180_000);
    for i in 0..180_000usize {
        if i % 19 == 0 {
            skewed.push((i % 256) as u8);
        } else {
            skewed.push(b"etaoin shrdlu\n"[i % 14]);
        }
    }
    roundtrip(&skewed);
    let mut buf = vec![0; encode_bound(skewed.len()).unwrap()];
    let mut scratch = vec![0; encode_scratch_size(skewed.len(), 3).unwrap()];
    let n = encode(&skewed, &mut buf, &mut scratch, 3).unwrap();
    assert!(
        n < skewed.len() / 2,
        "Huffman + LZ77 should compress skewed text well: {n}"
    );

    // 3. Cross-block repetition separated by >128 KiB (verifies >32 KiB cross-block sliding window).
    let mut block_a = Vec::with_capacity(64_000);
    let mut s2 = 0x12345678u32;
    for _ in 0..64_000 {
        s2 = s2.wrapping_mul(1664525).wrapping_add(1013904223);
        block_a.push((s2 >> 24) as u8);
    }
    let mut filler = Vec::with_capacity(160_000);
    for _ in 0..160_000 {
        s2 = s2.wrapping_mul(1664525).wrapping_add(1013904223);
        filler.push((s2 >> 24) as u8);
    }
    let mut cross = Vec::with_capacity(64_000 * 2 + 160_000);
    cross.extend_from_slice(&block_a);
    cross.extend_from_slice(&filler);
    cross.extend_from_slice(&block_a);
    roundtrip(&cross);
    let mut cbuf = vec![0; encode_bound(cross.len()).unwrap()];
    let mut cscratch = vec![0; encode_scratch_size(cross.len(), 3).unwrap()];
    let cn = encode(&cross, &mut cbuf, &mut cscratch, 3).unwrap();
    // Second 64 KiB copy is 224 KiB behind (outside 32 KiB, inside 512 KiB/1 MiB window), so it must compress away!
    assert!(
        cn < block_a.len() + filler.len() + 10_000,
        "cross-block history did not match 224 KiB back: encoded {cn} bytes for {} input",
        cross.len()
    );
    #[cfg(not(target_arch = "wasm32"))]
    assert_eq!(zstd::decode_all(&cbuf[..cn]).unwrap(), cross);

    // 4. Negative controls: explicit error variants.
    let mut out = [0u8; 64];
    // Nonzero dictionary IDs (1-byte, 2-byte, 4-byte):
    assert!(matches!(
        decode(&[40, 181, 47, 253, 33, 1, 0, 1, 0, 0], &mut out, 64),
        Err(Error::Dictionary)
    ));
    assert!(matches!(
        decode(&[40, 181, 47, 253, 34, 1, 0, 0, 1, 0, 0], &mut out, 64),
        Err(Error::Dictionary)
    ));
    assert!(matches!(
        decode(
            &[40, 181, 47, 253, 35, 1, 0, 0, 0, 0, 1, 0, 0],
            &mut out,
            64
        ),
        Err(Error::Dictionary)
    ));
    // Corrupt checksum:
    let mut good_buf = vec![0; encode_bound(16).unwrap()];
    let mut good_scratch = vec![0; encode_scratch_size(16, 3).unwrap()];
    let gn = encode(b"hello world zstd", &mut good_buf, &mut good_scratch, 3).unwrap();
    good_buf[gn - 1] ^= 1;
    assert!(matches!(
        decode(&good_buf[..gn], &mut out, 64),
        Err(Error::Checksum)
    ));
    // Truncated frame:
    assert!(matches!(
        decode(&good_buf[..gn - 1], &mut out, 64),
        Err(Error::Truncated)
    ));
    // Output over max_output_bytes limit (declared frame size > limit):
    good_buf[gn - 1] ^= 1;
    assert!(matches!(
        decode(&good_buf[..gn], &mut out, 15),
        Err(Error::Limit)
    ));
    // Zip-bomb RLE exceeding limit with no declared frame size:
    let bomb = [40, 181, 47, 253, 0, 56, 3, 0, 16, 42];
    assert!(matches!(decode(&bomb, &mut out, 32), Err(Error::Limit)));
    // Oversized window descriptor (> 128 MiB: byte 137 => 144 MiB, byte 255 => 4.12 TiB):
    assert!(matches!(
        decode(&[40, 181, 47, 253, 0, 137, 1, 0, 0], &mut out, 64),
        Err(Error::Limit)
    ));
    assert!(matches!(
        decode(&[40, 181, 47, 253, 0, 255, 1, 0, 0], &mut out, 64),
        Err(Error::Limit)
    ));
    assert!(decoder_scratch_size(usize::MAX).is_err());
}
