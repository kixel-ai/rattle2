//! What `rattle/moq_track/src/script.rt` does, with moq-net's own cache. `../patch.sh` makes this a module of
//! `model/track.rs`, whose private parts it reads.

use std::sync::Arc;
use std::task::Poll;
use std::time::Duration;

use super::super::{Timestamp, broadcast, cache, flate, frame::Frame, group};
use super::{Consumer, Fetching, Info, Producer, Requests};

const NAMED: u64 = 12;
/// The source answered a reader.
const ASKED: u64 = 27;

/// What a group, a remembered eviction, a gap, a frame's slot, a segment of slots and an encoder cost.
pub fn costs() -> [u64; 6] {
    let [slot, segment] = group::slot_costs();
    [
        cache::ENTRY_OVERHEAD,
        super::miss::LOST_OVERHEAD,
        crate::ledger::RUN_OVERHEAD,
        slot,
        segment,
        flate::ENCODER_HEAP,
    ]
}

/// One track, and what a script does with it.
struct Written {
    /// Its publisher, until the track ended.
    track: Option<Producer>,
    /// Whether some groups were left out. Once a track ends, ours forgets them, and moq-net still bills them.
    has_gaps: bool,
    reads: Consumer,
    open: Option<Open>,
    next: u64,
    /// What a reader of it has on record.
    record: cache::Reader,
    /// Who asks its source for evicted groups.
    requests: Requests,
    /// Who asked for one, and didn't take the answer yet. The source's side holds it for them.
    asker: Option<(kio::Pending<Fetching>, super::FillGroups)>,
}

/// A group that is being written, and its codec.
struct Open {
    group: group::Producer,
    extra: cache::Extra,
    encoder: Option<flate::Encoder>,
}

impl Open {
    fn new(group: group::Producer) -> Self {
        let extra = group::extra(&group.handle());
        Self {
            group,
            extra,
            encoder: None,
        }
    }

    fn park(&mut self) {
        if let Some(encoder) = self.encoder.take() {
            self.extra.park_encoder(encoder);
        }
    }

    fn finish(mut self) -> bool {
        self.park();
        self.group.finish().is_ok()
    }
}

fn size(track: &Requests, key: u64) -> u64 {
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

/// A new reader of one group takes so many of its frames.
fn read(it: &Written, key: u64, frames: u64) -> u64 {
    if size(&it.requests, key) == 0 {
        return 12;
    }
    // A peek doesn't count as a use, and this does.
    let mut fetch = it.reads.fetch_group(key, None);
    let Poll::Ready(Ok(group)) = kio::Task::poll(&mut *fetch, &kio::Waiter::noop()) else {
        return 13;
    };
    finish_read(group, frames)
}

/// Takes so many frames of a group, and lets go of it.
fn finish_read(mut group: group::Consumer, frames: u64) -> u64 {
    let mut count = 0;
    while count < frames {
        match group.poll_read_frame(&kio::Waiter::noop()) {
            Poll::Ready(Ok(Some(_))) => count += 1,
            _ => break,
        }
    }
    100 + count
}

impl Written {
    /// A reader asks for a group if it was evicted, and the source gives all of it at once. The cache holds that for the
    /// reader.
    fn ask(&mut self, key: u64, bytes: u64) -> u64 {
        // Only a track of a broadcast that is still there can be asked after its end, and these have none.
        let is_lost = (self.requests.state.read().data.eviction.lost).holds(key..=key);
        if self.track.is_none() || !is_lost || size(&self.requests, key) > 0 {
            return 25;
        }
        let fetch = self.reads.fetch_group(key, None);
        let Poll::Ready(Ok(Some(fill))) = self.requests.poll_requested_fill(&kio::Waiter::noop())
        else {
            return 26;
        };
        if let Some(mut group) = fill.accept(key, None).unwrap() {
            write(&mut group, bytes);
            group.finish().unwrap();
        }
        self.asker = Some((fetch, fill));
        ASKED
    }

    fn take(&mut self) -> u64 {
        let Some((mut fetch, _fill)) = self.asker.take() else {
            return 23;
        };
        match kio::Task::poll(&mut *fetch, &kio::Waiter::noop()) {
            Poll::Ready(Ok(group)) => finish_read(group, 200),
            _ => 100,
        }
    }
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
            let track = Producer::new(of.clone(), format!("{index}"), info);
            let record = track.state.read().cache.reader();
            Written {
                requests: track.requests(),
                reads: track.consume(),
                track: Some(track),
                has_gaps: false,
                open: None,
                next: 0,
                record,
                asker: None,
            }
        })
        .collect();
    let mut pins = Vec::new();
    let mut asked = Vec::new();
    let mut step = 2;
    while step < bytes.len() {
        let (op, more) = (at(step), at(step + 1));
        step += 2;
        let index = (op / 32 % 3) as usize;
        let it = &mut tracks[index];
        let back = it.next.saturating_sub(more % NAMED + 1);
        let answer = match op % 32 {
            0..=5 | 16..=19 if it.track.is_none() => 28,
            kind @ (0..=5 | 16 | 17) => {
                if let Some(open) = it.open.take() {
                    open.finish();
                }
                // Some are left out, and may still come.
                let start = it.next + if kind < 6 { 0 } else { more % 3 + 1 };
                it.has_gaps |= kind > 5;
                let track = it.track.as_ref().unwrap();
                let mut group = track.create_empty(group::Info { start }).unwrap();
                write(&mut group, more * 16);
                match matches!(kind, 4 | 5 | 17) {
                    true => it.open = Some(Open::new(group)),
                    false => drop(group.finish()),
                }
                it.next = start + 1;
                1
            }
            6..=8 => match &mut it.open {
                Some(open) => {
                    write(&mut open.group, more * 16);
                    2
                }
                None => 3,
            },
            9 => match it.open.take() {
                Some(open) => u64::from(open.finish()) + 3,
                None => 5,
            },
            10 => read(it, back, 200),
            11 => match it.reads.pin(back..=back + more / 64) {
                Some(pin) => {
                    pins.push(pin);
                    6
                }
                None => 7,
            },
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
            15 => {
                pool.sweep();
                11
            }
            18 | 19 => {
                // One that was left out, or that is gone.
                let is_new = it.next > 0 && size(&it.requests, back) == 0;
                if is_new {
                    let track = it.track.as_ref().unwrap();
                    let mut group = track.create_empty(group::Info { start: back }).unwrap();
                    write(&mut group, more * 4);
                    group.finish().unwrap();
                }
                14 + u64::from(is_new)
            }
            // moq-net takes eight at once, and counts them all as read.
            20 | 21 => read(it, back, (more / 64 + 1) * 8),
            // Once the track ended, what its readers have on record makes no room.
            22 if it.track.is_none() => 28,
            22 => {
                it.record.set(more * 32);
                16 + it.record.debt()
            }
            23 => match &mut it.open {
                Some(open) => {
                    match open.encoder {
                        Some(_) => open.park(),
                        None => open.encoder = Some(open.extra.take_encoder()),
                    }
                    17
                }
                None => 18,
            },
            24 => match it.open.take() {
                Some(mut open) => {
                    open.park();
                    open.group.abort();
                    19
                }
                None => 20,
            },
            25 | 26 => match it.asker {
                None => it.ask(back, more * 16),
                Some(_) => 22,
            },
            27 | 28 => it.take(),
            29 => {
                it.asker = None;
                24
            }
            31 if more < 64 && !it.has_gaps => {
                it.asker = None;
                if let Some(open) = it.open.take() {
                    open.finish();
                }
                if let Some(track) = it.track.take() {
                    drop(track.finish().unwrap());
                }
                29
            }
            _ => {
                it.record.set(0);
                21
            }
        };
        let raw = pool.raw_counters();
        tell(op * 256 + more);
        if answer == ASKED {
            asked.push((index, back));
        }
        // Ours remembers that an answer can be asked for once more after it was evicted, and bills that.
        if asked
            .iter()
            .any(|(index, key)| size(&tracks[*index].requests, *key) == 0)
        {
            tell(u64::MAX);
            break;
        }
        tell(answer);
        tell(raw.used);
        tell(raw.pinned.unsigned_abs());
        tell(raw.pins.unsigned_abs());
        tell(raw.floating.unsigned_abs());
        tell(raw.fill_held.unsigned_abs());
        tell(local.edges.used());
        tell(pool.average().unwrap_or(0));
        let mut has_lost = false;
        for it in &tracks {
            let sizes = (0..NAMED.min(it.next)).map(|back| size(&it.requests, it.next - 1 - back));
            let sizes: Vec<_> = sizes.collect();
            sizes.iter().for_each(|size| tell(*size));
            let here = sizes.iter().filter(|size| **size > 0).count();
            has_lost |= it.track.is_none() && (here as u64) < it.next;
        }
        // Ours can forget what an ended track lost, and this bills it until the track is gone.
        if has_lost {
            break;
        }
    }
    words
}
