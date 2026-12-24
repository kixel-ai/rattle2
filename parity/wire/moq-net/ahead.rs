//! What `rattle/moq_track/src/ahead.rt` does, with moq-net's own track: writers that stop while they are a window ahead of their
//! group's fastest reader, and readers that come to a group late, or never. `../fetch.sh` makes this a module of
//! `model/track.rs`.

use std::sync::Arc;
use std::task::Poll;
use std::time::Duration;

use super::super::subscription::{Range, Start, Subscription};
use super::super::{Timescale, Timestamp, broadcast, cache, frame::Frame, group};
use super::{Info, Item, Ordered, Producer};

const HEAD: usize = 4;
const READERS: u64 = 3;
const UNIT: u64 = 1 << 19;
const BATCH: u64 = 8;

struct Writer {
    key: u64,
    group: group::Producer,
}

struct Reader {
    groups: Ordered,
    now: Option<group::Consumer>,
}

/// All groups up to the last one, if there is one.
fn until(end: Option<u64>) -> Subscription {
    Subscription::default().with_ranges([Range {
        start: Start::Live {
            min: None,
            max: Some(Duration::from_secs(1000)),
        },
        end,
        ..Default::default()
    }])
}

/// A reader finds a group, or takes as many frames as a prefetch has. False if the group's rest is gone for it.
fn read(it: &mut Reader, tell: &mut impl FnMut(u64, u64)) -> bool {
    let waiter = kio::Waiter::noop();
    let Some(group) = &mut it.now else {
        loop {
            match it.groups.poll_next_item(&waiter) {
                Poll::Ready(Ok(Some(Item::Group(group)))) => {
                    tell(1, group.start);
                    it.now = Some(group);
                    return true;
                }
                Poll::Ready(Ok(Some(Item::Gap { .. }))) => {}
                _ => {
                    tell(2, 0);
                    tell(6, 0);
                    return true;
                }
            }
        }
    };
    let start = group.start;
    let mut frames = 0;
    while frames < BATCH {
        match group.poll_read_frame(&waiter) {
            Poll::Ready(Ok(Some(_))) => frames += 1,
            Poll::Ready(Ok(None)) => {
                tell(2, frames);
                tell(3, start);
                it.now = None;
                return true;
            }
            Poll::Ready(Err(_)) => {
                tell(2, frames);
                tell(4, 0);
                return false;
            }
            Poll::Pending => {
                tell(2, frames);
                tell(6, 0);
                return true;
            }
        }
    }
    tell(2, frames);
    true
}

pub fn trace(bytes: &[u8]) -> Vec<u8> {
    let at = |index: usize| bytes.get(index).map_or(0, |it| u64::from(*it));
    let window = |key: u64| (at((key % HEAD as u64) as usize) % 16 + 1) * UNIT;
    let mut words = Vec::new();
    let mut tell = |word: u64, more: u64| {
        words.extend_from_slice(&word.to_le_bytes());
        words.extend_from_slice(&more.to_le_bytes());
    };
    let pool = cache::Pool::new(
        cache::Config::default()
            .with_capacity(1 << 30)
            .with_expiry(None),
    );
    let info = broadcast::Info {
        pool: pool.clone(),
        ..Default::default()
    };
    pool.step(Duration::ZERO);
    let track = Producer::new(
        Arc::new(info),
        "ahead".to_string(),
        Info::timed().with_timescale(Timescale::SECOND),
    );
    track.received();
    track.anchored();
    let mut readers: Vec<_> = (0..READERS)
        .map(|index| {
            let groups = track
                .subscribe(until((index == 2).then_some(at(3) % 8)))
                .ordered();
            Some(Reader { groups, now: None })
        })
        .collect();
    let waiter = kio::Waiter::noop();
    let mut keys = vec![0];
    let create = |key| track.create_empty(group::Info { start: key }).unwrap();
    let mut writers = vec![Writer {
        key: 0,
        group: create(0),
    }];
    for it in readers.iter_mut().flatten() {
        read(it, &mut tell);
    }
    let mut step = HEAD;
    while step < bytes.len() {
        let (op, more) = (at(step), at(step + 1));
        step += 2;
        tell(op, more);
        let chosen = (!writers.is_empty()).then(|| (op / 16) as usize % writers.len());
        let next = keys.iter().max().unwrap() + 1;
        match (op % 16, chosen) {
            (kind @ 0..=2, _) => {
                let key = if kind < 2 {
                    next + more % 3
                } else {
                    next.saturating_sub(more % 4 + 2)
                };
                if !keys.contains(&key) {
                    keys.push(key);
                    writers.push(Writer {
                        key,
                        group: create(key),
                    });
                }
            }
            (kind @ 3..=6, Some(index)) => {
                let it = &mut writers[index];
                let size = (more % 8 + 1) * UNIT;
                let waits = it
                    .group
                    .poll_paced(&waiter, size, window(it.key))
                    .is_pending();
                tell(20, waits.into());
                if !waits || kind > 4 {
                    let time = Timestamp::new(it.key, Timescale::SECOND).unwrap();
                    it.group
                        .write_frame(Frame::new(time, bytes::Bytes::from(vec![0; size as usize])))
                        .unwrap();
                }
            }
            (7, Some(index)) => {
                writers.remove(index).group.finish().unwrap();
            }
            (8, Some(index)) => {
                writers.remove(index).group.abort();
            }
            (3..=8, None) => {}
            (9, _) => {
                pool.step(Duration::from_secs(more % 4));
            }
            (14, _) => {
                if let Some(it) = &mut readers[(more % READERS) as usize] {
                    let end = (next + more / 16 % 8).saturating_sub(5);
                    it.groups.update(until(Some(end))).unwrap();
                }
            }
            (15, _) => readers[(more % READERS) as usize] = None,
            _ => {
                let it = &mut readers[(more % READERS) as usize];
                if let Some(reader) = it
                    && !read(reader, &mut tell)
                {
                    *it = None;
                }
            }
        }
        for it in &writers {
            let waits = it
                .group
                .poll_paced(&waiter, UNIT, window(it.key))
                .is_pending();
            tell(
                waits.into(),
                it.group
                    .room(0, window(it.key))
                    .map_or(99, |room| room / UNIT),
            );
        }
    }
    words
}
