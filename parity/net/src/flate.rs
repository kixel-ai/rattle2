//! Compares `rattle-model`'s DEFLATE codec with moq-net's: each reads what the other sends, and both answer the same to
//! frames that were changed on the way.
//!
//! They differ in one thing on purpose. A frame that stops inside a block is refused by ours, and moq-net takes it. No
//! writer that flushes sends one.

use rand::{Rng, RngExt, SeedableRng};
use rand_pcg::Pcg64Mcg;
use rattle_model::{Decoder, Encoder, Error, bound};

use crate::codec::mutate;

/// Bytes that compress a little, a lot or not at all.
fn frame(random: &mut Pcg64Mcg) -> Vec<u8> {
    let most = [0, 2, 100, 10_000, 40_000][random.random_range(0..5)];
    let mut frame = vec![0; random.random_range(0..=most)];
    match random.random_range(0..3) {
        0 => random.fill_bytes(&mut frame),
        1 => frame
            .iter_mut()
            .for_each(|it| *it = random.random_range(0..4)),
        _ => {}
    }
    frame
}

/// With a decoder that read other groups before, of which the last may have been refused.
fn read(decoder: &mut Decoder, frames: &[(Vec<u8>, usize)]) -> Vec<Result<Vec<u8>, &'static str>> {
    decoder.reset();
    let mut all = Vec::new();
    for (frame, size) in frames {
        let result = match decoder.frame(frame, *size) {
            Ok(segments) => Ok(segments.concat()),
            Err(Error::WrongSize) => Err("wrong size"),
            Err(_) => Err("malformed"),
        };
        let failed = result.is_err();
        all.push(result);
        if failed {
            break;
        }
    }
    all
}

/// Whether the last of these frames, which moq-net takes, stops inside a block. The next one would start with a block
/// otherwise, so a stored one gives what it says. The padding after its first three bits is all ones, as a block's end is
/// often a code of ones and a last zero.
fn stops_inside(frames: &[(Vec<u8>, usize)]) -> bool {
    let hello = (b"\xf8\x05\x00\xfa\xffhello".to_vec(), 5);
    let all = moq_net::open::inflated(&[frames, &[hello]].concat());
    all.last() != Some(&Ok(b"hello".to_vec()))
}

/// What became of the groups.
#[derive(Default)]
struct Seen {
    /// Have a frame that both refuse.
    refused: u64,
    /// Have one that stops inside a block, which only ours refuses.
    inside: u64,
}

/// On this many groups.
pub fn fuzz(count: u64) {
    let threads = 8;
    let (refused, inside) = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|seed| scope.spawn(move || explore(count / threads, seed)))
            .collect();
        (running.into_iter())
            .map(|it| it.join().expect("the same"))
            .fold((0, 0), |sum, it| (sum.0 + it.refused, sum.1 + it.inside))
    });
    println!(
        "flate: the same answers to {count} groups, of which {refused} have a frame that is refused, but for {inside} \
         that stop inside a block"
    );
}

fn explore(count: u64, seed: u64) -> Seen {
    let mut random = Pcg64Mcg::seed_from_u64(seed);
    let mut seen = Seen::default();
    let mut decoder = Decoder::new();
    for index in 0..count {
        let mut frames: Vec<_> = (0..random.random_range(1..5))
            .map(|_| frame(&mut random))
            .collect();
        if index == 0 {
            // More than one segment.
            frames.push(vec![3; (1 << 20) + 5]);
        }
        let mut encoder = Encoder::new();
        let ours: Vec<Vec<u8>> = (frames.iter())
            .map(|it| encoder.frame(it).expect("it compresses").to_vec())
            .collect();
        for sent in [ours, moq_net::open::deflated(&frames)] {
            for (frame, sent) in frames.iter().zip(&sent) {
                assert!(sent.len() as u64 <= bound(frame.len() as u64));
            }
            let mut group: Vec<_> = (sent.into_iter())
                .zip(frames.iter().map(Vec::len))
                .collect();
            let whole: Vec<_> = frames.iter().cloned().map(Ok).collect();
            assert_eq!(read(&mut decoder, &group), whole, "we read {group:?}");
            assert_eq!(moq_net::open::inflated(&group), whole, "it reads {group:?}");
            for (sent, size) in &mut group {
                match random.random_range(0..16) {
                    0 => mutate(&mut random, sent),
                    1 => *size = (*size + random.random_range(0..5)).saturating_sub(2),
                    2 => *size = random.random_range(0..100_000),
                    _ => {}
                }
            }
            answers(&mut decoder, &group, &mut seen);
        }
    }
    seen
}

/// Both read a group that may be wrong.
fn answers(decoder: &mut Decoder, group: &[(Vec<u8>, usize)], seen: &mut Seen) {
    let (ours, theirs) = (read(decoder, group), moq_net::open::inflated(group));
    let same = (ours.iter().zip(&theirs)).take_while(|(ours, theirs)| ours == theirs);
    let at = same.count();
    match (ours.get(at), theirs.get(at)) {
        (None, None) => seen.refused += u64::from(ours.last().is_some_and(Result::is_err)),
        // It can be wrong in two ways.
        (Some(Err(_)), Some(Err(_))) => seen.refused += 1,
        (Some(Err("malformed")), Some(Ok(_))) if stops_inside(&group[..=at]) => seen.inside += 1,
        (ours, theirs) => panic!("frame {at}: we say {ours:?}, and it says {theirs:?}: {group:?}"),
    }
}
