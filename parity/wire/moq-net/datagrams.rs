//! What `rattle/track_datagrams/src/script.rt` does, with moq-net's own datagram track. `../fetch.sh` makes this a module of
//! `model/datagram.rs`.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::Poll;
use std::time::Duration;

use super::super::clock::Captured;
use super::{Consumer, Datagram, Info, Producer};
use crate::{Error, Timestamp, stats};

/// So many of the things that a reader finds.
fn drain(reader: &mut Consumer, most: u64, tell: &mut impl FnMut(u64, u64)) {
    let waiter = kio::Waiter::noop();
    for _ in 0..most {
        match reader.poll_recv(&waiter) {
            Poll::Ready(Ok(Some(datagram))) => {
                tell(1, datagram.timestamp.value());
                tell(
                    datagram.payload.len() as u64,
                    datagram.payload.first().map_or(0, |it| u64::from(*it)),
                );
                continue;
            }
            Poll::Ready(Ok(None)) => tell(7, 0),
            Poll::Ready(Err(_)) => tell(8, 0),
            Poll::Pending => tell(6, 0),
        }
        return;
    }
}

pub fn trace(bytes: &[u8]) -> Vec<u8> {
    let at = |index: usize| bytes.get(index).map_or(0, |it| u64::from(*it));
    let mut words = Vec::new();
    let mut tell = |word: u64, more: u64| {
        words.extend_from_slice(&word.to_le_bytes());
        words.extend_from_slice(&more.to_le_bytes());
    };
    let mut track = Producer::new("datagrams".into(), Some(Info::default()));
    // Only the script moves the time.
    let (now, start) = (Arc::new(AtomicU64::new(0)), kio::clock::now());
    let clock = now.clone();
    track.state.lock().clock = Captured(Box::new(move || {
        start.saturating_add(Duration::from_millis(clock.load(Ordering::Relaxed)))
    }));
    let mut readers: Vec<Option<Consumer>> = Vec::new();
    let mut step = 0;
    while step < bytes.len() {
        let (op, more) = (at(step), at(step + 1));
        step += 2;
        tell(op, more);
        let count = readers.len();
        let which = more as usize % count.max(1);
        match op % 16 {
            0..=3 => {
                let len = if op % 16 == 3 { more * 256 } else { more % 8 };
                let payload = bytes::Bytes::from(vec![(step % 251) as u8; len as usize]);
                let sent = track.write(Datagram {
                    timestamp: Timestamp::unscaled(step as u64),
                    payload,
                });
                tell(20, sent.is_ok().into());
            }
            4 | 5 if count < 8 => {
                let weak = track.weak();
                readers.push(match more % 4 {
                    0 => weak.observe(stats::Scope::default()),
                    priority => weak
                        .try_consume(stats::Scope::default(), true)
                        .map(|mut it| {
                            it.set_priority(priority as i8 - 2);
                            it
                        }),
                });
            }
            6 => {
                now.fetch_add(more % 32, Ordering::Relaxed);
            }
            7 if count > 0 => {
                if let Some(reader) = &mut readers[which] {
                    reader.set_priority((more / 16) as i8 - 8);
                }
            }
            8 if count > 0 => readers[which] = None,
            9 if more % 8 == 0 => track.clone().finish(),
            10 if more % 8 == 0 => track.clone().abort(Error::Closed),
            11..=15 if count > 0 => {
                if let Some(reader) = &mut readers[which] {
                    drain(reader, more / 32 + 1, &mut tell);
                }
            }
            _ => {}
        }
        tell(
            21,
            track
                .priority()
                .map_or(0, |it| (i64::from(it) + 129) as u64),
        );
    }
    drop(readers);
    tell(22, track.state.lock().held.get_mut().bytes as u64);
    words
}
