//! Real threads publish and read at once. The writer is one thread, and each worker another, which sleeps until its wake.
#![cfg(not(target_family = "wasm"))]

use fanout::{Alarm, Message, Polled, Publisher, Subscription};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread::{self, Thread};
use std::time::Duration;

const READERS: usize = 3;

fn messages() -> u64 {
    if cfg!(miri) { 60 } else { 20_000 }
}

fn payload(seq: u64) -> Vec<u8> {
    seq.to_le_bytes().repeat(1 + seq as usize % 3)
}

struct Reader {
    real: Subscription,
    read: u64,
    next: u64,
    /// Kept while the log evicts them.
    held: Vec<Message>,
}

impl Reader {
    fn new(real: Subscription) -> Reader {
        Reader {
            real,
            read: 0,
            next: 0,
            held: Vec::new(),
        }
    }

    /// Reads all there is, and says whether that is all there will be.
    fn drain(&mut self) -> bool {
        loop {
            match self.real.poll(self.next) {
                Polled::Message(it) => {
                    let seq = it.seq();
                    assert!(seq >= self.next, "{seq} came again");
                    assert_eq!((it.group(), it.time()), (seq * 2, seq));
                    assert_eq!(it.route(), seq / 1000);
                    assert_eq!(it.payload(), payload(seq));
                    self.next = seq + 1;
                    self.read += 1;
                    if seq % 50 == 0 {
                        self.held.push(it);
                    }
                }
                Polled::Empty => return false,
                Polled::Closed => return true,
            }
        }
    }

    fn passed(&self) -> u64 {
        self.read + self.real.missed() + self.real.expired()
    }
}

fn work(alarm: &Alarm, readers: &mut [Reader]) {
    loop {
        alarm.take();
        let closed: Vec<bool> = readers.iter_mut().map(Reader::drain).collect();
        if closed.iter().all(|&it| it) {
            break;
        }
        // Only a wake ends this, so a lost one would hang the test.
        thread::park();
    }
}

fn run(capacity: usize, workers: usize) {
    let messages = messages();
    let mut publisher = Publisher::new(capacity, u64::MAX).expect("not 0");
    let log = publisher.log();
    let joined = AtomicU64::new(0);
    thread::scope(|scope| {
        let mut threads: Vec<Thread> = Vec::new();
        for worker in 0..workers {
            let (log, joined) = (log.share(), &joined);
            let handle = scope.spawn(move || {
                let alarm = log.alarm(worker as u64);
                let mut readers: Vec<Reader> =
                    (0..READERS).map(|_| Reader::new(log.subscribe())).collect();
                joined.fetch_add(1, Ordering::Release);
                work(&alarm, &mut readers);
                for reader in &readers {
                    assert_eq!(reader.next, messages, "it didn't see the last one");
                    assert_eq!(reader.passed(), messages);
                    if capacity as u64 >= messages {
                        assert_eq!(reader.read, messages);
                    }
                    for it in &reader.held {
                        assert_eq!(it.payload(), payload(it.seq()));
                    }
                }
            });
            threads.push(handle.thread().clone());
        }
        while joined.load(Ordering::Acquire) < workers as u64 {
            thread::yield_now();
        }
        let mut wake = |worker: u64| threads[worker as usize].unpark();
        for seq in 0..messages {
            if seq % 1000 == 0 && seq > 0 {
                publisher.switch().expect("few routes");
            }
            let done = publisher.publish(seq / 1000, seq * 2, seq, payload(seq), &mut wake);
            assert_eq!(done.ok(), Some(seq));
        }
        publisher.close(&mut wake);
        // Readers may be far from done, and still get the rest.
        drop(publisher);
    });
}

/// Keeps so little that readers are often behind what is evicted.
#[test]
fn threads_read_what_is_evicted() {
    run(1, 2);
    run(40, 4);
}

/// Keeps everything, so nobody misses anything.
#[test]
fn threads_miss_nothing() {
    run(messages() as usize, 4);
}

/// Threads that join, read and leave while another publishes.
#[test]
fn threads_join_and_leave() {
    let messages = messages();
    let mut publisher = Publisher::new(5, u64::MAX).expect("not 0");
    let log = publisher.log();
    thread::scope(|scope| {
        for worker in 0..3 {
            let log = log.share();
            scope.spawn(move || {
                loop {
                    let alarm = log.alarm(worker);
                    alarm.take();
                    let mut reader = Reader::new(match worker {
                        0 => log.subscribe_live(),
                        _ => log.subscribe(),
                    });
                    if reader.drain() {
                        break;
                    }
                }
            });
        }
        for seq in 0..messages {
            let route = publisher.route();
            assert_eq!(route, seq / 1000);
            let done = publisher.publish(route, seq * 2, seq, payload(seq), &mut |_| {});
            assert_eq!(done.ok(), Some(seq));
            if seq % 1000 == 999 {
                publisher.switch().expect("few routes");
            }
            if seq % 100 == 0 {
                thread::sleep(Duration::ZERO);
            }
        }
        publisher.close(&mut |_| {});
    });
}
