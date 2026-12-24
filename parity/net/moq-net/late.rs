//! What `rattle/moq_track/src/drift.rt` does, with moq-net's own track: groups that come late or never, the times of their
//! frames, and ordered readers that give up on them. `../patch.sh` makes this a module of `model/track.rs`.

use std::sync::Arc;
use std::task::Poll;
use std::time::Duration;

use super::super::subscription::{Range, Start, Subscription};
use super::super::{Timescale, Timestamp, broadcast, cache, frame::Frame, group};
use super::{Info, Item, Ordered, Producer};
use crate::{Error, StreamError};

/// One tick is a second, and so is the track's unit of time. moq-net also looks at the host's clock, which goes on by itself,
/// so a budget is half a tick less.
const TICK: Duration = Duration::from_secs(1);
/// The widest budget. A track waits for a group that never came as long as its most patient reader does.
const WIDEST: u64 = 24;
/// The bytes before the steps.
const HEAD: usize = 6;
const READERS: usize = 4;
const CAPACITY: u64 = 1 << 30;
/// For how long a missing group is waited for if no reader says.
const GRACE: u64 = 2;

/// A group's key, how far its frames got, and the group while it is open.
struct Made {
    key: u64,
    high: u64,
    is_dropped: bool,
    /// Whether it was dropped before, and came again.
    came_again: bool,
    has_end: bool,
    /// Whether none comes between it and the one before it, which moq-net would refuse.
    is_next: bool,
    /// The time of its first frame.
    start: Option<u64>,
    /// When it came.
    came: u64,
    group: Option<group::Producer>,
}

struct Reader {
    groups: Ordered,
    budget: u64,
    /// Whether it had to wait when it was polled last.
    waits: bool,
    end: Option<u64>,
    now: Option<group::Consumer>,
}

/// The first key after a group. One that a session receives may start at the latest frame below it, if that isn't its first.
fn free(it: &Made, is_received: bool) -> u64 {
    let touches = is_received
        && !it.has_end
        && it.high > it.key
        && it.start.is_some_and(|start| it.high > start);
    if touches { it.high } else { it.high + 1 }
}

fn ticks(count: u64) -> Duration {
    (TICK * count as u32).saturating_sub(TICK / 2)
}

fn within(budget: u64, end: Option<u64>) -> Subscription {
    Subscription::default().with_ranges([Range {
        start: Start::Live {
            min: None,
            max: Some(ticks(budget)),
        },
        end,
        ..Default::default()
    }])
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
        it.start = it.start.or(Some(time));
    }
    is_right
}

/// Ends a group at a time, which drops it if that isn't one that it can have now. No other starts before that, which a
/// session says too.
fn finish_at(track: &Producer, it: &mut Made, end: u64) -> bool {
    let is_right = it.group.take().unwrap().finish_at(end).is_ok();
    if is_right && end > it.key + 1 {
        track.skip_groups(it.key + 1..end);
    }
    it.is_dropped = !is_right;
    it.has_end = is_right;
    if is_right {
        it.high = it.high.max(end.max(1) - 1);
    }
    is_right
}

/// The next thing that a reader finds.
fn next(it: &mut Reader, tell: &mut impl FnMut(u64, u64)) -> bool {
    let waiter = kio::Waiter::noop();
    it.waits = false;
    loop {
        let Some(group) = &mut it.now else {
            match it.groups.poll_next_item(&waiter) {
                Poll::Ready(Ok(Some(Item::Group(group)))) => {
                    tell(1, group.start);
                    it.now = Some(group);
                    return true;
                }
                // Which groups never came shows in those that did.
                Poll::Ready(Ok(Some(Item::Gap { .. }))) => continue,
                Poll::Ready(Ok(None)) => tell(7, 0),
                Poll::Ready(Err(_)) => tell(8, 0),
                Poll::Pending => {
                    it.waits = true;
                    tell(6, 0);
                }
            }
            return false;
        };
        let start = group.start;
        match group.poll_read_frame(&waiter) {
            Poll::Ready(Ok(Some(frame))) => {
                // It has taken more of them at once, and still gives those if the group is aborted. So a reader takes all.
                tell(2, frame.timestamp.value());
                continue;
            }
            Poll::Ready(Ok(None)) => tell(3, start),
            Poll::Ready(Err(Error::Stream(StreamError::Old))) => tell(4, start),
            Poll::Ready(Err(_)) => tell(11, start),
            Poll::Pending => {
                it.waits = true;
                tell(6, 0);
                return false;
            }
        }
        it.now = None;
        return true;
    }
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
    let age = (at(5) >= 192).then(|| at(5) % 32 + 1);
    if let Some(age) = age {
        about = about.with_max_age(ticks(age));
    }
    let track = Producer::new(Arc::new(info), "late".to_string(), about);
    // Whether a session receives the groups, whose frames may touch the next one's start.
    let is_received = at(5) / 32 % 2 == 1;
    let create = |key| {
        let group = track.create_empty(group::Info { start: key }).unwrap();
        if is_received {
            group.mark_received();
        }
        group
    };
    track.received();
    track.anchored();
    let mut readers: Vec<_> = (0..READERS)
        .map(|index| {
            let budget = at(if index == 0 { 4 } else { index }) % WIDEST;
            let end = (index == 3 && at(0) < 128).then_some(at(0));
            Reader {
                groups: track.subscribe(within(budget, end)).ordered(),
                budget,
                waits: false,
                end,
                now: None,
            }
        })
        .collect();
    // A live join starts at the first group to come.
    let group = create(0);
    let mut made = vec![Made {
        key: 0,
        high: 0,
        is_dropped: false,
        came_again: false,
        has_end: false,
        is_next: false,
        start: None,
        came: 0,
        group: Some(group),
    }];
    let mut now = 0;
    // The shortest time that a gap had so far.
    let mut grace = u64::MAX;
    // The first place where the last reader's range ever ended.
    let mut low = u64::MAX;
    // Whether it has no end for good.
    let mut is_open = false;
    let mut step = HEAD;
    while step < bytes.len() {
        let (op, more) = (at(step), at(step + 1));
        step += 2;
        tell(op, more);
        let widest = readers
            .iter()
            .map(|it| it.budget)
            .max()
            .unwrap()
            .min(age.unwrap_or(u64::MAX));
        grace = grace.min(if widest == 0 { GRACE } else { widest });
        low = low.min(readers[3].end.unwrap_or(u64::MAX));
        // The newest group's place, and how far its frames got.
        let next_key = made.last().map_or(0, |it| it.high + 1);
        let open: Vec<usize> = (0..made.len())
            .filter(|index| made[*index].group.is_some())
            .collect();
        let chosen =
            (!open.is_empty()).then(|| open[open.len() - 1 - (more % 16) as usize % open.len()]);
        match op % 16 {
            kind @ 0..=2 => {
                let first = match made.last() {
                    Some(it) if kind == 1 => free(it, is_received),
                    _ => next_key,
                };
                let key = first + if kind == 0 { 0 } else { more % 8 };
                let is_next = kind == 2 && more % 4 > 1;
                if is_next {
                    track.skip_groups(next_key..key);
                }
                let group = create(key);
                made.push(Made {
                    key,
                    high: key,
                    is_dropped: false,
                    came_again: false,
                    has_end: false,
                    is_next,
                    start: None,
                    came: now,
                    group: Some(group),
                });
                if more < 192 {
                    tell(
                        22,
                        write(made.last_mut().unwrap(), key + more / 8 % 4).into(),
                    );
                }
            }
            3 | 4 => {
                // A reader of a group that was dropped would go on in the new one, and ours doesn't.
                for it in readers.iter_mut() {
                    next(it, &mut tell);
                }
                // One below another, where there is room between their times.
                let key = next_key.saturating_sub(more % 32 + 1);
                let index = made.partition_point(|it| it.key < key);
                let is_free = index < made.len() && made[index].key != key && !made[index].is_next;
                // Once the time for a gap is up, a reader settles it when it finds the group before, and then doesn't give one
                // that lands there. Ours does, as long as it hasn't come so far. Only a reader that stops before the group
                // above still wants one that is as late.
                let is_settled = made[index..]
                    .iter()
                    .map(|it| it.came)
                    .min()
                    .is_some_and(|came| now >= came.saturating_add(grace))
                    && readers[3]
                        .end
                        .is_some_and(|last| key <= last && last < made[index].key);
                if index < made.len() && made[index].key == key && made[index].is_dropped {
                    // Ours waits past a group that is too late without giving up on a dropped one after it, as moq-net does.
                    // Only one with an end can be too late alone.
                    if made[..index].iter().any(|it| it.has_end) {
                        continue;
                    }
                    // moq-net still counts the first time that it had before, and ours starts over. So it leaves the next one room.
                    if made
                        .get(index + 1)
                        .is_some_and(|above| above.key <= made[index].high)
                    {
                        continue;
                    }
                    // Nor does a reader look again once it found that all of its range that is left was dropped. Ours does.
                    let is_last = |last| {
                        key <= last
                            && !made[index..]
                                .iter()
                                .any(|it| it.key <= last && !it.is_dropped)
                    };
                    if readers[3].end.is_some_and(is_last) {
                        continue;
                    }
                    // Its publisher tries again.
                    let it = &mut made[index];
                    it.group = Some(create(key));
                    it.is_dropped = false;
                    it.came_again = true;
                    it.start = None;
                    tell(21, key);
                    tell(22, write(it, it.high).into());
                } else if made[index..].iter().any(|it| it.is_dropped) {
                    // moq-net still counts the start of what was dropped, as long as nothing else needs its room.
                } else if is_settled {
                } else if is_free && (index == 0 || free(&made[index - 1], is_received) <= key) {
                    let group = create(key);
                    made.insert(
                        index,
                        Made {
                            key,
                            high: key,
                            is_dropped: false,
                            came_again: false,
                            has_end: false,
                            is_next: false,
                            start: None,
                            came: now,
                            group: Some(group),
                        },
                    );
                    tell(20, key);
                    if more < 192 {
                        tell(22, write(&mut made[index], key).into());
                    }
                }
            }
            // A live join starts at the first group that stays, and our readers know where they start. So that one is never
            // dropped, which an end can do too.
            9 | 10 | 14 if chosen == Some(0) => {}
            // Its reader settles which groups are too late when it finds the one before, so it still leaves one out if the group
            // that made it late is dropped then. Ours doesn't.
            10 | 14 if chosen.is_some_and(|index| made[index].key > low) => {}
            // It still knows that a group was dropped which came again. If that was too late when the reader came to it, it isn't
            // given any more, even once the group that made it late is dropped. Ours is.
            10 | 14
                if chosen.is_some_and(|index| {
                    (made[..index].iter()).any(|it| it.came_again && !it.is_dropped)
                }) => {}
            5..=7 => {
                if let Some(index) = chosen {
                    let most = made
                        .get(index + 1)
                        .map_or(u64::MAX, |it| it.key - u64::from(!is_received));
                    let time = (made[index].high + more / 16).min(most);
                    tell(22, write(&mut made[index], time).into());
                }
            }
            8 => {
                if let Some(index) = chosen {
                    made[index].group.take().unwrap().finish().unwrap();
                }
            }
            9 => {
                if let Some(index) = chosen {
                    let most = made.get(index + 1).map_or(u64::MAX, |it| it.key);
                    let end = (made[index].high + more / 16).min(most);
                    tell(22, finish_at(&track, &mut made[index], end).into());
                }
            }
            10 => {
                if let Some(index) = chosen {
                    made[index].group.take().unwrap().abort();
                    made[index].is_dropped = true;
                }
            }
            // A time that may be wrong.
            14 => {
                if let Some(index) = chosen {
                    let mut time = (next_key + 4).saturating_sub(more / 32 * 2);
                    // An end after a group's key and before its first frame is right, and then the skip drops that group. So
                    // does one that is wrong, if a group above was dropped, even if it came again.
                    let above = &made[index + 1..];
                    let is_wrong = above
                        .iter()
                        .any(|it| it.start.is_some_and(|start| start < time));
                    if more % 32 >= 24
                        && (above.iter().any(|it| it.is_dropped || it.came_again) || !is_wrong)
                    {
                        time = time.min(above.first().map_or(u64::MAX, |it| it.key));
                    }
                    let is_right = match more % 32 < 24 {
                        true => write(&mut made[index], time),
                        false => finish_at(&track, &mut made[index], time),
                    };
                    tell(22, is_right.into());
                }
            }
            11 => {
                now += more % 16;
                pool.step(TICK * (more % 16) as u32);
            }
            15 => {
                // It only lets a reader that waits know that another one left it less time once the time that it had is up.
                let budgets = |it: &Vec<Reader>| it.iter().map(|it| it.budget).max();
                let before = budgets(&readers);
                let index = if more % 8 < 6 { (more % 3) as usize } else { 3 };
                let own = readers[index].budget;
                if index < 3 {
                    readers[index].budget = more / 8 % WIDEST;
                }
                let others = (readers.iter().enumerate()).any(|(at, it)| at != index && it.waits);
                // Ours waits again for a group whose time was up if it has more now. The reader with an end has settled that, so
                // there is none then, and none later.
                let reopens = index < 3 && budgets(&readers) > before && now >= grace;
                if (index == 3 && is_open)
                    || (reopens && readers[3].end.is_some())
                    || (budgets(&readers) < before && others)
                {
                    readers[index].budget = own;
                    continue;
                }
                is_open |= reopens;
                let it = &mut readers[index];
                if more % 8 < 6 {
                    it.budget = more / 8 % WIDEST;
                } else {
                    // One before the first group is none at all.
                    it.end = (more / 8 != 31).then(|| (next_key + more / 8 % 16).saturating_sub(8));
                }
                it.groups.update(within(it.budget, it.end)).unwrap();
            }
            _ => {
                let it = &mut readers[(more % 4) as usize];
                for _ in 0..more / 16 + 1 {
                    if !next(it, &mut tell) {
                        break;
                    }
                }
            }
        }
    }
    // Whatever still waits has nothing to wait for in the end.
    for it in made.iter_mut() {
        if let Some(group) = it.group.take() {
            // Unless another one's end was after it, which skips it.
            let _ = group.finish();
        }
    }
    pool.step(TICK * 2 * WIDEST as u32);
    for it in readers.iter_mut() {
        for _ in 0..4 * bytes.len() {
            if !next(it, &mut tell) {
                break;
            }
        }
    }
    words
}
