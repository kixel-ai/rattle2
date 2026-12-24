//! What `rattle/moq_track/src/wanted.rt` does, with moq-net's own track: one subscriber whose ranges overlap, change and end,
//! over groups that come late, end, fail, come again and expire. `../patch.sh` makes this a module of `model/track.rs`.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Poll, Wake, Waker};
use std::time::Duration;

use super::super::subscription::{Order, Range, Start, Subscription};
use super::super::{Timescale, Timestamp, broadcast, cache, frame::Frame, group};
use super::{Info, Producer, Subscriber, subscriber::Inner};

/// One tick is a second, and so is the track's unit of time. moq-net also looks at the host's clock, which goes on by itself,
/// so a budget is half a tick less.
const TICK: Duration = Duration::from_secs(1);
/// The bytes before the ranges and the steps.
const HEAD: usize = 2;
/// The bytes of each range.
const RANGE: usize = 4;
const CAPACITY: u64 = 1 << 30;

struct Made {
    key: u64,
    /// How far its frames got.
    high: u64,
    is_dropped: bool,
    /// Whether none comes between it and the one before it.
    is_next: bool,
    group: Option<group::Producer>,
}

struct Woken(AtomicBool);

impl Wake for Woken {
    fn wake(self: Arc<Self>) {
        self.0.store(true, Ordering::Relaxed);
    }
}

fn ticks(count: u64) -> Duration {
    (TICK * count as u32).saturating_sub(TICK / 2)
}

/// Whether groups fail, or else ranges from a time or a distance may end. If one starts below all that is here, moq-net waits
/// for a group between that failed, and ours is over then.
fn fails(at: impl Fn(usize) -> u64) -> bool {
    at(1) % 64 < 32
}

/// The range that four bytes say. `next` is the first key after all groups.
fn range(at: impl Fn(usize) -> u64 + Copy, from: usize, next: u64) -> Range {
    let [kind, first, last, how] = [0, 1, 2, 3].map(|index| at(from + index));
    let near = |by: u64| (next + by % 48).saturating_sub(32);
    let max = (how % 32 != 31).then(|| ticks(how % 32));
    Range {
        start: match kind % 8 {
            0 => Start::Oldest,
            1..=3 => Start::Time(near(first)),
            4 => Start::Live { min: None, max },
            5 | 6 => Start::Live {
                min: Some(TICK * (first % 24) as u32),
                max,
            },
            _ => Start::Live {
                min: Some(Duration::ZERO),
                max,
            },
        },
        end: (last < 128 && !(matches!(kind % 8, 1..=3 | 5 | 6) && fails(at))).then(|| near(last)),
        priority: (how / 64 % 2) as i8,
        order: if how < 128 {
            Order::Descending
        } else {
            Order::Ascending
        },
        ..Default::default()
    }
}

/// Whether one of these is live and waits for so long, and no longer.
fn is_impatient(at: impl Fn(usize) -> u64, from: usize, count: usize) -> bool {
    (0..count).any(|index| {
        let from = from + RANGE * index;
        at(from) % 8 >= 4 && at(from + 3) % 32 != 31
    })
}

fn ranges(at: impl Fn(usize) -> u64 + Copy, from: usize, count: usize, next: u64) -> Subscription {
    let ranges = (0..count).map(|index| range(at, from + RANGE * index, next));
    Subscription::default().with_ranges(ranges.collect::<Vec<_>>())
}

/// Writes a frame, unless its time isn't one that the group can have now.
fn write(it: &mut Made, time: u64) -> bool {
    let Some(group) = &mut it.group else {
        return false;
    };
    let frame = Frame::new(
        Timestamp::new(time, Timescale::SECOND).unwrap(),
        bytes::Bytes::from_static(b"x"),
    );
    let is_right = group.write_frame(frame).is_ok();
    if is_right {
        it.high = time.max(it.key);
    }
    is_right
}

struct Reader {
    groups: Subscriber,
    waker: Arc<Woken>,
    waits: bool,
    /// What it was given, and after how many updates.
    had: HashMap<u64, usize>,
    updates: usize,
    is_impatient: bool,
    is_finished: bool,
    /// Which keys came, or never do.
    settled: Vec<bool>,
    /// Whether a group came between two ranges that aren't next to each other. To moq-net those below it aren't late because of
    /// it, and to ours they are. So nothing more is compared.
    is_over: bool,
}

/// Whether it was given a group before two updates. If the first one took that out of the ranges and the other put it back,
/// moq-net waits for it to come once more, and doesn't say that they are over.
fn has_again(it: &Reader) -> bool {
    !it.is_finished && it.had.values().any(|updates| updates + 2 <= it.updates)
}

/// Whether a range still wants a group that never came, while some reader's patience was limited. moq-net forgets such a group
/// once it would be too late, and may say that the ranges are over. Ours waits until the engine gives it up.
fn has_missing(it: &Reader) -> bool {
    let Inner::Plain(cursor) = &it.groups.inner else {
        return false;
    };
    let Some(cover) = cursor.filter.window.groups() else {
        return false;
    };
    it.is_impatient
        && !it.is_finished
        && (0..it.settled.len()).any(|key| !it.settled[key] && cover.contains(key as u64))
}

/// Whether moq-net may have forgotten this key, since it had a later group that isn't the newest while its patience was limited.
/// If a group came there after all, it wouldn't give it, even to a range that waits longer. Ours does.
fn is_forgotten(it: &Reader, made: &[Made], key: u64) -> bool {
    let newest = made.last().map_or(0, |it| it.key);
    it.is_impatient && it.had.keys().any(|had| key < *had && *had < newest)
}

/// Whether a group that was dropped may have been too late before. If it comes again, and what made it late is dropped too,
/// moq-net gives it. Ours remembers that it was late.
fn was_late(it: &Reader, key: u64) -> bool {
    it.is_impatient && it.had.keys().any(|had| *had > key)
}

/// Notes that these came, or never do.
fn settle(settled: &mut Vec<bool>, first: u64, end: u64) {
    settled.resize(settled.len().max(end as usize), false);
    if first < end {
        settled[first as usize..end as usize].fill(true);
    }
}

fn has_hole(groups: &Subscriber, made: &[Made]) -> bool {
    let Inner::Plain(cursor) = &groups.inner else {
        return false;
    };
    let Some(cover) = cursor.filter.window.groups() else {
        return false;
    };
    let (Some(first), Some(last)) = (cover.lowest(), cover.highest()) else {
        return false;
    };
    made.iter()
        .any(|it| !it.is_dropped && first < it.key && it.key < last && !cover.contains(it.key))
}

/// The next group of the reader. False if there is none now.
fn next(it: &mut Reader, made: &[Made], tell: &mut impl FnMut(u64, u64)) -> bool {
    if it.is_over {
        return false;
    }
    let waiter = kio::Waiter::new(Waker::from(it.waker.clone()));
    let was_woken = it.waker.0.swap(false, Ordering::Relaxed) || !it.waits;
    let found = loop {
        match it.groups.poll_recv_group(&waiter) {
            // It gives a group again if the ranges left it and came back. Ours doesn't.
            Poll::Ready(Ok(Some(group))) if it.had.contains_key(&group.start) => {}
            Poll::Ready(Ok(Some(group))) => {
                it.had.insert(group.start, it.updates);
                break Poll::Ready(Ok(Some(group)));
            }
            found => break found,
        }
    };
    it.waits = found.is_pending();
    if has_hole(&it.groups, made) {
        it.is_over = true;
        tell(98, 0);
        return false;
    }
    let (word, more) = match found {
        Poll::Ready(Ok(Some(group))) => (1, group.start),
        Poll::Ready(Ok(None)) if !has_again(it) && !has_missing(it) => (7, 0),
        Poll::Ready(Ok(None)) => (97, 0),
        Poll::Ready(Err(_)) => (8, 0),
        Poll::Pending if has_again(it) || has_missing(it) => (97, 0),
        Poll::Pending => (6, 0),
    };
    tell(word, more);
    // Nobody would have looked.
    if word != 6 && word != 97 && !was_woken {
        tell(99, 0);
    }
    word == 1
}

pub fn trace(bytes: &[u8]) -> Vec<u8> {
    let at = |index: usize| bytes.get(index).map_or(0, |it| u64::from(*it));
    let mut words = Vec::new();
    let mut tell = |word: u64, more: u64| {
        words.extend_from_slice(&word.to_le_bytes());
        words.extend_from_slice(&more.to_le_bytes());
    };
    let pool = cache::Pool::new(
        cache::Config::default()
            .with_capacity(CAPACITY)
            .with_expiry(None),
    );
    let info = broadcast::Info {
        pool: pool.clone(),
        ..Default::default()
    };
    // Not from the host's clock, which would move by itself.
    pool.step(Duration::ZERO);
    let mut about = Info::timed().with_timescale(Timescale::SECOND);
    if at(1) >= 192 {
        about = about.with_max_age(ticks(at(1) % 32 + 1));
    }
    let track = Producer::new(Arc::new(info), "wanted".to_string(), about);
    let count = (at(0) % 5) as usize;
    let mut reader = Reader {
        groups: track.subscribe(ranges(at, HEAD, count, 0)),
        waker: Arc::new(Woken(AtomicBool::new(false))),
        waits: false,
        had: HashMap::new(),
        updates: 0,
        is_impatient: at(1) >= 192 || is_impatient(at, HEAD, count),
        is_finished: false,
        settled: Vec::new(),
        is_over: false,
    };
    let mut made: Vec<Made> = Vec::new();
    let mut step = HEAD + RANGE * count;
    let mut has_late = false;
    while step < bytes.len() && !reader.is_over {
        let (op, more) = (at(step), at(step + 1));
        step += 2;
        tell(op, more);
        // How far the newest group's frames got.
        let next_key = made.last().map_or(0, |it| it.high + 1);
        let open: Vec<usize> = (0..made.len())
            .filter(|index| made[*index].group.is_some())
            .collect();
        let chosen =
            (!open.is_empty()).then(|| open[open.len() - 1 - (more % 16) as usize % open.len()]);
        match op % 16 {
            kind @ 0..=2 => {
                let key = next_key + if kind == 0 { 0 } else { more % 8 };
                let is_next = kind == 2 && more / 8 % 2 == 1;
                if is_next && key > next_key {
                    track.skip_groups(next_key..key);
                    settle(&mut reader.settled, next_key, key);
                }
                settle(&mut reader.settled, key, key + 1);
                let group = track.create_empty(group::Info { start: key }).unwrap();
                made.push(Made {
                    key,
                    high: key,
                    is_dropped: false,
                    is_next,
                    group: Some(group),
                });
                if more < 192 {
                    let is_right = write(made.last_mut().unwrap(), key + more / 16 % 4);
                    tell(22, is_right.into());
                }
            }
            3 | 4 => {
                // One below another, where there is room between their times.
                let key = next_key.saturating_sub(more % 32 + 1);
                let index = made.partition_point(|it| it.key < key);
                // The publisher of a group that it dropped tries again.
                if let Some(it) = made
                    .get_mut(index)
                    .filter(|it| it.key == key && it.is_dropped)
                {
                    if was_late(&reader, key) {
                        continue;
                    }
                    it.group = Some(track.create_empty(group::Info { start: key }).unwrap());
                    it.is_dropped = false;
                    tell(21, key);
                    let time = it.high;
                    tell(22, write(it, time).into());
                    continue;
                }
                let is_free = index < made.len()
                    && made[index].key != key
                    && !made[index].is_next
                    && (index == 0 || made[index - 1].high < key);
                // moq-net still counts the start of what was dropped.
                if is_free
                    && !made[index..].iter().any(|it| it.is_dropped)
                    && !is_forgotten(&reader, &made, key)
                {
                    let group = track.create_empty(group::Info { start: key }).unwrap();
                    let mut it = Made {
                        key,
                        high: key,
                        is_dropped: false,
                        is_next: false,
                        group: Some(group),
                    };
                    settle(&mut reader.settled, key, key + 1);
                    tell(20, key);
                    if more < 192 {
                        tell(22, write(&mut it, key).into());
                    }
                    made.insert(index, it);
                    has_late = true;
                }
            }
            5 | 6 => {
                if let Some(index) = chosen {
                    let most = made.get(index + 1).map_or(u64::MAX, |it| it.key - 1);
                    let time = (made[index].high + more / 16).min(most);
                    tell(22, write(&mut made[index], time).into());
                }
            }
            7 => {
                if let Some(index) = chosen {
                    made[index].group.take().unwrap().finish().unwrap();
                }
            }
            // It ends at a time, and no other starts before that, which a session says too.
            8 => {
                if let Some(index) = chosen {
                    let most = made.get(index + 1).map_or(u64::MAX, |it| it.key);
                    let it = &mut made[index];
                    let end = (it.high + 1 + more / 16).min(most);
                    let is_right = it.group.take().unwrap().finish_at(end).is_ok();
                    if is_right && end > it.key + 1 {
                        track.skip_groups(it.key + 1..end);
                        settle(&mut reader.settled, it.key, end);
                    }
                    it.is_dropped = !is_right;
                    it.high = it.high.max(end - 1);
                    tell(22, is_right.into());
                }
            }
            9 => {
                if let Some(index) = chosen.filter(|_| fails(at)) {
                    made[index].group.take().unwrap().abort();
                    made[index].is_dropped = true;
                }
            }
            // None comes any more between one group and the one before it.
            10 => {
                if !made.is_empty() {
                    let index = made.len() - 1 - more as usize % made.len();
                    let from = if index == 0 {
                        0
                    } else {
                        made[index - 1].high + 1
                    };
                    if from < made[index].key {
                        track.skip_groups(from..made[index].key);
                        settle(&mut reader.settled, from, made[index].key);
                    }
                    made[index].is_next = true;
                }
            }
            11 => pool.step(TICK * (more % 16) as u32),
            12 => {
                let count = (more % 5) as usize;
                // If a later one failed, or came late, and the ranges left it and came back, moq-net may give a group that was too
                // late for its publisher's limit. Ours doesn't.
                if reader.updates == 0 || at(1) < 192 || !fails(at) && !has_late {
                    let _ = reader.groups.update(ranges(at, step, count, next_key));
                    reader.updates += 1;
                    reader.is_impatient |= is_impatient(at, step, count);
                }
                step += RANGE * count;
            }
            _ => {
                for _ in 0..more % 4 + 1 {
                    if !next(&mut reader, &made, &mut tell) {
                        break;
                    }
                }
            }
        }
    }
    // Whatever still waits has nothing to wait for in the end.
    let drain = |reader: &mut Reader, made: &[Made], tell: &mut _| {
        for _ in 0..bytes.len() {
            if !next(reader, made, tell) {
                break;
            }
        }
    };
    drain(&mut reader, &made, &mut tell);
    for it in made.iter_mut() {
        if let Some(group) = it.group.take() {
            // Unless another one's end was after it, which skips it.
            let _ = group.finish();
        }
    }
    let _ = track.finish_shared();
    reader.is_finished = true;
    drain(&mut reader, &made, &mut tell);
    words
}
