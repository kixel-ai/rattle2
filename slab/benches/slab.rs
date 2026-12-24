//! The slabs beside what moq's frames do today, for `just rs-bench slab`.
//!
//! `moq/segment.rs` and `moq/safe.rs` are moq's own files, unchanged: its frame storage with `unsafe`, and without. moq
//! also takes a mutex around each of their calls, which isn't counted here.

#[path = "moq/mod.rs"]
mod moq;

use bytes::Bytes;
use rattle_slab::{Cache, SliceRef, StreamSlab, TrackId};
use std::hint::black_box;
use swole::bench;

const SLAB: u32 = 64 * 1024;

/// A received chunk.
const CHUNK: usize = 1200;

/// What a reader does with the bytes: it hands them on, and here only looks at both ends.
fn read(bytes: &[u8]) -> usize {
    let bytes = black_box(bytes);
    bytes.len()
        + bytes.first().map_or(0, |it| *it as usize)
        + bytes.last().map_or(0, |it| *it as usize)
}

// ---- Small frames that come whole, out of a larger buffer

const SMALL: [usize; 2] = [160, 1200];
const FRAMES: usize = 32;

struct Slabs {
    store: StreamSlab,
    input: Vec<u8>,
    held: Vec<SliceRef>,
    each: usize,
}

/// A cache that runs has its slabs already, and moq's allocator its blocks.
fn slabs(input: Vec<u8>, each: usize) -> Slabs {
    let mut store = StreamSlab::new(SLAB, 64);
    let first = store.append(&[0]).expect("room");
    let small = store.append_whole(&[0]).expect("room");
    store.release(first);
    store.release(small);
    Slabs {
        store,
        input,
        held: Vec::with_capacity(256),
        each,
    }
}

struct Moq {
    input: Vec<u8>,
    held: Vec<Bytes>,
    each: usize,
}

fn moq_bytes(input: Vec<u8>, each: usize) -> Moq {
    Moq {
        input,
        held: Vec::with_capacity(256),
        each,
    }
}

fn small_bytes(size: usize) -> Moq {
    moq_bytes(vec![7; size * FRAMES], size)
}

fn small_slabs(size: usize) -> Slabs {
    slabs(vec![7; size * FRAMES], size)
}

/// moq copies each into an allocation of its own (`COPY_WHOLE`), with or without `unsafe`.
#[bench(args = SMALL, setup = small_bytes)]
fn small_moq(it: &mut Moq) -> usize {
    for frame in it.input.chunks_exact(it.each) {
        it.held.push(Bytes::copy_from_slice(frame));
    }
    it.held.drain(..).map(|it| read(&it)).sum()
}

#[bench(args = SMALL, setup = small_slabs)]
fn small_slab(it: &mut Slabs) -> usize {
    for frame in it.input.chunks_exact(it.each) {
        it.held.push(it.store.append_whole(frame).expect("room"));
    }
    let mut sum = 0;
    for piece in it.held.drain(..) {
        sum += read(it.store.get(&piece).expect("ours"));
        it.store.release(piece);
    }
    sum
}

// ---- A frame that arrives in chunks, while each reader takes every chunk as it comes

const READERS: [usize; 3] = [1, 8, 64];
/// A bit less than a slab.
const FRAME: usize = CHUNK * 50;

fn stream_bytes(readers: usize) -> Moq {
    moq_bytes(vec![7; FRAME], readers)
}

fn stream_slabs(readers: usize) -> Slabs {
    slabs(vec![7; FRAME], readers)
}

/// Each reader's `Bytes` lives until the next chunk, as one that waits to be sent does.
fn stream<F: moq::Frame>(it: &mut Moq) -> usize {
    let mut open = F::new(FRAME);
    let mut at = 0;
    let mut sum = 0;
    for chunk in it.input.as_chunks::<CHUNK>().0 {
        open.append(at, chunk, FRAME);
        let end = at + chunk.len();
        for _ in 0..it.each {
            it.held.push(open.slice(at..end, end));
        }
        sum += it.held.drain(..).map(|it| read(&it)).sum::<usize>();
        at = end;
    }
    sum + read(&open.seal(FRAME))
}

#[bench(args = READERS, setup = stream_bytes)]
fn stream_moq_unsafe(it: &mut Moq) -> usize {
    stream::<moq::Unsafe>(it)
}

#[bench(args = READERS, setup = stream_bytes)]
fn stream_moq_safe(it: &mut Moq) -> usize {
    stream::<moq::Safe>(it)
}

#[bench(args = READERS, setup = stream_slabs)]
fn stream_slab(it: &mut Slabs) -> usize {
    let mut frame: Option<SliceRef> = None;
    let mut at = 0;
    let mut sum = 0;
    for chunk in it.input.as_chunks::<CHUNK>().0 {
        let frame = match &mut frame {
            None => frame.insert(it.store.append(chunk).expect("room")),
            Some(frame) => {
                assert_eq!(it.store.extend(frame, chunk) as usize, CHUNK);
                frame
            }
        };
        for _ in 0..it.each {
            it.held
                .push(it.store.slice(frame, at, CHUNK as u32).expect("published"));
        }
        for piece in it.held.drain(..) {
            sum += read(it.store.get(&piece).expect("ours"));
            it.store.release(piece);
        }
        at += CHUNK as u32;
    }
    let frame = frame.expect("a chunk");
    sum += read(it.store.get(&frame).expect("ours"));
    it.store.release(frame);
    sum
}

fn main() {
    swole::main();
}

// ---- A cache that is full, so each write has to evict

/// Of each frame in a cache of 16 MiB, in groups of 50.
const CACHED: [usize; 2] = [160, 1200];
const CACHE: u32 = 16 << 20;

struct Full {
    cache: Cache,
    track: TrackId,
    frame: Vec<u8>,
}

impl Full {
    fn new(size: usize, slabs: u32, capacity: u32) -> Full {
        let mut cache = Cache::new(SLAB, slabs, u64::from(capacity));
        let track = cache.open().expect("a track");
        let mut full = Full {
            cache,
            track,
            frame: vec![7; size],
        };
        for _ in 0..2 * CACHE as usize / (50 * size) {
            full.group();
        }
        full
    }

    fn group(&mut self) {
        let group = self.cache.begin(self.track).expect("a group");
        for _ in 0..50 {
            assert!(self.cache.push(group, &self.frame));
        }
    }
}

fn much_room(size: usize) -> Full {
    Full::new(size, 2 * CACHE / SLAB, CACHE)
}

fn few_slabs(size: usize) -> Full {
    Full::new(size, CACHE / SLAB, 4 * CACHE)
}

/// As many bytes as one slab has.
fn fill(it: &mut Full) -> u64 {
    for _ in 0..SLAB as usize / (50 * it.frame.len()) + 1 {
        it.group();
    }
    it.cache.used()
}

/// The capacity is what binds, as it should be.
#[bench(args = CACHED, setup = much_room)]
fn full_of_bytes(it: &mut Full) -> u64 {
    fill(it)
}

/// The slabs run out first, so for each one the cache looks at all groups.
#[bench(args = CACHED, setup = few_slabs)]
fn full_of_slabs(it: &mut Full) -> u64 {
    fill(it)
}
