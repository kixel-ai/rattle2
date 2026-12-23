//! What `rattle/moq_track/src/script.rt` does, with moq-net's own cache. `../fetch.sh` makes this a module of
//! `model/track.rs`, whose private parts it reads.

use std::sync::Arc;
use std::task::Poll;
use std::time::Duration;

use super::super::{Timestamp, broadcast, cache, frame::Frame, group};
use super::{Info, Producer};

const NAMED: u64 = 12;

/// What a group, a remembered eviction, a frame's slot and a segment of slots cost.
pub fn costs() -> [u64; 4] {
    let [slot, segment] = group::slot_costs();
    [
        cache::ENTRY_OVERHEAD,
        super::miss::LOST_OVERHEAD,
        slot,
        segment,
    ]
}

fn size(track: &Producer, key: u64) -> u64 {
    let state = track.state.read();
    match state.data.lookup.get(&key) {
        Some(slot) if !slot.is_aborted() => slot.cache_size(),
        _ => 0,
    }
}

fn write(group: &mut group::Producer, size: u64) {
    let time = Timestamp::from_millis(group.start).unwrap();
    group
        .write_frame(Frame::new(time, bytes::Bytes::from(vec![0; size as usize])))
        .unwrap();
}

fn read(track: &Producer, key: u64) -> u64 {
    if size(track, key) == 0 {
        return 12;
    }
    // A peek doesn't count as a use, and this does.
    let mut fetch = track.consume().fetch_group(key, None);
    let Poll::Ready(Ok(mut group)) = kio::Task::poll(&mut *fetch, &kio::Waiter::noop()) else {
        return 13;
    };
    let mut count = 0;
    while count < 200 {
        match group.poll_read_frame(&kio::Waiter::noop()) {
            Poll::Ready(Ok(Some(_))) => count += 1,
            _ => break,
        }
    }
    100 + count
}

pub fn trace(bytes: &[u8]) -> Vec<u8> {
    let at = |index: usize| bytes.get(index).map_or(0, |it| u64::from(*it));
    let mut words = Vec::new();
    let mut tell = |word: u64| words.extend_from_slice(&word.to_le_bytes());
    let shape = at(0);
    // Ten ticks of 100 ms, less what the host's clock adds to the time that a script gives.
    let floor = if shape % 2 == 0 { 0 } else { 950 };
    let pool = cache::Pool::new(
        cache::Config::default()
            .with_capacity(at(1) * 256)
            .with_expiry(cache::DEFAULT_EXPIRY)
            .with_pins(if shape / 2 % 2 == 0 { None } else { Some(9000) })
            .with_floor(Duration::from_millis(floor)),
    );
    let limit = (shape / 4 % 2 == 0).then_some(6000 + shape / 8 * 1000);
    let session = |limit| {
        Arc::new(broadcast::Info {
            pool: pool.clone(),
            edges: cache::Edges::new(limit),
            ..Default::default()
        })
    };
    let (local, other) = (session(limit), session(None));
    // Not from the host's clock, which would move by itself.
    pool.step(Duration::ZERO);
    let mut tracks: Vec<_> = (0..3u8)
        .map(|index| {
            let of = if index < 2 { &local } else { &other };
            let info = Info::timed().with_priority(i8::try_from(index).unwrap());
            (
                Producer::new(of.clone(), format!("{index}"), info),
                None,
                0u64,
            )
        })
        .collect();
    let mut pins = Vec::new();
    let mut step = 2;
    while step < bytes.len() {
        let (op, more) = (at(step), at(step + 1));
        step += 2;
        let (track, open, next) = &mut tracks[(op / 16 % 3) as usize];
        let answer = match op % 16 {
            0..=5 => {
                if let Some(open) = open.take() {
                    group::Producer::finish(open).ok();
                }
                let mut group = track.append_next().unwrap();
                write(&mut group, more * 16);
                match op % 16 > 3 {
                    true => *open = Some(group),
                    false => drop(group.finish()),
                }
                *next += 1;
                1
            }
            6..=8 => match open {
                Some(group) => {
                    write(group, more * 16);
                    2
                }
                None => 3,
            },
            9 => match open.take() {
                Some(group) => u64::from(group.finish().is_ok()) + 3,
                None => 5,
            },
            10 => read(track, next.saturating_sub(more % NAMED + 1)),
            11 => {
                let first = next.saturating_sub(more % NAMED + 1);
                match track.consume().pin(first..=first + more / 64) {
                    Some(pin) => {
                        pins.push(pin);
                        6
                    }
                    None => 7,
                }
            }
            12 => {
                if !pins.is_empty() {
                    drop(pins.swap_remove(more as usize % pins.len()));
                }
                8
            }
            13 => {
                let ticks = more % 16 * if more > 240 { 40 } else { 1 };
                pool.step(Duration::from_millis(ticks * 100));
                9
            }
            14 => {
                pool.resize(more * 256);
                10
            }
            _ => {
                pool.sweep();
                11
            }
        };
        let raw = pool.raw_counters();
        tell(op * 256 + more);
        tell(answer);
        tell(raw.used);
        tell(raw.pinned.unsigned_abs());
        tell(raw.pins.unsigned_abs());
        tell(raw.floating.unsigned_abs());
        tell(local.edges.used());
        tell(pool.average().unwrap_or(0));
        for (track, _, next) in &tracks {
            for back in 0..NAMED.min(*next) {
                tell(size(track, next - 1 - back));
            }
        }
    }
    words
}
