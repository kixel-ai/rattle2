//! Differential tests of the translated MIR, separate from the Rattle safety proof.
use ruzstd::decoding::StreamingDecoder;
use snek_zstd::{decode, encode};
use std::io::{Read, Write};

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
        let mut buf = vec![0; data.len() + 24 + 3 * (data.len() / 32768)];
        let n = encode(data, &mut buf, level).expect("compression");
        let frame = &buf[..n];
        check(frame, data);
        assert_eq!(zstd::decode_all(frame).unwrap(), data);
        let mut theirs = Vec::new();
        StreamingDecoder::new(frame)
            .unwrap()
            .read_to_end(&mut theirs)
            .unwrap();
        assert_eq!(theirs, data);
        let mut c = zstd::Encoder::new(Vec::new(), level.into()).unwrap();
        c.include_checksum(true).unwrap();
        c.write_all(data).unwrap();
        let mut packed = c.finish().unwrap();
        check(&packed, data);
        *packed.last_mut().unwrap() ^= 1;
        assert!(decode(&packed, &mut buf, data.len()).is_err());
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
    let mut buf = vec![0; source.len()];
    assert!(encode(&source, &mut buf, 3).unwrap() < source.len());
}

#[test]
fn aggregate_limit_and_truncation() {
    let frame = zstd::encode_all(&b"abc"[..], 3).unwrap();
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
    for level in [0, 4] {
        assert!(encode(b"abc", &mut buf, level).is_err());
    }
    assert!(encode(b"abc", &mut buf[..5], 1).is_err());
}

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
