//! Compares our codec with zlib-rs, behind `flate2` as in moq-net: each reads what the other sends, and both answer
//! the same to frames that were changed on the way.
//!
//! They differ in one thing on purpose. A frame that stops inside a block is refused by ours, and zlib-rs takes it. No
//! writer that flushes sends one.

use flate::{Decoder, Encoder, Refused};
use flate2::{Compress, Compression, Decompress, FlushCompress, FlushDecompress, Status};
use rand::{Rng, RngExt, SeedableRng};
use rand_pcg::Pcg64Mcg;

/// What a sync flush ends in. It isn't sent.
const TAIL: [u8; 4] = [0, 0, 255, 255];

/// What a segment has at most.
const SEGMENT: usize = 1 << 20;

/// A group's frames as zlib-rs sends them.
pub fn deflated(level: u32, frames: &[Vec<u8>]) -> Vec<Vec<u8>> {
    let mut codec = Compress::new(Compression::new(level), false);
    let one = |frame: &Vec<u8>| {
        if frame.is_empty() {
            return Vec::new();
        }
        let (read, wrote) = (codec.total_in(), codec.total_out());
        let mut out = vec![0; frame.len() + frame.len() / 8 + 64];
        codec
            .compress(frame, &mut out, FlushCompress::Sync)
            .expect("it compresses");
        assert_eq!(codec.total_in() - read, frame.len() as u64);
        out.truncate((codec.total_out() - wrote) as usize);
        assert!(out.ends_with(&TAIL));
        out.truncate(out.len() - TAIL.len());
        out
    };
    frames.iter().map(one).collect()
}

/// zlib-rs as a reader.
pub struct Theirs(Decompress);

impl Default for Theirs {
    fn default() -> Self {
        Self(Decompress::new(false))
    }
}

impl Theirs {
    /// Everything that `input` gives, if that is no more than `size` bytes.
    fn feed(&mut self, input: &[u8], size: usize) -> Result<Vec<u8>, Refused> {
        let mut out = vec![0; size + 1];
        let (mut read, mut wrote) = (0, 0);
        loop {
            let before = (self.0.total_in(), self.0.total_out());
            let status =
                self.0
                    .decompress(&input[read..], &mut out[wrote..], FlushDecompress::Sync);
            let did = (
                (self.0.total_in() - before.0) as usize,
                (self.0.total_out() - before.1) as usize,
            );
            (read, wrote) = (read + did.0, wrote + did.1);
            match status {
                Err(_) | Ok(Status::StreamEnd) => return Err(Refused::Malformed),
                _ if wrote > size => return Err(Refused::WrongSize),
                _ if did == (0, 0) => break,
                _ => {}
            }
        }
        out.truncate(wrote);
        if read == input.len() {
            Ok(out)
        } else {
            Err(Refused::Malformed)
        }
    }

    /// Whether the next bits start a block: then a stored one gives what it says. The padding after its first three bits is
    /// all ones, as a block's end is often a code of ones and a last zero, which the tail and a zero more would make up.
    fn is_between_blocks(&mut self) -> bool {
        self.feed(b"\xf8\x05\x00\xfa\xffhello", 64)
            .is_ok_and(|it| it == b"hello")
    }

    /// For another group.
    pub fn reset(&mut self) {
        self.0.reset(false);
    }

    /// The next frame, as our decoder gives it.
    pub fn frame(&mut self, sent: &[u8], size: usize) -> Result<Vec<u8>, Refused> {
        let out = if sent.is_empty() {
            Vec::new()
        } else {
            self.feed(&[sent, &TAIL].concat(), size)?
        };
        if out.len() == size {
            Ok(out)
        } else {
            Err(Refused::WrongSize)
        }
    }
}

/// Our decoder's answer in one piece.
pub fn read(ours: &mut Decoder, sent: &[u8], size: usize) -> Result<Vec<u8>, Refused> {
    let mut segments = ours.frame(sent, size)?;
    let mut all = Vec::new();
    while let Some(it) = segments.next() {
        assert!(all.len() % SEGMENT == 0, "each is full but the last");
        assert!(!it.is_empty() && it.len() <= SEGMENT);
        all.extend(it);
    }
    Ok(all)
}

const WORDS: [&[u8]; 12] = [
    b"{\"seq\":",
    b",\"name\":\"",
    b"\"}",
    b"video/",
    b"audio",
    b"1920",
    b"true,",
    b"null",
    b"0.25",
    b"\n",
    b"  ",
    b"timestamp",
];

/// Bytes that compress a little, a lot, not at all, or only after the frames before them.
fn frame(random: &mut Pcg64Mcg, before: &[Vec<u8>]) -> Vec<u8> {
    let most = [0, 1, 8, 100, 1000, 5000, 40_000, 100_000]
        [random.random_range(0..64_usize).trailing_ones() as usize + 1];
    let len = random.random_range(0..=most);
    let mut frame = Vec::with_capacity(len);
    while frame.len() < len {
        let run = random.random_range(1..=len.min(5000));
        match random.random_range(0..6) {
            0 => frame.extend((0..run).map(|_| random.random::<u8>())),
            1 => frame.extend((0..run).map(|_| random.random_range(0..4))),
            2 => frame.resize(frame.len() + run, random.random()),
            3 => {
                (0..run / 5).for_each(|_| frame.extend(WORDS[random.random_range(0..WORDS.len())]))
            }
            4 if !frame.is_empty() => {
                // Also from far back in the same frame.
                let from = random.random_range(0..frame.len());
                frame.extend_from_within(from..(from + run).min(frame.len()));
            }
            _ => {
                if let Some(it) = before.get(random.random_range(0..before.len().max(1))) {
                    frame.extend(&it[random.random_range(0..=it.len())..]);
                }
                frame.push(random.random());
            }
        }
    }
    frame.truncate(len);
    if let (true, Some(it)) = (random.random_range(0..3) == 0, before.last()) {
        // The last one with a few changes, as most of moq's are.
        frame.clone_from(it);
        for _ in 0..random.random_range(0..4) {
            if !frame.is_empty() {
                let at = random.random_range(0..frame.len());
                frame[at] = random.random();
            }
        }
    }
    frame
}

/// Changes, drops or adds a few bytes or bits.
fn hurt(random: &mut Pcg64Mcg, sent: &mut Vec<u8>) {
    for _ in 0..random.random_range(1..4) {
        let at = random.random_range(0..=sent.len());
        match random.random_range(0..6) {
            0 => sent.truncate(at),
            1 => sent.insert(at, random.random()),
            2 => sent.extend((0..random.random_range(0..9)).map(|_| random.random::<u8>())),
            3 if at < sent.len() => drop(sent.remove(at)),
            4 if at < sent.len() => sent[at] = random.random(),
            _ if at < sent.len() => sent[at] ^= 1 << random.random_range(0..8),
            _ => {}
        }
    }
}

/// What became of the groups.
#[derive(Default, Debug)]
pub struct Seen {
    pub frames: u64,
    /// Refused by both.
    pub refused: u64,
    /// Refused by both, which don't agree on why. A frame can be wrong in two ways, and Rattle proved that ours is one of them.
    pub other_reason: u64,
    /// Stops inside a block, and is refused only by ours.
    pub inside: u64,
}

impl std::ops::AddAssign for Seen {
    fn add_assign(&mut self, it: Self) {
        self.frames += it.frames;
        self.refused += it.refused;
        self.other_reason += it.other_reason;
        self.inside += it.inside;
    }
}

/// Reads a group with both until a frame is refused.
pub fn answers(
    ours: &mut Decoder,
    theirs: &mut Theirs,
    group: &[(Vec<u8>, usize)],
    seen: &mut Seen,
) {
    ours.reset();
    theirs.reset();
    for (at, (sent, size)) in group.iter().enumerate() {
        seen.frames += 1;
        let which = || {
            format!(
                "frame {at} of {} bytes, as {size}, starts {:?} and ends {:?}",
                sent.len(),
                &sent[..sent.len().min(40)],
                &sent[sent.len().saturating_sub(40)..]
            )
        };
        match (read(ours, sent, *size), theirs.frame(sent, *size)) {
            (Ok(ours), Ok(theirs)) => assert!(ours == theirs, "another frame: {}", which()),
            (Err(ours), Err(theirs)) => {
                seen.refused += 1;
                seen.other_reason += u64::from(ours != theirs);
                return;
            }
            (Err(why), Ok(_)) => {
                assert!(
                    why == Refused::Malformed && !theirs.is_between_blocks(),
                    "only we refuse {}",
                    which()
                );
                seen.inside += 1;
                return;
            }
            (Ok(_), Err(why)) => panic!("only they refuse, as {why:?}, {}", which()),
        }
    }
}

/// Sends a group both ways, and gives what each sent.
pub fn both_ways(
    writer: &mut Encoder,
    reader: &mut Decoder,
    theirs: &mut Theirs,
    level: u32,
    frames: &[Vec<u8>],
) -> [Vec<Vec<u8>>; 2] {
    writer.reset();
    let sent: Vec<_> = frames.iter().map(|it| writer.frame(it)).collect();
    for (frame, sent) in frames.iter().zip(&sent) {
        let n = frame.len();
        // moq's `flate::bound`, which a receiver holds a sender to.
        assert!(
            sent.len()
                <= if n == 0 {
                    0
                } else {
                    n + (n >> 3) + (n >> 8) + (n >> 9) + 13
                }
        );
    }
    let other = deflated(level, frames);
    for sent in [&sent, &other] {
        reader.reset();
        theirs.reset();
        for (frame, sent) in frames.iter().zip(sent) {
            assert!(
                read(reader, sent, frame.len()).as_ref() == Ok(frame),
                "we read {} bytes wrongly, at level {level}",
                sent.len()
            );
            assert!(
                theirs.frame(sent, frame.len()).as_ref() == Ok(frame),
                "they read {} bytes wrongly, at level {level}",
                sent.len()
            );
        }
    }
    [sent, other]
}

/// Compares on this many random groups.
pub fn explore(count: u64, seed: u64) -> Seen {
    let mut random = Pcg64Mcg::seed_from_u64(seed);
    let (mut writer, mut reader, mut theirs, mut seen) = (
        Encoder::new(),
        Decoder::new(),
        Theirs::default(),
        Seen::default(),
    );
    // Far larger than a window, and then a copy of its end.
    let mut large = Vec::new();
    while large.len() < 3 << 20 {
        large.extend(frame(&mut random, &[]));
    }
    let end = large[large.len() - 30_000..].to_vec();
    both_ways(&mut writer, &mut reader, &mut theirs, 6, &[large, end]);
    for _ in 0..count {
        let mut frames = Vec::new();
        for _ in 0..random.random_range(1..8) {
            frames.push(frame(&mut random, &frames));
        }
        let level = random.random_range(0..10);
        for sent in both_ways(&mut writer, &mut reader, &mut theirs, level, &frames) {
            for _ in 0..4 {
                let mut group: Vec<_> = sent
                    .iter()
                    .cloned()
                    .zip(frames.iter().map(Vec::len))
                    .collect();
                let at = random.random_range(0..group.len());
                let (sent, size) = &mut group[at];
                match random.random_range(0..8) {
                    0 => *size = (*size + random.random_range(0..5)).saturating_sub(2),
                    1 => *size = random.random_range(0..100_000),
                    2 => {
                        hurt(&mut random, sent);
                        *size = random.random_range(0..=2 * *size);
                    }
                    _ => {
                        hurt(&mut random, sent);
                        // Its real size, so that it is read to the end more often.
                        let mut probe = Theirs::default();
                        for (sent, size) in &group[..at] {
                            probe.frame(sent, *size).expect("it wasn't changed");
                        }
                        let input = [&group[at].0[..], &TAIL].concat();
                        group[at].1 = probe
                            .feed(&input, 1 << 20)
                            .map_or(group[at].1, |it| it.len());
                    }
                }
                answers(&mut reader, &mut theirs, &group, &mut seen);
            }
        }
        // Bytes that no writer sent.
        let mut noise = vec![0; random.random_range(0..40)];
        random.fill_bytes(&mut noise);
        if let Some(it) = noise.first_mut() {
            *it &= !1;
        }
        let size = Theirs::default()
            .feed(&[&noise[..], &TAIL].concat(), 1 << 20)
            .map_or(3, |it| it.len());
        answers(&mut reader, &mut theirs, &[(noise, size)], &mut seen);
    }
    seen
}
