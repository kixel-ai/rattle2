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

/// What each frame of a group gives, up to the first that is refused.
fn answers(decoder: &mut Decoder, group: &[(Bytes, usize)]) -> Vec<Result<Vec<u8>, Error>> {
    let mut all = Vec::new();
    for (sent, size) in group {
        all.push(decoder.frame(sent, *size).map(|it| it.concat()));
        if all.last().is_some_and(Result::is_err) {
            break;
        }
    }
    all
}

#[test]
fn a_reset_decoder_reads_as_a_new_one() {
    // Frames that copy from the ones before, with the fixed codes, with their own, and stored, and one far longer.
    let group = |frames: &[Vec<u8>]| -> Vec<(Bytes, usize)> {
        let sizes = frames.iter().map(Vec::len);
        sent(frames).into_iter().zip(sizes).collect()
    };
    let words: Vec<u8> = noise(6000, 3).iter().map(|it| it % 23).collect();
    let mut groups = vec![
        group(&[b"the same bytes".to_vec(), b"the same bytes".to_vec()]),
        group(&[
            words.clone(),
            words[1000..3000].to_vec(),
            Vec::new(),
            noise(300, 4),
        ]),
        group(&[noise(if cfg!(miri) { 9000 } else { 200_000 }, 6)]),
    ];
    // Without its first frame, the second copies from what isn't there.
    groups.push(groups[0][1..].to_vec());
    groups.push(vec![
        groups[0][0].clone(),
        (Bytes::from_static(&[0xff; 8]), 100),
    ]);
    groups.push(vec![(groups[0][0].0.clone(), 15)]);
    let new: Vec<_> = groups
        .iter()
        .map(|it| answers(&mut Decoder::new(), it))
        .collect();
    assert_eq!(new[3], [Err(Error::Malformed)]);
    assert_eq!(new[4][1], Err(Error::Malformed));
    assert_eq!(new[5], [Err(Error::WrongSize)]);

    for before in &groups {
        // After each part of the group, so in the middle too, and once it has all or was refused.
        for some in 0..=before.len() {
            for (group, new) in groups.iter().zip(&new) {
                let mut decoder = Decoder::new();
                answers(&mut decoder, &before[..some]);
                decoder.reset();
                assert_eq!(answers(&mut decoder, group), *new);
            }
        }
    }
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
