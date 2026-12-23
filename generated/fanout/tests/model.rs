//! Compares the log with one that keeps every message forever, and works out from its rules what each reader has to see.

use fanout::{Log, Polled, Publisher, Refused, Subscription};

struct Random(u64);

impl Random {
    /// SplitMix64.
    fn below(&mut self, end: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut it = self.0;
        it = (it ^ (it >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        it = (it ^ (it >> 27)).wrapping_mul(0x94d049bb133111eb);
        (it ^ (it >> 31)) % end
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Entry {
    group: u64,
    route: u64,
    time: u64,
    payload: Vec<u8>,
}

struct Model {
    capacity: usize,
    max_age: u64,
    all: Vec<Entry>,
    /// The position of the oldest that is kept.
    oldest: usize,
    route: u64,
    is_closed: bool,
}

struct Reader {
    real: Subscription,
    at: usize,
    missed: u64,
    expired: u64,
}

impl Model {
    /// Once closed, readers get whatever is left.
    fn evict(&mut self, now: u64) {
        if self.is_closed {
            return;
        }
        while let Some(it) = self.all.get(self.oldest)
            && now.saturating_sub(it.time) > self.max_age
        {
            self.oldest += 1;
        }
    }

    fn refuses(&self, route: u64, group: u64) -> Option<Refused> {
        if self.is_closed {
            Some(Refused::Shut)
        } else if route != self.route {
            Some(Refused::Stale)
        } else if self
            .all
            .last()
            .is_some_and(|it| it.route == route && group <= it.group)
        {
            Some(Refused::Repeated)
        } else {
            None
        }
    }

    fn publish(&mut self, mut entry: Entry) {
        entry.time = entry.time.max(self.all.last().map_or(0, |it| it.time));
        self.evict(entry.time);
        if self.all.len() - self.oldest == self.capacity {
            self.oldest += 1;
        }
        self.all.push(entry);
    }

    fn read(&self, reader: &mut Reader, now: u64) -> Option<(usize, Entry)> {
        if reader.at < self.oldest {
            reader.missed += (self.oldest - reader.at) as u64;
            reader.at = self.oldest;
        }
        while let Some(it) = self.all.get(reader.at) {
            reader.at += 1;
            if now.saturating_sub(it.time) <= self.max_age {
                return Some((reader.at - 1, it.clone()));
            }
            reader.expired += 1;
        }
        None
    }
}

/// How often each of these came up, so that the test can't pass by missing them.
#[derive(Debug, Default)]
struct Reached {
    read: u64,
    lags: u64,
    expired: u64,
    refused: u64,
    closed: u64,
    /// Messages that were read after the close.
    tail: u64,
    /// Publishers that went while the log lived on.
    dropped: u64,
}

/// Has the reader read up to this many, and compares each with the model.
fn read_some(model: &Model, reader: &mut Reader, count: u64, now: u64, reached: &mut Reached) {
    for _ in 0..count {
        let missed = reader.missed;
        let expected = model.read(reader, now);
        let real = match reader.real.poll(now) {
            Polled::Message(it) => {
                reached.read += 1;
                let entry = Entry {
                    group: it.group(),
                    route: it.route(),
                    time: it.time(),
                    payload: it.payload().to_vec(),
                };
                Some((it.seq() as usize, entry))
            }
            Polled::Empty => {
                assert!(!model.is_closed);
                None
            }
            Polled::Closed => {
                assert!(model.is_closed);
                reached.closed += 1;
                None
            }
        };
        assert_eq!(real, expected);
        let counts = (reader.real.missed(), reader.real.expired());
        assert_eq!(counts, (reader.missed, reader.expired));
        reached.lags += u64::from(reader.missed - missed >= 64);
        reached.tail += u64::from(model.is_closed && real.is_some());
    }
    reached.expired += reader.expired;
}

fn run(seed: u64, steps: u64, reached: &mut Reached) {
    let mut random = Random(seed);
    let capacity = [1, 2, 31, 32, 33, 64, 200][random.below(7) as usize];
    let max_age = [3, 30, 10_000][random.below(3) as usize];
    let mut kept = Publisher::new(capacity, max_age);
    let log: Log = kept.as_ref().expect("not 0").log();
    let mut model = Model {
        capacity,
        max_age,
        all: Vec::new(),
        oldest: 0,
        route: 0,
        is_closed: false,
    };
    let mut readers: Vec<Reader> = Vec::new();
    let mut now = 0;
    for step in 0..steps {
        now += random.below(2) * random.below(3);
        let what = random.below(16);
        if what == 11 && model.is_closed && random.below(4) == 0 {
            // Readers still get what is left.
            reached.dropped += u64::from(kept.take().is_some());
        }
        let Some(publisher) = &mut kept else {
            if !readers.is_empty() {
                let at = random.below(readers.len() as u64) as usize;
                read_some(&model, &mut readers[at], random.below(40), now, reached);
            }
            continue;
        };
        match what {
            0..=5 => {
                // Now and then many, so that readers fall whole segments behind.
                for _ in 0..[1, 1, 1, 90][random.below(4) as usize] {
                    let route = model.route.wrapping_sub(u64::from(random.below(9) == 0));
                    let last = model.all.last().map_or(0, |it| it.group);
                    let group = last + random.below(9);
                    // A new route's groups may start over.
                    let group = if random.below(4) == 0 {
                        random.below(9)
                    } else {
                        group
                    };
                    let payload: Vec<u8> = (0..random.below(5)).map(|it| it as u8).collect();
                    let done = publisher.publish(route, group, now, payload.clone(), &mut |_| {});
                    match (done, model.refuses(route, group)) {
                        (Ok(seq), None) => {
                            assert_eq!(seq, model.all.len() as u64);
                            model.publish(Entry {
                                group,
                                route,
                                time: now,
                                payload,
                            });
                        }
                        (Err(why), Some(expected)) => {
                            assert_eq!(why as u8, expected as u8);
                            reached.refused += 1;
                        }
                        (done, _) => panic!("step {step} of {seed}: {}", done.is_ok()),
                    }
                }
            }
            6 => {
                model.route += 1;
                assert_eq!(publisher.switch(), Some(model.route));
            }
            7 => {
                publisher.expire(now);
                model.evict(now);
            }
            8 if readers.len() < 6 => readers.push(Reader {
                real: log.subscribe(),
                at: model.oldest,
                missed: 0,
                expired: 0,
            }),
            9 if readers.len() < 6 => readers.push(Reader {
                real: log.subscribe_live(),
                at: model.all.len(),
                missed: 0,
                expired: 0,
            }),
            10 if random.below(20) == 0 => {
                publisher.close(&mut |_| {});
                model.is_closed = true;
            }
            11 if !readers.is_empty() => {
                readers.swap_remove(random.below(readers.len() as u64) as usize);
            }
            _ if !readers.is_empty() => {
                let at = random.below(readers.len() as u64) as usize;
                read_some(&model, &mut readers[at], random.below(40), now, reached);
            }
            _ => {}
        }
    }
}

#[test]
fn a_simple_log_agrees() {
    let (seeds, steps) = if cfg!(miri) { (3, 120) } else { (400, 400) };
    let mut reached = Reached::default();
    for seed in 0..seeds {
        run(seed, steps, &mut reached);
    }
    let Reached {
        read,
        lags,
        expired,
        refused,
        closed,
        tail,
        dropped,
    } = reached;
    if !cfg!(miri) {
        assert!(
            [read, lags, expired, refused, closed, tail, dropped]
                .iter()
                .all(|&it| it > 100)
        );
    }
}
