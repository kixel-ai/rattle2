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
    // Each is made by hand. They reach one byte before the first, and as far as a distance goes.
    for sent in [
        &[0x4a, 4, 0x42, 0, 0][..],
        &[2, 2, 0, 0],
        &[2, 0xde, 0xff, 0xf, 0],
    ] {
        assert_eq!(Decoder::new().frame(sent, 4), malformed);
    }
    let near = Decoder::new().frame(&[0x4a, 4, 2, 0, 0], 4);
    assert_eq!(near, Ok(vec![Bytes::from("aaaa")]));
}

#[test]
fn a_frame_cut_short_is_refused() {
    for frame in [
        b"abc".repeat(100),
        b"moq".to_vec(),
        b"{\"seq\":17}".to_vec(),
    ] {
        let sent = &sent(std::slice::from_ref(&frame))[0];
        for end in 0..sent.len() {
            let cut = Decoder::new().frame(&sent[..end], frame.len());
            assert!(cut.is_err(), "{end} bytes of {}", sent.len());
        }
    }
    // It gives all that it says, but stops before its block does. zlib-rs takes it.
    let sent = [0x4a, 4, 2, 0, 0];
    assert_eq!(Decoder::new().frame(&sent[..3], 4), Err(Error::Malformed));
}

/// DEFLATE has no checksum, and both sides know the four bytes that every frame ends in, so those aren't sent. A stored
/// block that lacks exactly its last four gets them instead, and zlib-rs reads the same.
#[test]
fn one_cut_is_another_frame() {
    let frame = noise(100, 1);
    let sent = &sent(std::slice::from_ref(&frame))[0];
    for end in 0..sent.len() {
        let cut = Decoder::new().frame(&sent[..end], 100);
        if end == 5 + 96 {
            let other = [&frame[..96], &[0, 0, 0xff, 0xff]].concat();
            assert_eq!(cut, Ok(vec![other.into()]));
        } else {
            assert!(cut.is_err(), "{end} bytes of {}", sent.len());
        }
    }
}

#[test]
fn both_can_move_to_another_thread() {
    fn is_send_and_sync<T: Send + Sync>() {}
    is_send_and_sync::<Encoder>();
    is_send_and_sync::<Decoder>();
}
