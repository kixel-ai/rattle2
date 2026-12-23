//! What the cache evicts, compared with a plain model of moq's policy that sums over all groups again each time. The
//! proofs say nothing about which groups go, only that kept ones don't.

use rattle_slab::{Cache, GroupId};
use std::collections::VecDeque;

const GROUP: u64 = 96;
const PIECE: u64 = 12;
const SETTLE: u64 = 256 * 1024;

#[derive(Default)]
struct Group {
    track: usize,
    is_live: bool,
    is_edge: bool,
    is_closed: bool,
    pins: u64,
    cost: u64,
    stamp: u64,
}

impl Group {
    fn is_kept(&self) -> bool {
        self.is_edge || self.pins > 0
    }
}

#[derive(Default)]
struct Track {
    is_closed: bool,
    edge: Option<usize>,
    order: VecDeque<usize>,
    debt: u64,
    written: u64,
}

#[derive(Default)]
struct Model {
    capacity: u64,
    tick: u64,
    groups: Vec<Group>,
    tracks: Vec<Track>,
}

impl Model {
    fn used(&self) -> u64 {
        self.groups
            .iter()
            .filter(|it| it.is_live)
            .map(|it| it.cost)
            .sum()
    }

    fn kept(&self) -> u64 {
        self.groups
            .iter()
            .filter(|it| it.is_live && it.is_kept())
            .map(|it| it.cost)
            .sum()
    }

    /// Of the stamps of what may be evicted.
    fn average(&self) -> Option<u64> {
        let stamps: Vec<u64> = self
            .groups
            .iter()
            .filter(|it| it.is_live && !it.is_kept())
            .map(|it| it.stamp)
            .collect();
        stamps.iter().sum::<u64>().checked_div(stamps.len() as u64)
    }

    fn owes(&self) -> u64 {
        self.used()
            .saturating_sub(self.capacity.max(self.kept()))
            .min(self.used() - self.kept())
    }

    fn evict(&mut self, group: usize) -> u64 {
        let it = &mut self.groups[group];
        if !it.is_live || it.is_kept() {
            return 0;
        }
        it.is_live = false;
        it.cost
    }

    fn begin(&mut self, track: usize) -> bool {
        if self.tracks[track].is_closed {
            return false;
        }
        let group = self.groups.len();
        let stamp = self.tick * 4;
        self.groups.push(Group {
            track,
            is_live: true,
            is_edge: true,
            cost: GROUP,
            stamp,
            ..Group::default()
        });
        if let Some(before) = self.tracks[track].edge.replace(group) {
            self.tracks[track].order.push_back(before);
            self.groups[before].is_edge = false;
        }
        self.tracks[track].written += GROUP;
        self.settle(track);
        true
    }

    fn push(&mut self, group: usize, len: u64) -> bool {
        let it = &mut self.groups[group];
        if !it.is_live {
            return false;
        }
        it.cost += len + PIECE;
        it.stamp = it.stamp.max(self.tick * 4 + 1);
        let track = it.track;
        self.tracks[track].written += len + PIECE;
        if self.tracks[track].written >= SETTLE {
            self.settle(track);
        }
        true
    }

    fn settle(&mut self, track: usize) {
        let average = self.average();
        let next = self.tracks[track].order.front().map(|it| &self.groups[*it]);
        let is_stale =
            next.is_some_and(|it| it.is_live && average.is_some_and(|average| it.stamp <= average));
        let written = std::mem::take(&mut self.tracks[track].written);
        let (used, target) = (self.used(), self.capacity.max(self.kept()));
        let debt = if used <= target {
            0
        } else {
            let accrued = written * used / target.max(1);
            (self.tracks[track].debt + accrued * if is_stale { 2 } else { 1 })
                .min(used - self.kept())
        };
        self.tracks[track].debt = self.pay(track, debt, written * 2, 4, false).0;
    }

    /// Returns the debt that is left, and what was paid.
    fn pay(
        &mut self,
        track: usize,
        mut debt: u64,
        cap: u64,
        mut scan: usize,
        is_shrink: bool,
    ) -> (u64, u64) {
        let average = self.average().unwrap_or(0);
        let mut paid = 0;
        for _ in 0..self.tracks[track].order.len() {
            if debt == 0 || paid >= cap || scan == 0 {
                break;
            }
            let order = &mut self.tracks[track].order;
            let group = order.pop_front().expect("an entry");
            let it = &self.groups[group];
            if !it.is_live {
                continue;
            }
            scan -= 1;
            if it.is_kept() || it.stamp > average {
                order.push_back(group);
            } else if it.cost > debt && !is_shrink {
                order.push_front(group);
                break;
            } else {
                let freed = self.evict(group);
                debt = debt.saturating_sub(freed);
                paid += freed;
            }
        }
        (debt, paid)
    }

    fn resize(&mut self, capacity: u64) {
        self.capacity = capacity;
        let mut payers = self.tracks.len() as u64;
        while payers > 0 && self.owes() > 0 {
            let share = self.owes().div_ceil(payers);
            payers = 0;
            for track in 0..self.tracks.len() {
                let owed = self.owes().min(share);
                if self.pay(track, owed, owed, usize::MAX, true).1 > 0 {
                    payers += 1;
                }
            }
        }
    }

    fn close(&mut self, track: usize) {
        self.tracks[track].is_closed = true;
        self.tracks[track].edge = None;
        self.tracks[track].order.clear();
        for group in 0..self.groups.len() {
            if self.groups[group].track == track {
                self.groups[group].is_edge = false;
                self.groups[group].is_closed = true;
                self.evict(group);
            }
        }
    }

    /// All of it at once, as when `scan` is at least the number of slots.
    fn expire(&mut self, since: u64) -> u32 {
        let mut gone = 0;
        for group in 0..self.groups.len() {
            if self.groups[group].stamp < since * 4 && self.evict(group) > 0 {
                gone += 1;
            }
        }
        gone
    }
}

/// Numbers that look random, the same in each run.
struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) as usize % limit
    }
}

fn run(seed: u64, steps: usize, largest: usize) -> usize {
    let mut random = Random((seed + 1).wrapping_mul(0x9e3779b97f4a7c15));
    let capacity = 20 * largest as u64;
    let mut cache = Cache::new(2 * largest as u32, 100_000, capacity);
    let mut model = Model {
        capacity,
        ..Model::default()
    };
    let mut ids: Vec<GroupId> = Vec::new();
    let mut bytes: Vec<Vec<Vec<u8>>> = Vec::new();
    for _ in 0..4 {
        cache.open().expect("a track");
        model.tracks.push(Track::default());
    }
    let mut evicted = 0;
    for step in 0..steps {
        // Mostly the newest ones.
        let picked = (!ids.is_empty()).then(|| ids.len() - 1 - random.below(ids.len().min(12)));
        match (random.below(20), picked) {
            (0..5, _) | (_, None) => {
                let track = random.below(4);
                let id = cache.begin(track as u32);
                assert_eq!(id.is_some(), model.begin(track));
                if let Some(id) = id {
                    ids.push(id);
                    bytes.push(Vec::new());
                }
            }
            (5..12, Some(group)) => {
                let frame = vec![step as u8; random.below(largest)];
                let is_pushed = cache.push(ids[group], &frame);
                assert_eq!(is_pushed, model.push(group, frame.len() as u64));
                if is_pushed {
                    bytes[group].push(frame);
                }
            }
            (12, Some(group)) => {
                cache.touch(ids[group]);
                let it = &mut model.groups[group];
                it.stamp = it.stamp.max(model.tick * 4 + 2);
            }
            (13, Some(group)) => {
                let is_live = model.groups[group].is_live;
                assert_eq!(cache.pin(ids[group]), is_live);
                model.groups[group].pins += u64::from(is_live);
            }
            (14 | 15, Some(_)) => {
                // Else pins only pile up.
                if let Some(group) = model.groups.iter().position(|it| it.is_live && it.pins > 0) {
                    cache.unpin(ids[group]);
                    model.groups[group].pins -= 1;
                    if model.groups[group].is_closed {
                        model.evict(group);
                    }
                }
            }
            (16 | 17, _) => {
                model.tick += random.below(3) as u64;
                cache.advance(model.tick);
            }
            (18, _) if random.below(4) == 0 => {
                let since = model.tick.saturating_sub(random.below(20) as u64);
                assert_eq!(cache.expire(since, ids.len() as u32), model.expire(since));
            }
            (18, _) if random.below(8) == 0 => {
                let track = random.below(4);
                // One stays, so that writes go on.
                if track > 0 {
                    cache.close(track as u32);
                    model.close(track);
                }
            }
            (18, _) => {}
            (_, _) => {
                let capacity = (random.below(40) * largest) as u64;
                cache.resize(capacity);
                model.resize(capacity);
            }
        }
        assert_eq!(
            (cache.used(), cache.kept()),
            (model.used(), model.kept()),
            "seed {seed}, step {step}"
        );
        for (group, id) in ids.iter().enumerate() {
            let is_live = model.groups[group].is_live;
            assert_eq!(
                cache.frame(*id, 0).is_some(),
                is_live,
                "seed {seed}, step {step}, group {group}"
            );
        }
    }
    for (group, id) in ids.iter().enumerate() {
        if !model.groups[group].is_live {
            evicted += 1;
            continue;
        }
        for (index, frame) in bytes[group].iter().enumerate() {
            assert_eq!(
                rattle_slab::frame_bytes(&cache, *id, index as u32).as_deref(),
                Some(&frame[..])
            );
        }
    }
    evicted
}

#[test]
fn evicts_what_the_model_does() {
    let (seeds, steps) = if cfg!(miri) { (2, 150) } else { (100, 600) };
    let evicted: usize = (0..seeds).map(|seed| run(seed, steps, 200)).sum();
    assert!(evicted > seeds as usize * 10, "only {evicted} went");
}

/// So large that a track also pays between its groups.
#[test]
#[cfg_attr(miri, ignore = "too many bytes")]
fn large_groups_pay_between() {
    let evicted: usize = (0..5).map(|seed| run(seed, 400, 100_000)).sum();
    assert!(evicted > 50, "only {evicted} went");
}

/// Writes alone keep the cache near its capacity, though each looks at only 4 groups.
#[test]
fn writes_keep_it_near_the_capacity() {
    const CAPACITY: u64 = 100_000;
    let mut cache = Cache::new(4096, 1000, CAPACITY);
    let tracks: Vec<u32> = (0..8).map(|_| cache.open().expect("a track")).collect();
    let groups = if cfg!(miri) { 300 } else { 3000 };
    let mut most = 0;
    for step in 0..groups {
        cache.advance(step);
        let group = cache.begin(tracks[step as usize % 8]).expect("a group");
        for _ in 0..4 {
            assert!(cache.push(group, &[1; 250]));
        }
        most = most.max(cache.used());
    }
    assert!(most > CAPACITY, "nothing had to go");
    // What each track writes between two payments may be on top.
    assert!(
        most < CAPACITY + 8 * 2 * (GROUP + 4 * (250 + PIECE)),
        "{most}"
    );
}
