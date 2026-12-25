//! What `rattle/track_demand/src/script.rt` does, with moq-net's own track: readers that come, change what they ask for, and go,
//! and what the publisher sees. `../patch.sh` makes this a module of `model/track.rs`.

use std::sync::Arc;
use std::time::Duration;

use super::super::subscription::{Order, Range, Start, Subscription};
use super::super::{Timescale, broadcast};
use super::{Info, Producer};

const TICK: Duration = Duration::from_millis(1);

/// A range in five bytes.
fn read(bytes: &[u8], from: usize) -> Range {
    let at = |index: usize| bytes.get(from + index).map_or(0, |it| u64::from(*it));
    let start = match at(0) % 8 {
        0 => Start::Oldest,
        1..=4 => Start::Time(at(1) % 16),
        _ => Start::Live {
            min: (at(1) % 3 > 0).then(|| TICK * (at(1) % 3) as u32),
            max: (at(4) % 5 > 0).then(|| TICK * (at(4) % 5) as u32),
        },
    };
    Range {
        start,
        end: (at(2) % 8 > 0).then_some(at(2) % 20),
        priority: (at(3) % 3) as i8 - 1,
        order: if at(3) % 8 < 4 {
            Order::Ascending
        } else {
            Order::Descending
        },
    }
}

pub fn trace(bytes: &[u8]) -> Vec<u8> {
    let at = |index: usize| bytes.get(index).map_or(0, |it| u64::from(*it));
    let mut words = Vec::new();
    let mut tell = |word: u64| words.extend_from_slice(&word.to_le_bytes());
    let some = |it: Option<u64>| it.map_or(0, |it| it + 1);
    let ticks = |it: Duration| it.as_millis() as u64;
    let info = Arc::new(broadcast::Info::default());
    let track = Producer::new(
        info,
        "asked".to_string(),
        Info::timed().with_timescale(Timescale::MILLI),
    );
    let mut readers: Vec<Option<super::Subscriber>> = Vec::new();
    let mut step = 0;
    while step < bytes.len() {
        let (op, which) = (at(step), at(step + 1) as usize);
        let mut asked = Subscription::default().with_ranges([read(bytes, step + 2)]);
        if op % 4 == 3 {
            asked.ranges.push(read(bytes, step + 7));
        }
        step += 12;
        let place = which % readers.len().max(1);
        if op % 8 == 0 || op % 8 == 3 || readers.is_empty() {
            readers.push(Some(track.subscribe(asked)));
        } else if op % 8 < 3 {
            readers[place] = None;
        } else if let Some(reader) = &mut readers[place] {
            reader.update(asked).unwrap();
        }
        let sum = track.subscription();
        tell(1000);
        let mut ranges = sum.as_ref().map_or(Vec::new(), |it| it.ranges.clone());
        // Ours are in the order in which they go first.
        ranges.sort_by_key(|it| {
            let end = it.end.unwrap_or(u64::MAX);
            let place = match it.start {
                Start::Oldest => (0, end, None),
                Start::Time(start) => (1, start, None),
                Start::Live { min, .. } => (2, 0, Some((min, end))),
            };
            (
                std::cmp::Reverse(it.priority),
                std::cmp::Reverse(it.order),
                place,
            )
        });
        tell(ranges.len() as u64);
        for it in &ranges {
            match it.start {
                Start::Oldest => tell(1),
                Start::Time(start) => {
                    tell(2);
                    tell(start);
                }
                Start::Live { min, max } => {
                    tell(3);
                    tell(some(min.map(ticks)));
                    tell(some(max.map(ticks)));
                }
            }
            tell(some(it.end));
            tell((i64::from(it.priority) + 128) as u64);
            tell(u64::from(it.order == Order::Descending));
        }
        tell(match sum.map(|it| it.widest()) {
            None => 1,
            Some(Duration::MAX) => 0,
            Some(widest) => ticks(widest) + 1,
        });
    }
    words
}
