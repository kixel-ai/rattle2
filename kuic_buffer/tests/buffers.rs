//! Both buffers from safe Rust, next to maps that keep a byte for each offset.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use rattle_kuic_buffer::{Assembler, SendBuffer};

/// Miri runs this about 1,000 times slower.
const ROUNDS: u64 = if cfg!(miri) { 2 } else { 300 };
const STEPS: u64 = if cfg!(miri) { 25 } else { 60 };
const LENGTHS: [u64; 4] = if cfg!(miri) {
    [2, 20, 200, 1200]
} else {
    [2, 20, 1200, 9000]
};
const WINDOW: u64 = 1 << 14;

/// SplitMix64.
struct Random(u64);

impl Random {
    fn below(&mut self, most: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut it = self.0;
        it = (it ^ (it >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        it = (it ^ (it >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (it ^ (it >> 31)) % most
    }

    /// Mostly short, and sometimes longer than a slab.
    fn length(&mut self) -> u64 {
        let most = LENGTHS[self.below(4) as usize];
        self.below(most)
    }

    fn bytes(&mut self, len: u64) -> Vec<u8> {
        (0..len).map(|_| self.below(256) as u8).collect()
    }

    fn range(&mut self, near: u64) -> Range<u64> {
        let start = (near + self.below(4000)).saturating_sub(1000);
        start..start + self.length()
    }
}

/// The bytes are random, so when an offset comes twice this also sees which one stays: the first.
#[test]
fn assembler_is_a_map() {
    for seed in 0..ROUNDS {
        let mut random = Random(seed);
        let mut ours = Assembler::new(WINDOW);
        let mut map = BTreeMap::new();
        let mut read = 0;
        for _ in 0..STEPS {
            match random.below(12) {
                0..=6 => {
                    let range = random.range(read);
                    let offset = range.start + [0, 0, 0, WINDOW - 2000][random.below(4) as usize];
                    let bytes = random.bytes(range.end - range.start);
                    let end = offset + bytes.len() as u64;
                    let fits = bytes.is_empty() || end <= read + WINDOW;
                    assert_eq!(ours.insert(offset, &bytes), fits);
                    for (offset, byte) in (offset..).zip(bytes) {
                        if fits && offset >= read {
                            map.entry(offset).or_insert(byte);
                        }
                    }
                }
                // Single bytes with gaps.
                7 => {
                    for index in 0..random.below(if cfg!(miri) { 60 } else { 3000 }) {
                        assert!(ours.insert(read + 2 * index, &[7]));
                        map.entry(read + 2 * index).or_insert(7);
                    }
                }
                8 => {
                    let mut out = vec![9; random.length() as usize];
                    let count = ours.read_into(&mut out);
                    for byte in &out[..count] {
                        assert_eq!(map.remove(&read), Some(*byte));
                        read += 1;
                    }
                    assert!(out[count..].iter().all(|it| *it == 9));
                    assert!(count == out.len() || !map.contains_key(&read));
                }
                9 => {
                    let max = random.length() as usize;
                    match ours.read(max) {
                        Some(bytes) => {
                            assert!(bytes.len() <= max && (max == 0 || !bytes.is_empty()));
                            for byte in bytes {
                                assert_eq!(map.remove(&read), Some(byte));
                                read += 1;
                            }
                        }
                        None => assert!(!map.contains_key(&read)),
                    }
                }
                10 => {
                    let end = random.range(read).end;
                    ours.truncate(end);
                    map.split_off(&end);
                }
                _ if random.below(4) == 0 => {
                    ours.clear();
                    map.clear();
                }
                _ => {}
            }
            assert_eq!(ours.bytes_read(), read);
            assert_eq!(ours.buffered(), map.len() as u64);
            let end = random.range(read).end;
            assert_eq!(ours.unread_before(end), end.saturating_sub(read));
            assert_eq!(
                ours.is_contiguous_to(end),
                (read..end).all(|it| map.contains_key(&it))
            );
        }
    }
}

#[test]
fn send_buffer_is_a_map() {
    for seed in 0..ROUNDS {
        let mut random = Random(seed);
        let mut ours = SendBuffer::new();
        let mut stream = Vec::new();
        // What was sent and neither came nor was lost, what was lost, and what came.
        let (mut sent, mut lost, mut came) = (0, BTreeSet::new(), BTreeSet::new());
        let mut front = 0;
        for _ in 0..STEPS {
            match random.below(10) {
                0..=2 => {
                    let len = random.length();
                    let bytes = random.bytes(len);
                    assert_eq!(ours.write(&bytes), bytes.len());
                    stream.extend(bytes);
                }
                3..=5 => {
                    let space = 17 + random.length() as usize;
                    let due = !lost.is_empty() || sent < stream.len() as u64;
                    assert_eq!(ours.has_unsent_data(), due);
                    let (range, encode_length) = ours.poll_transmit(space);
                    assert_eq!(due, !range.is_empty());
                    let first = lost.first().copied().unwrap_or(sent);
                    assert_eq!(range.start, first);
                    let len = range.end - range.start;
                    let size = |it: u64| match it {
                        0..0x40 => 1,
                        0x40..0x4000 => 2,
                        _ => 4,
                    };
                    let offset = if range.start == 0 {
                        0
                    } else {
                        size(range.start)
                    };
                    let length = if encode_length { size(len) } else { 0 };
                    assert!(offset + length + len <= space as u64);
                    for offset in range.clone() {
                        assert!(lost.remove(&offset) || offset >= sent);
                    }
                    sent = sent.max(range.end);
                    let bytes: Vec<u8> = ours.get(range.clone()).flatten().copied().collect();
                    assert_eq!(bytes, stream[range.start as usize..range.end as usize]);
                }
                6..=7 => {
                    let range = random.range(front);
                    ours.ack(range.clone());
                    for offset in range.start..range.end.min(sent) {
                        came.insert(offset);
                        lost.remove(&offset);
                    }
                }
                8 => {
                    let range = random.range(front);
                    ours.retransmit(range.clone());
                    lost.extend((range.start..range.end.min(sent)).filter(|it| !came.contains(it)));
                }
                _ if random.below(4) == 0 => {
                    let end = random.range(front).end;
                    ours.truncate(end);
                    stream.truncate(end as usize);
                    sent = sent.min(end);
                    front = front.min(end);
                    came.split_off(&end);
                    lost.split_off(&end);
                }
                _ => {}
            }
            while came.contains(&front) {
                front += 1;
            }
            let offset = stream.len() as u64;
            assert_eq!(
                (ours.acked(), ours.sent(), ours.offset()),
                (front, sent, offset)
            );
            assert_eq!(ours.buffered(), offset - front);
            assert_eq!(ours.is_fully_acked(), front == offset);
            let range = random.range(front);
            let left = range.start.max(front)..range.end.min(offset);
            assert_eq!(ours.unacked(range.clone()), !left.is_empty());
            let again = ours.duplicate(range.clone(), 1200).map(|it| it.0);
            assert_eq!(again.is_some(), !left.is_empty());
            if let Some(again) = again {
                assert!(again.start == left.start && again.end <= left.end);
            }
            let bytes: Vec<u8> = ours.get(front..offset).flatten().copied().collect();
            assert_eq!(bytes, stream[front as usize..]);
        }
    }
}

/// What a page of 1,024 bytes takes: those, a bit for each, and how many there are.
const PAGE: u64 = 1160;

/// A peer picks the frames, and pays for its bytes only: whatever it does, they take the window and an eighth.
#[test]
fn gaps_cost_no_more_than_the_window() {
    let windows: &[u64] = if cfg!(miri) {
        &[1 << 13]
    } else {
        &[1 << 12, 1 << 16, 1 << 20]
    };
    for &window in windows {
        for (len, step) in [
            (1, 2),
            (1, 9),
            (1, 1024),
            (1, 5000),
            (700, 701),
            (4096, 4097),
            (4097, 4098),
        ] {
            // Miri only has time for a few.
            if cfg!(miri) && ![701, 1024].contains(&step) {
                continue;
            }
            // Behind nothing, and behind half a window in order.
            for front in [0, window / 2] {
                for from_back in [false, true] {
                    let mut ours = Assembler::new(window);
                    assert!(ours.insert(0, &vec![1; front as usize]));
                    let mut most = 0;
                    let mut starts: Vec<u64> = (front + 1..window.saturating_sub(len))
                        .step_by(step)
                        .collect();
                    if from_back {
                        starts.reverse();
                    }
                    for &start in &starts {
                        assert!(ours.insert(start, &vec![1; len as usize]));
                        most = most.max(ours.allocated());
                    }
                    assert_eq!(ours.buffered(), front + starts.len() as u64 * len);
                    let slabs = front.next_multiple_of(4096);
                    assert!(
                        most <= slabs + ((window - front) / 1024 + 2) * PAGE,
                        "{most} for {window}, {len} each {step} from {front}"
                    );
                }
            }
        }
    }
}

/// A page goes with its last byte, whichever way that goes.
#[test]
fn pages_are_freed() {
    let pages = if cfg!(miri) { 4 } else { 1000 };
    let end = pages * 1024;
    let mut ours = Assembler::new(end);
    let gaps = |ours: &mut Assembler, from: u64| {
        for page in 0..pages {
            // Nothing is at the front, so none is in a slab.
            assert!(ours.insert(from + page * 1024 + 1, &[1; 1023]));
        }
        assert_eq!(ours.allocated(), pages * PAGE);
    };

    // Each read of one page leaves one page less.
    gaps(&mut ours, 0);
    for page in 0..pages {
        assert!(ours.read(1).is_none());
        assert!(ours.insert(page * 1024, &[1]));
        assert_eq!(ours.read(2000).map(|it| it.len()), Some(1024));
        assert_eq!(ours.allocated(), (pages - page - 1) * PAGE);
    }

    // The one that is cut stays, until its last byte is cut too.
    gaps(&mut ours, end);
    ours.truncate(end + 1024 + 2);
    assert_eq!(ours.allocated(), 2 * PAGE);
    ours.truncate(end + 1024 + 1);
    assert_eq!(ours.allocated(), PAGE);

    gaps(&mut ours, end);
    ours.clear();
    assert_eq!(ours.allocated(), 0);
}

/// Most streams of a connection are idle, so one that has nothing keeps at most one slab.
#[test]
fn idle_streams_free_their_slabs() {
    let bytes = vec![1; 60_000];
    let mut assembler = Assembler::new(1 << 16);
    assert_eq!(assembler.allocated(), 0);
    assert!(assembler.insert(0, &bytes));
    while assembler.read(usize::MAX).is_some() {}
    // It has one, for the next packet.
    assert_eq!(assembler.allocated(), 4096);
    assert!(assembler.insert(60_000, &bytes));
    assembler.truncate(60_000);
    assert_eq!(assembler.allocated(), 4096);
    assembler.clear();
    assert_eq!(assembler.allocated(), 0);

    let mut sender = SendBuffer::new();
    assert_eq!(sender.allocated(), 0);
    sender.write(&bytes);
    while sender.has_unsent_data() {
        sender.poll_transmit(1200);
    }
    sender.ack(0..60_000);
    assert!(sender.allocated() <= 4096, "{}", sender.allocated());
}

/// A busy stream may never be empty, so what the peer has must not wait for that.
#[test]
fn busy_streams_free_their_slabs() {
    let len = if cfg!(miri) { 40_000 } else { 4_000_000 };
    let bytes = vec![1; len as usize];
    let mut sender = SendBuffer::new();
    sender.write(&bytes);
    while sender.has_unsent_data() {
        sender.poll_transmit(1200);
    }
    assert!(sender.allocated() >= len);
    sender.ack(0..len - 100);
    assert_eq!(sender.buffered(), 100);
    // The one with the rest, and one to use again.
    assert!(sender.allocated() <= 2 * 4096, "{}", sender.allocated());

    let mut assembler = Assembler::new(len);
    assert!(assembler.insert(0, &bytes));
    let most = assembler.allocated();
    while assembler.buffered() > 100 {
        let next = assembler.buffered() - 100;
        assert!(assembler.read(next as usize).is_some());
    }
    assert!(
        assembler.allocated() <= most.div_ceil(4),
        "{}",
        assembler.allocated()
    );
}
