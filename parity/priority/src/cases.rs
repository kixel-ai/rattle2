//! A script that opens, closes and steers streams, and the benchmark's. `lib.rs` compiles them against moq-net's queue and ours.
//! `rattle/moq_priority/src/cases.rt` does the same as `queue_cases` within Rattle, so all three give one hash.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::{Poll, Wake, Waker};

use super::kio::Waiter;
use super::priority::{Priority, PriorityHandle, PriorityQueue, group, in_group, recv_group};
use super::track::Order;

struct Woken(AtomicU64);

impl Wake for Woken {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}

struct Stream {
    handle: PriorityHandle,
    woken: Arc<Woken>,
    waiter: Waiter,
}

impl Stream {
    fn new(queue: &PriorityQueue, priority: Priority) -> Self {
        let woken = Arc::new(Woken(AtomicU64::new(0)));
        let waiter = Waiter::new(Waker::from(woken.clone()));
        let mut handle = queue.insert(priority);
        handle.watch(&waiter);
        Self {
            handle,
            woken,
            waiter,
        }
    }
}

fn fold(hash: u64, word: u64) -> u64 {
    (hash ^ word).wrapping_mul(0x100000001b3)
}

fn order(byte: u8) -> Order {
    if byte & 1 == 0 {
        Order::Descending
    } else {
        Order::Ascending
    }
}

fn rank(track: u8, group: u8) -> Priority {
    Priority::new(track as i8, u64::from(group % 4), u64::from(group / 4))
        .with_publisher((track % 3) as i8 - 1)
        .with_order(order(group / 4))
        .with_start(u64::from(track % 2))
}

/// Does what the bytes say, three at a time, and hashes each rank and wake that comes of it.
pub fn queue_cases(bytes: &[u8]) -> u64 {
    let queue = PriorityQueue::default();
    let mut streams: Vec<Stream> = Vec::new();
    let mut hash = 0xcbf29ce484222325;
    for step in bytes.chunks_exact(3) {
        let &[what, track, group_key] = step else {
            break;
        };
        match what % 8 {
            0..=2 => streams.push(Stream::new(&queue, rank(track, group_key))),
            // Enough of these overflow the 255 places.
            3 => {
                for more in 0..50 {
                    let priority = rank(track.wrapping_add(more), group_key.wrapping_mul(more));
                    streams.push(Stream::new(&queue, priority));
                }
            }
            _ if streams.is_empty() => {}
            4 => {
                let at = track as usize % streams.len();
                streams.swap_remove(at);
            }
            5 => {
                let at = track as usize * 3 % streams.len();
                let rank = streams[at].handle.steer(group_key as i8, order(what / 8));
                hash = fold(hash, u64::from(rank));
            }
            6 => {
                let at = track as usize * 3 % streams.len();
                hash = fold(hash, u64::from(streams[at].handle.send_order()));
            }
            _ => {
                let at = track as usize * 3 % streams.len();
                let stream = &mut streams[at];
                hash = match stream.handle.poll_next(&stream.waiter) {
                    Poll::Ready(rank) => fold(hash, u64::from(rank)),
                    Poll::Pending => fold(hash, 256),
                };
            }
        }
        let key = u64::from(track).wrapping_mul(0x0123_4567_89ab_cdef);
        hash = fold(
            hash,
            in_group(key, u64::from(what % 2), order(group_key)) as u64,
        );
        hash = fold(hash, recv_group(track as i8, key, order(group_key)) as u64);
        hash = fold(hash, group(track as i8, group_key as i8) as u64);
    }
    for stream in &mut streams {
        hash = fold(hash, u64::from(stream.handle.current()));
        hash = fold(hash, stream.woken.0.load(Ordering::Relaxed));
    }
    hash
}

/// A session with this many group streams at once, on four tracks: each step opens the next group and closes the oldest
/// stream, and each eighth raises a stream's priority. If `again`, whoever is woken waits again, as a session's streams do.
pub fn churn(streams: usize, steps: u64, again: bool) -> u64 {
    let queue = PriorityQueue::default();
    let mut open = std::collections::VecDeque::new();
    let mut hash = 0;
    for step in 0..steps {
        let track = step % 4;
        open.push_back(Stream::new(
            &queue,
            Priority::new(track as i8, track, step / 4),
        ));
        if open.len() > streams {
            open.pop_front();
        }
        if step % 8 == 0
            && let Some(at) = step.checked_rem(open.len() as u64)
            && let Some(stream) = open.get_mut(at as usize)
        {
            let rank = stream.handle.steer((step % 100) as i8, Order::Descending);
            hash = fold(hash, u64::from(rank));
        }
        if let Some(newest) = open.back_mut() {
            hash = fold(hash, u64::from(newest.handle.current()));
        }
        if again {
            for stream in &mut open {
                if stream.woken.0.swap(0, Ordering::Relaxed) != 0 {
                    hash = fold(hash, u64::from(stream.handle.watch(&stream.waiter)));
                }
            }
        }
    }
    hash
}
