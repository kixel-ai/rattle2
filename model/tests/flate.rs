//! The codec and the checks around it.

use bytes::Bytes;
use rattle_model::{Decoder, Encoder, Error, bound};

/// Bytes that hardly compress.
fn noise(len: usize, seed: u32) -> Vec<u8> {
    let mut state = seed;
    let mut next = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 24) as u8
    };
    (0..len).map(|_| next()).collect()
}

fn sent(frames: &[Vec<u8>]) -> Vec<Bytes> {
    let mut encoder = Encoder::new();
    let frames = frames.iter().map(|it| encoder.frame(it));
    frames.collect::<Result<_, _>>().expect("it compresses")
}

const MIB: usize = 1024 * 1024;

#[test]
fn frames_come_back() {
    // Miri would take hours for a segment.
    let large = if cfg!(miri) { 9000 } else { MIB };
    let mut frames = vec![Vec::new(), b"a".to_vec(), b"abc".repeat(3000)];
    for len in [1, 8191, 8192, 8193, large - 1, large, large + 1] {
        frames.push(noise(len, len as u32));
    }
    let mut decoder = Decoder::new();
    for (frame, sent) in frames.iter().zip(sent(&frames)) {
        assert!(sent.len() as u64 <= bound(frame.len() as u64));
        let segments = decoder.frame(&sent, frame.len()).expect("whole");
        assert_eq!(segments.concat(), *frame);
        assert_eq!(segments.len(), frame.len().div_ceil(MIB));
        assert!(segments.iter().rev().skip(1).all(|it| it.len() == MIB));
    }
}

#[test]
fn a_reset_forgets() {
    let mut encoder = Encoder::new();
    let first = encoder.frame(b"the same bytes").expect("it compresses");
    let second = encoder.frame(b"the same bytes").expect("it compresses");
    assert!(second.len() < first.len(), "it has the frame before");
    encoder.reset();
    assert_eq!(encoder.frame(b"the same bytes"), Ok(first));
}

#[test]
fn another_size_is_refused() {
    for len in [1, 100, 8192, 9000] {
        let frame = noise(len, 5);
        let sent = &sent(std::slice::from_ref(&frame))[0];
        for said in [0, len - 1, len + 1, usize::MAX] {
            let answer = Decoder::new().frame(sent, said);
            assert_eq!(answer, Err(Error::WrongSize), "{len} bytes that say {said}");
        }
    }
    assert_eq!(Decoder::new().frame(&[], 1), Err(Error::WrongSize));
    assert_eq!(Decoder::new().frame(&[], 0), Ok(Vec::new()));
}

#[test]
fn what_is_not_deflate_is_refused() {
    let malformed = Err(Error::Malformed);
    assert_eq!(Decoder::new().frame(&[0xff; 8], 100), malformed);
    // A last block, empty and with fixed codes, and then more.
    assert_eq!(Decoder::new().frame(&[0x03, 0x00, 7], 0), malformed);
    let sent = &sent(&[noise(100, 1)])[0];
    let cut = Decoder::new().frame(&sent[..50], 100);
    assert!(cut.is_err(), "half of it is there");
}
