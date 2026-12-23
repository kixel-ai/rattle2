//! Compares `rattle-model`'s DEFLATE codec with moq-net's: what they send, what they read back, and what they refuse.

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

fn read(frames: &[(Vec<u8>, usize)]) -> Vec<Result<Vec<u8>, &'static str>> {
    let mut decoder = Decoder::new();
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

/// On this many groups.
pub fn fuzz(count: u64) {
    let threads = 8;
    let refused: u64 = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|seed| scope.spawn(move || explore(count / threads, seed)))
            .collect();
        running
            .into_iter()
            .map(|it| it.join().expect("the same"))
            .sum()
    });
    println!(
        "flate: the same answers to {count} groups, of which {refused} have a frame that is refused"
    );
}

fn explore(count: u64, seed: u64) -> u64 {
    let mut random = Pcg64Mcg::seed_from_u64(seed);
    let mut refused = 0;
    for index in 0..count {
        let mut frames: Vec<_> = (0..random.random_range(1..5))
            .map(|_| frame(&mut random))
            .collect();
        if index == 0 {
            // More than one segment.
            frames.push(vec![3; (1 << 20) + 5]);
        }
        let mut encoder = Encoder::new();
        let sent: Vec<Vec<u8>> = (frames.iter())
            .map(|it| encoder.frame(it).expect("it compresses").to_vec())
            .collect();
        assert_eq!(sent, moq_net::open::deflated(&frames), "{frames:?}");
        for (frame, sent) in frames.iter().zip(&sent) {
            assert!(sent.len() as u64 <= bound(frame.len() as u64));
        }
        let mut frames: Vec<_> = (sent.into_iter())
            .zip(frames.iter().map(Vec::len))
            .collect();
        for (sent, size) in &mut frames {
            match random.random_range(0..16) {
                0 => mutate(&mut random, sent),
                1 => *size = (*size + random.random_range(0..5)).saturating_sub(2),
                2 => *size = random.random_range(0..100_000),
                _ => {}
            }
        }
        let port = read(&frames);
        assert_eq!(port, moq_net::open::inflated(&frames), "{frames:?}");
        refused += u64::from(port.last().is_some_and(Result::is_err));
    }
    refused
}
