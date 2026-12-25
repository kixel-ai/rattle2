//! What `rattle/moq_track/src/heads.rt` does, with moq-net's own track: a session that is over its budget, whose live groups lose
//! their middle and keep their first frames for new readers. `../patch.sh` makes this a module of `model/track.rs`.

use std::sync::Arc;
use std::task::Poll;

use super::super::subscription::{Range, Start, Subscription};
use super::super::{Timestamp, broadcast, cache, frame::Frame, group};
use super::{Info, Producer, Requests, Subscriber};

const TRACKS: usize = 3;
const READERS: usize = 2;

struct Written {
    track: Producer,
    /// Whoever finds that frames are gone asks here for them, and gets none.
    requests: Option<Requests>,
    group: Option<group::Producer>,
    next: u64,
    readers: [Option<group::Consumer>; READERS],
    /// Who follows the track, and takes nothing.
    follower: Option<Subscriber>,
}

fn size(track: &Producer, key: u64) -> u64 {
    match track.state.read().data.lookup.get(&key) {
        Some(slot) if !slot.is_aborted() => slot.cache_size(),
        _ => 0,
    }
}

impl Written {
    fn begin(&mut self) {
        if let Some(mut group) = self.group.take() {
            let _ = group.finish();
        }
        self.group = Some(
            self.track
                .create_empty(group::Info { start: self.next })
                .unwrap(),
        );
        self.next += 1;
    }

    fn write(&mut self, size: u64) -> u64 {
        if self.group.is_none() {
            self.begin();
        }
        let group = self.group.as_mut().unwrap();
        let time = Timestamp::from_millis(group.start).unwrap();
        let _ = group.write_frame(Frame::new(time, bytes::Bytes::from(vec![0; size as usize])));
        6
    }

    /// A reader of the newest group, from its start on.
    fn join(&self) -> Option<group::Consumer> {
        let key = self.next.checked_sub(1)?;
        if size(&self.track, key) == 0 {
            return None;
        }
        let mut fetch = self.track.consume().fetch_group(key, None);
        match kio::Task::poll(&mut *fetch, &kio::Waiter::noop()) {
            Poll::Ready(Ok(group)) => Some(group),
            _ => None,
        }
    }

    /// Takes so many frames. The reader leaves at the end, or once it finds that some are gone.
    fn take(&self, mut reader: group::Consumer, frames: u64) -> (u64, Option<group::Consumer>) {
        let waiter = kio::Waiter::noop();
        let mut count = 0;
        while count < frames {
            let why = match reader.poll_read_frame(&waiter) {
                Poll::Ready(Ok(Some(_))) => {
                    count += 1;
                    continue;
                }
                Poll::Pending => match self
                    .requests
                    .as_ref()
                    .map(|it| it.poll_requested_fill(&waiter))
                {
                    Some(Poll::Ready(Ok(Some(fill)))) => {
                        drop(reader);
                        drop(fill);
                        return (count * 8 + 17, None);
                    }
                    _ => return (count * 8 + 16, Some(reader)),
                },
                Poll::Ready(Ok(None)) => 19,
                Poll::Ready(Err(crate::Error::Stream(crate::StreamError::Evicted))) => 17,
                Poll::Ready(Err(_)) => 18,
            };
            return (count * 8 + why, None);
        }
        (count * 8 + 20, Some(reader))
    }
}

pub fn trace(bytes: &[u8]) -> Vec<u8> {
    let at = |index: usize| bytes.get(index).map_or(0, |it| u64::from(*it));
    let mut words = Vec::new();
    let mut tell = |word: u64| words.extend_from_slice(&word.to_le_bytes());
    let pool = cache::Pool::new(cache::Config::default().with_capacity(1 << 30));
    let session = Arc::new(broadcast::Info {
        pool: pool.clone(),
        edges: cache::Edges::new(Some(3000 + at(0) * 16)),
        ..Default::default()
    });
    // Only a track whose source can be asked for the middle keeps a head.
    let fills = |index: usize| at(1) >> index & 1 == 0;
    let mut tracks: Vec<_> = (0..TRACKS)
        .map(|index| {
            let info = Info::timed().with_priority(i8::try_from(index).unwrap());
            let track = Producer::new(session.clone(), format!("{index}"), info);
            Written {
                requests: fills(index).then(|| track.requests().partial_groups()),
                track,
                group: None,
                next: 0,
                readers: Default::default(),
                follower: None,
            }
        })
        .collect();
    let mut step = 2;
    while step < bytes.len() {
        let (op, more) = (at(step), at(step + 1));
        step += 2;
        let it = &mut tracks[(op / 16) as usize % TRACKS];
        let which = more as usize % READERS;
        let answer = match op % 16 {
            0 => {
                it.begin();
                it.write(more * 4)
            }
            1..=7 => it.write(more * 4),
            8..=11 => match it.readers[which].take().or_else(|| it.join()) {
                Some(reader) => {
                    let (answer, reader) = it.take(reader, (more / 64 + 1) * 8);
                    it.readers[which] = reader;
                    answer
                }
                None => 1,
            },
            12 if more >= 128 => {
                it.follower = match it.follower {
                    Some(_) => None,
                    None => {
                        Some(
                            it.track
                                .subscribe(Subscription::default().with_ranges([Range {
                                    start: Start::Live {
                                        min: None,
                                        max: None,
                                    },
                                    priority: (more % 3) as i8 - 1,
                                    ..Default::default()
                                }])),
                        )
                    }
                };
                6
            }
            12 => {
                it.readers[which] = None;
                2
            }
            13 => {
                if let Some(mut group) = it.group.take() {
                    let _ = group.finish();
                }
                3
            }
            14 => {
                if let Some(group) = it.group.take() {
                    group.abort();
                }
                4
            }
            _ => match it.join() {
                Some(reader) => it.take(reader, 1000).0,
                None => 1,
            },
        };
        tell(op * 256 + more);
        tell(answer);
        tell(pool.raw_counters().used);
        tell(session.edges.used());
        for it in &tracks {
            tell(size(&it.track, it.next.saturating_sub(1)));
            match it.track.largest() {
                Some(largest) => {
                    tell(largest.group);
                    tell(largest.frame);
                    tell(u64::from(
                        it.track.state.read().cache.largest_finished(largest),
                    ));
                }
                None => tell(u64::MAX),
            }
        }
    }
    words
}
