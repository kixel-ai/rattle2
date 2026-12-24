//! What `rattle/moq_model/src/facade.rt` has, for moq-net's own model. `../patch.sh` makes this a module of `model`, whose
//! parts it can then call.

use std::borrow::Cow;
use std::ops::{Range, RangeInclusive};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Poll, Wake, Waker};
use std::time::Duration;

use bytes::Buf;
use hashbrown::HashSet;
use kio::{Waiter, WaiterList};
use rangemap::RangeSet;

use super::bytes::IntoBytes;
use super::delivered::Delivered;
use super::expiry::Wakes;
use super::frame::Payload;
use super::ordered::Ordered;
use super::pace::{Pace, Reading};
use super::record::{Beside, Gap, Pending, Record, Report, SkipEnd, SkipLookup, Standing};
use super::skipped::Skipped;
use super::skips::Skips;
use super::slots::Slots;
use super::subscription::{Budget, Cover};
use super::track::Hole;
use super::weak_cache::{WeakCache, WeakEntry};
use super::{Timestamp, cache, clock, flate, frame, group, pace, record, skips};
use crate::clock::Instant;
use crate::transport::ReceiveWindow;
use crate::util::{ById, WindowMap};
use crate::util::{Idle, Later, Learning, QueueWake, TaskSet, Tasks, TasksWeak};

fn name(key: u8) -> Vec<u8> {
    vec![key; usize::from(key % 5) + 1]
}

/// The runs that end before a number, from those that end at one.
fn exclusive(runs: impl IntoIterator<Item = RangeInclusive<u64>>) -> Vec<Range<u64>> {
    let runs = runs.into_iter();
    runs.map(|run| *run.start()..run.end().saturating_add(1))
        .collect()
}

// ---- Small collections

pub struct Table(Ordered<Vec<u8>, u64>);

impl Table {
    pub fn new(_: u64, _: u64) -> Self {
        Self(Ordered::default())
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn insert(&mut self, key: u8, value: u64, front: bool) -> Option<u64> {
        match front {
            true => self.0.insert_front(name(key), value),
            false => self.0.insert(name(key), value),
        }
    }

    pub fn remove(&mut self, key: u8) -> Option<u64> {
        self.0.remove(&name(key))
    }

    pub fn get(&self, key: u8) -> Option<u64> {
        self.0.get(&name(key)).copied()
    }

    pub fn set(&mut self, key: u8, value: u64) -> bool {
        self.0.get_mut(&name(key)).map(|it| *it = value).is_some()
    }

    pub fn pop(&mut self) -> Option<(u64, u64)> {
        let (key, value) = self.0.pop_front()?;
        Some((key[0].into(), value))
    }

    pub fn all(&self) -> Vec<(u64, u64)> {
        self.0
            .iter()
            .map(|(key, value)| (key[0].into(), *value))
            .collect()
    }
}

#[derive(Default)]
struct Known {
    closed: HashSet<u64>,
    live: HashSet<u64>,
}

#[derive(Clone)]
struct Handle(u64, Arc<Mutex<Known>>);

impl WeakEntry for Handle {
    fn is_closed(&self) -> bool {
        self.1.lock().unwrap().closed.contains(&self.0)
    }

    fn is_live(&self) -> bool {
        self.1.lock().unwrap().live.contains(&self.0)
    }

    fn same_channel(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

pub struct Handles {
    cache: WeakCache<Vec<u8>, Handle>,
    known: Arc<Mutex<Known>>,
}

impl Handles {
    pub fn new(_: u64, _: u64) -> Self {
        Self {
            cache: WeakCache::default(),
            known: Arc::default(),
        }
    }

    pub fn state(&mut self, handle: u64, closed: bool, live: bool) {
        let mut known = self.known.lock().unwrap();
        let known = &mut *known;
        for (is, set) in [(closed, &mut known.closed), (live, &mut known.live)] {
            match is {
                true => set.insert(handle),
                false => set.remove(&handle),
            };
        }
    }

    pub fn len(&self) -> usize {
        self.cache.len()
    }

    pub fn insert(&mut self, key: u8, handle: u64) -> Option<u64> {
        let handle = Handle(handle, self.known.clone());
        Some(self.cache.insert(name(key), handle)?.0)
    }

    pub fn get(&self, key: u8) -> Option<u64> {
        Some(self.cache.get(&name(key))?.0)
    }

    pub fn contains(&self, key: u8) -> bool {
        self.cache.contains_key(&name(key))
    }

    pub fn remove(&mut self, key: u8) -> Option<u64> {
        Some(self.cache.remove(&name(key))?.0)
    }

    pub fn remove_if(&mut self, key: u8, handle: u64) -> Option<u64> {
        Some(self.cache.remove_if(&name(key), |it| it.0 == handle)?.0)
    }
}

#[derive(Default)]
pub struct Shelf(Slots<u64>);

impl Shelf {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn insert(&mut self, value: u64) -> u64 {
        self.0.insert(value)
    }

    pub fn remove(&mut self, key: u64) -> Option<u64> {
        self.0.remove(key)
    }

    pub fn get(&self, key: u64) -> Option<u64> {
        self.0.get(key).copied()
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn all(&self) -> Vec<u64> {
        self.0.values().copied().collect()
    }
}

#[derive(Default)]
pub struct Few(ById<u64>);

impl Few {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn insert(&mut self, id: u64, value: u64) -> Option<u64> {
        self.0.insert(id, value)
    }

    pub fn remove(&mut self, id: u64) -> Option<u64> {
        self.0.remove(&id)
    }

    pub fn get(&self, id: u64) -> Option<u64> {
        self.0.get(&id).copied()
    }

    pub fn all(&self) -> Vec<(u64, u64)> {
        self.0.iter().map(|(id, value)| (*id, *value)).collect()
    }
}

#[derive(Default)]
pub struct Window(WindowMap<u8>);

impl Window {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn insert(&mut self, keys: Range<u64>, value: u8) {
        self.0.insert(keys, value);
    }

    pub fn remove(&mut self, keys: Range<u64>) {
        self.0.remove(keys);
    }

    pub fn get(&self, key: u64) -> Option<(Range<u64>, u8)> {
        let (run, value) = self.0.get_key_value(&key)?;
        Some((run.clone(), *value))
    }

    pub fn last(&self) -> Option<Range<u64>> {
        Some(self.0.last_range_value()?.0.clone())
    }

    pub fn overlapping(&self, keys: Range<u64>) -> Vec<(Range<u64>, u8)> {
        let runs = self.0.overlapping(&keys);
        runs.map(|(run, value)| (run.clone(), *value)).collect()
    }

    pub fn gaps(&self, keys: Range<u64>) -> Vec<Range<u64>> {
        self.0.gaps(&keys).collect()
    }
}

// ---- What a reader did

fn budget_of(widest: Duration, runs: &[(Range<u64>, Duration)]) -> Budget {
    let layers = runs.iter().map(|(run, budget)| {
        let cover = cover_of(std::slice::from_ref(run));
        (*budget, cover)
    });
    Budget::new(widest, layers.collect(), Vec::new())
}

fn cover_of(runs: &[Range<u64>]) -> Cover {
    let mut cover = Cover::default();
    for run in runs {
        cover.add(run.start..=run.end - 1, 1);
    }
    cover
}

#[derive(Default)]
pub struct Handed(Delivered);

impl Handed {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, key: u64) -> bool {
        self.0.insert(key)
    }

    pub fn insert_run(&mut self, run: Range<u64>) {
        self.0.insert_run(run);
    }

    pub fn compact_skip(&mut self, run: Range<u64>) {
        self.0.compact_skip(run);
    }

    pub fn remove(&mut self, run: Range<u64>) {
        self.0.remove(run);
    }

    pub fn fold_below(&mut self, floor: u64, judged: Option<&[Range<u64>]>) {
        self.0.fold_below(floor, judged.map(cover_of).as_ref());
    }

    pub fn reopen(&mut self, judged: &[Range<u64>]) -> Vec<Range<u64>> {
        self.0.reopen(&cover_of(judged))
    }

    pub fn settle_below(&mut self, floor: u64) {
        self.0.settle_below(floor);
    }

    pub fn pass_below(&mut self, floor: u64) {
        self.0.pass_below(floor);
    }

    pub fn forget_below(&mut self, floor: u64) {
        self.0.forget_below(floor);
    }

    pub fn contains(&self, key: u64) -> bool {
        self.0.contains(key)
    }

    pub fn is_unjudged(&self, key: u64) -> bool {
        self.0.is_unjudged(key)
    }

    pub fn floor(&self) -> u64 {
        self.0.floor()
    }

    pub fn runs(&self) -> usize {
        self.0.runs()
    }

    pub fn end(&self) -> Option<u64> {
        self.0.end()
    }

    pub fn above_gap(&self) -> Option<u64> {
        self.0.above_gap()
    }

    pub fn unreported(&self) -> Range<u64> {
        self.0.unreported()
    }

    pub fn covers(&self, run: Range<u64>) -> bool {
        self.0.covers(run)
    }

    pub fn judged(&self, run: Range<u64>) -> bool {
        self.0.judged(run)
    }

    pub fn gaps(&self, run: Range<u64>) -> Vec<Range<u64>> {
        self.0.gaps(run).collect()
    }

    pub fn gaps_in_both(&self, other: &Self, run: Range<u64>) -> Vec<Range<u64>> {
        Delivered::gaps_in_all(&[&self.0, &other.0], run)
    }

    pub fn count_runs_in(&self, run: Range<u64>, limit: usize) -> usize {
        self.0.count_runs_in(run, limit)
    }

    pub fn settled_run_end(&self, key: u64) -> Option<u64> {
        self.0.settled_run_end(key)
    }

    pub fn next_settled_from(&self, key: u64) -> Option<u64> {
        self.0.next_settled_from(key)
    }

    pub fn next_unjudged(&self, key: u64) -> Option<Range<u64>> {
        self.0.next_unjudged(key)
    }

    pub fn last_before(&self, key: u64) -> Option<u64> {
        self.0.last_before(key)
    }

    pub fn gap_before(&self, key: u64) -> Option<Range<u64>> {
        self.0.gap_before(key)
    }

    pub fn gap_after(&self, key: u64) -> Option<Range<u64>> {
        self.0.gap_after(key)
    }

    pub fn run_end(&self, key: u64) -> Option<u64> {
        self.0.run_end(key)
    }

    pub fn next_from(&self, key: u64) -> Option<u64> {
        self.0.next_from(key)
    }
}

#[derive(Default)]
pub struct Stale(Skipped);

impl Stale {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, key: u64, budget: Duration) {
        self.0.insert(key, budget);
    }

    pub fn forward(&mut self, parent: &mut Self, delivered: &Handed) {
        self.0.forward(&mut parent.0, &delivered.0);
    }

    pub fn remove(&mut self, key: u64) {
        self.0.remove(key);
    }

    pub fn release(&mut self, key: u64) {
        self.0.release(key);
    }

    pub fn take_released(&mut self) -> Vec<Range<u64>> {
        exclusive(self.0.take_released())
    }

    pub fn widened(
        &mut self,
        widest: Duration,
        runs: &[(Range<u64>, Duration)],
    ) -> Vec<Range<u64>> {
        exclusive(self.0.widened(&budget_of(widest, runs)))
    }

    pub fn forget(&mut self, run: Range<u64>) {
        self.0.forget(run);
    }

    pub fn widens(&self, key: u64, budget: Duration) -> bool {
        self.0.widens(key, budget)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn gaps(&self, run: Range<u64>) -> Vec<Range<u64>> {
        exclusive(self.0.gaps(run.start..=run.end - 1))
    }

    pub fn run_end(&self, key: u64) -> Option<u64> {
        self.0.run_end(key)
    }

    pub fn next_from(&self, key: u64) -> Option<u64> {
        self.0.next_from(key)
    }

    pub fn runs(&self) -> usize {
        self.0.runs()
    }
}

/// The account of a track in a pool of its own.
fn track(capacity: Option<u64>) -> (cache::Pool, Arc<cache::Track>) {
    let pool = cache::Pool::new(cache::Config::default().with_capacity(capacity));
    let track = cache::Track::new(
        pool.clone(),
        frame::Budget::default(),
        cache::Edges::default(),
        kio::Weak::new(),
    );
    (pool, track)
}

pub struct Declared {
    skips: Skips,
    pool: cache::Pool,
    /// The pool's bill, for as long as this is here.
    _track: Arc<cache::Track>,
}

impl Declared {
    pub fn new(capacity: u64) -> Self {
        let (pool, track) = track(Some(capacity).filter(|it| *it < u64::MAX));
        let skips = Skips::default();
        skips.bind(&track);
        Self {
            skips,
            pool,
            _track: track,
        }
    }

    pub fn learn(&mut self, runs: &[Range<u64>]) {
        self.skips.learn(&runs.iter().cloned().collect());
    }

    /// moq-net has no account that is full.
    pub fn makes_room(&self) -> bool {
        true
    }

    pub fn used(&self) -> u64 {
        self.pool.used()
    }

    pub fn hole_end(&self, key: u64) -> Option<u64> {
        self.skips.hole_end(key)
    }

    pub fn skipped_in(&self, groups: Range<u64>) -> Vec<Range<u64>> {
        self.skips
            .skipped_in(groups, &Waiter::noop())
            .into_iter()
            .collect()
    }

    pub fn skipped_below(&self, key: u64) -> u64 {
        self.skips.skipped_below(key)
    }

    pub fn since(&self, seen: &mut u64, all: bool, span: Range<u64>) -> Vec<Range<u64>> {
        self.skips
            .since(seen, all, &span, &Waiter::noop())
            .into_iter()
            .collect()
    }

    pub fn held(&self, run: Range<u64>) -> Option<Range<u64>> {
        self.skips.held(&run)
    }
}

#[derive(Default)]
struct Misses {
    given_up: RangeSet<u64>,
    asked: RangeSet<u64>,
}

fn next_in(runs: &RangeSet<u64>, key: u64) -> Option<u64> {
    let run = runs.overlapping(&(key..u64::MAX)).next()?;
    Some(run.start.max(key))
}

impl Beside for Misses {
    fn runs(&self) -> u64 {
        (self.given_up.len() + self.asked.len()) as u64
    }

    fn given_up_end(&self, key: u64) -> Option<u64> {
        Some(self.given_up.get(&key)?.end)
    }

    fn next_held(&self, key: u64) -> Option<u64> {
        [next_in(&self.given_up, key), next_in(&self.asked, key)]
            .into_iter()
            .flatten()
            .min()
    }

    fn next_open(&self, key: u64) -> Option<u64> {
        next_in(&self.asked, key)
    }

    fn open_end(&self, key: u64) -> Option<u64> {
        Some(self.asked.get(&key)?.end)
    }

    fn forget(&mut self, folded: Range<u64>) {
        self.given_up.remove(folded.clone());
        self.asked.remove(folded);
    }
}

#[derive(Default)]
struct Holes(RangeSet<u64>);

impl SkipLookup for Holes {
    fn with_skips(&self, f: &mut dyn FnMut(SkipEnd<'_>)) {
        f(&|key| Some(self.0.get(&key)?.end));
    }
}

#[derive(Clone, Copy)]
pub enum Why {
    Skip,
    Drop,
    Old(Duration),
    Superseded,
}

fn hole_of(why: Why) -> Hole {
    match why {
        Why::Skip => Hole::Skip,
        Why::Drop => Hole::missed(None),
        Why::Old(budget) => Hole::missed(Some(budget)).capped(Some(9)),
        Why::Superseded => Hole::superseded(),
    }
}

fn code(hole: &Hole) -> (u8, Option<Duration>) {
    let code = match hole {
        Hole::Skip => 1,
        Hole::Drop => 2,
        Hole::Old { .. } => 3,
    };
    (code, hole.stale_budget())
}

#[derive(Clone, Copy)]
pub struct Stands {
    pub from: u64,
    pub handed: Option<u64>,
    pub held: Option<u64>,
    pub reports: bool,
    pub placed: bool,
}

pub struct Reader {
    record: Record,
    pool: cache::Pool,
    track: Arc<cache::Track>,
    misses: Misses,
    skips: Holes,
    ranges: Cover,
    /// What the record last settled with.
    retired: Option<Cover>,
}

impl Reader {
    pub fn new() -> Self {
        let (pool, track) = track(Some(1));
        Self {
            record: Record::default(),
            pool,
            track,
            misses: Misses::default(),
            skips: Holes::default(),
            ranges: Cover::default(),
            retired: None,
        }
    }

    pub fn moves(&mut self, runs: &[Range<u64>]) {
        self.ranges = cover_of(runs);
    }

    pub fn hands_out(&mut self, key: u64) -> bool {
        self.record.delivered.insert(key)
    }

    pub fn folds_below(&mut self, floor: u64) {
        self.record.delivered.fold_below(floor, Some(&self.ranges));
    }

    pub fn is_stale(&mut self, key: u64, budget: Duration) {
        self.record.skipped.insert(key, budget);
        self.record.written_off.insert(key..key + 1);
    }

    pub fn gives_up(&mut self, run: Range<u64>, why: Why, received: bool) {
        let hole = hole_of(why);
        self.record.pending.insert(run, Pending { hole, received });
    }

    pub fn misses(&mut self, run: Range<u64>, asked: bool) {
        match asked {
            true => self.misses.asked.insert(run),
            false => self.misses.given_up.insert(run),
        }
    }

    pub fn declares(&mut self, run: Range<u64>) {
        self.skips.0.insert(run);
    }

    pub fn report(&mut self, run: Range<u64>, why: Why, withdrawable: bool) -> Option<Range<u64>> {
        self.record.report(run, &hole_of(why), withdrawable)
    }

    pub fn next_pending(
        &mut self,
        withdrawable: bool,
    ) -> Option<(Range<u64>, (u8, Option<Duration>))> {
        let (run, hole) = self.record.next_pending(withdrawable)?;
        Some((run, code(&hole)))
    }

    pub fn tell(&mut self, run: Range<u64>, stale: Option<Duration>) {
        self.record
            .tell(run, stale.map_or(Report::Final, Report::Stale));
    }

    pub fn untell(&mut self, run: Range<u64>) {
        self.record.untell(run);
    }

    pub fn rejudge(
        &mut self,
        widest: Duration,
        runs: &[(Range<u64>, Duration)],
        withdrawable: bool,
    ) -> Vec<Range<u64>> {
        self.record
            .rejudge(&budget_of(widest, runs), withdrawable)
            .into_iter()
            .collect()
    }

    pub fn owe(&mut self, debt: u64) {
        let mut debt = debt;
        self.track.owe_readers(&mut debt);
    }

    pub fn settle(&mut self, stands: Stands, silent: bool) {
        if stands.placed {
            // moq-net compares ranges by where they are, and retires once more for new ones of the same keys. The port
            // compares the keys, so moq-net gets the ones that it had.
            match &self.retired {
                Some(last) if last.runs(0).eq(self.ranges.runs(0)) => self.ranges = last.clone(),
                _ => self.retired = Some(self.ranges.clone()),
            }
        }
        let standing = Standing {
            from: stands.from,
            handed: stands.handed,
            held: stands.held,
            ranges: stands.placed.then_some(Cow::Borrowed(&self.ranges)),
            reports: stands.reports,
        };
        let skips = silent.then_some(&self.skips as &dyn SkipLookup);
        self.record
            .settle_with(|| self.track.clone(), &mut self.misses, standing, skips);
    }

    pub fn crowded(&self) -> bool {
        self.record.crowded()
    }

    pub fn gaps(&self) -> Vec<Range<u64>> {
        self.record.gaps().into_iter().map(|it| it.0).collect()
    }

    /// Each gap is what the pattern says of its place, over and over: open, given up or held.
    pub fn judge_gaps(&mut self, pattern: u8, reports: bool) {
        let mut gaps = self.record.gaps();
        for (index, (_, is)) in gaps.iter_mut().enumerate() {
            *is = match pattern >> (index % 4 * 2) & 3 {
                0 | 1 => Gap::Open,
                2 => Gap::Given,
                _ => Gap::Held,
            };
        }
        self.record.judge_gaps(gaps, reports);
    }

    pub fn exceed(&mut self) {
        self.record.exceed();
    }

    pub fn exceeded(&self) -> bool {
        match self.record.exceeded() {
            None => false,
            Some(crate::Error::Stream(crate::StreamError::Cancel)) => true,
            Some(error) => panic!("{error} is new"),
        }
    }

    pub fn take_back(&mut self, run: Range<u64>) {
        self.record.take_back(run);
    }

    pub fn billed(&self) -> u64 {
        self.pool.used()
    }

    pub fn runs(&self) -> u64 {
        self.record.runs()
    }

    pub fn takes_rescan(&mut self) -> bool {
        std::mem::take(&mut self.record.rescan)
    }

    pub fn has_stale(&self, withdrawable: bool) -> bool {
        self.record.has_stale(withdrawable)
    }

    pub fn told(&self, key: u64) -> bool {
        self.record.told(key)
    }

    pub fn folded(&self, key: u64) -> bool {
        self.record.folded(key)
    }

    pub fn untold(&self, run: Range<u64>) -> Vec<Range<u64>> {
        self.record.untold(run).into_iter().collect()
    }

    pub fn first_untold(&self, run: Range<u64>) -> Option<Range<u64>> {
        self.record.first_untold(run)
    }

    pub fn undelivered(&self, run: Range<u64>) -> Vec<Range<u64>> {
        self.record.delivered.gaps(run).collect()
    }

    pub fn unskipped(&self, run: Range<u64>) -> Vec<Range<u64>> {
        exclusive(self.record.skipped.gaps(run.start..=run.end - 1))
    }

    pub fn written_off(&self) -> Vec<Range<u64>> {
        self.record.written_off.iter().cloned().collect()
    }

    pub fn missed(&self) -> Vec<Range<u64>> {
        let runs = self.misses.given_up.iter().chain(self.misses.asked.iter());
        runs.cloned().collect()
    }

    pub fn pending(&self) -> Vec<(Range<u64>, (u8, Option<Duration>), bool)> {
        let runs = self.record.pending.iter();
        runs.map(|(run, it)| (run.clone(), code(&it.hole), it.received))
            .collect()
    }

    pub fn reported(&self) -> Vec<(Range<u64>, Option<Duration>)> {
        let runs = self.record.reported.iter();
        runs.map(|(run, report)| match *report {
            Report::Final => (run.clone(), None),
            Report::Stale(budget) => (run.clone(), Some(budget)),
        })
        .collect()
    }
}

// ---- Parked reads

#[derive(Default)]
struct Flag(AtomicBool);

impl Wake for Flag {
    fn wake(self: Arc<Self>) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// The flags that are up, as bits. Takes them down.
fn raised(flags: &[Arc<Flag>]) -> u64 {
    let flags = flags.iter().enumerate();
    flags
        .map(|(task, flag)| u64::from(flag.0.swap(false, Ordering::Relaxed)) << task)
        .sum()
}

fn waiter(flag: &Arc<Flag>) -> Waiter {
    Waiter::new(Waker::from(flag.clone()))
}

pub struct Parked {
    wakes: Wakes,
    flags: [Arc<Flag>; 8],
    waiters: [Waiter; 8],
}

impl Parked {
    pub fn new() -> Self {
        let flags: [Arc<Flag>; 8] = Default::default();
        Self {
            wakes: Wakes::default(),
            waiters: flags.each_ref().map(waiter),
            flags,
        }
    }

    pub fn leave(&mut self, task: u8) {
        let task = usize::from(task % 8);
        self.waiters[task] = waiter(&self.flags[task]);
    }

    fn waiter(&self, task: u8) -> &Waiter {
        &self.waiters[usize::from(task % 8)]
    }

    fn woken(&self) -> u64 {
        raised(&self.flags)
    }

    pub fn presented(&mut self, micros: u64) -> u64 {
        self.wakes.presented(timestamp(micros));
        self.woken()
    }

    pub fn watch_deadline(&mut self, micros: u64, budget: Duration, task: u8) {
        self.wakes
            .watch_deadline(timestamp(micros), budget, self.waiter(task));
    }

    pub fn watch_wall(&mut self, at: Instant, task: u8) -> bool {
        self.wakes.watch_wall(at, self.waiter(task)).is_some()
    }

    pub fn armed(&self) -> Option<Instant> {
        self.wakes.wall_armed()
    }

    pub fn release_wall(&mut self, now: Instant) -> u64 {
        self.wakes.release_wall(now);
        self.woken()
    }

    pub fn watch_landing(&mut self, key: u64, task: u8) -> bool {
        self.wakes.watch_landing(key, self.waiter(task))
    }

    pub fn watch_held(&mut self, key: u64, task: u8) {
        self.wakes.watch_held(key, self.waiter(task));
    }

    pub fn watch_arrival(&mut self, key: u64, task: u8) {
        self.wakes.watch_arrival(key, self.waiter(task));
    }

    pub fn arrived(&mut self, first: u64, last: u64) -> u64 {
        self.wakes.arrived(first..=last);
        self.woken()
    }

    pub fn landed(&mut self, below: Option<u64>, key: u64, oldest: u64) -> u64 {
        self.wakes.land(key);
        self.wakes.landed(below, key, oldest);
        self.woken()
    }

    pub fn wake_all(&mut self) -> u64 {
        self.wakes.wake_all();
        self.woken()
    }

    pub fn indexed(&self) -> (usize, usize) {
        self.wakes.deadlines_indexed()
    }

    /// kio's lists have tests of their own for that.
    pub fn is_crowded(&self) -> bool {
        false
    }
}

fn timestamp(micros: u64) -> Timestamp {
    Timestamp::from_micros(micros).unwrap_or(Timestamp::unscaled(0))
}

// ---- How far a writer goes ahead

pub struct Group {
    pace: Pace,
    writer: Arc<Flag>,
    readers: [Option<Reading>; 4],
}

impl Group {
    pub fn new(reports: bool) -> Self {
        cache::probe::take();
        Self {
            pace: Pace::new(reports.then(cache::Report::probe)),
            writer: Arc::default(),
            readers: Default::default(),
        }
    }

    pub fn join(&mut self, reader: u8, at: usize, tick: u64) {
        self.leave(reader);
        self.readers[usize::from(reader % 4)] = Some(self.pace.join(at, tick));
    }

    pub fn leave(&mut self, reader: u8) {
        if let Some(reading) = self.readers[usize::from(reader % 4)].take() {
            self.pace.leave(&reading);
        }
    }

    pub fn at(&mut self, reader: u8, at: usize) {
        if let Some(reading) = &self.readers[usize::from(reader % 4)] {
            self.pace.at(reading, at);
        }
    }

    pub fn refresh(&mut self, reader: u8, tick: u64) -> Option<u64> {
        let reading = self.readers[usize::from(reader % 4)].as_ref()?;
        let last = reading.refreshed();
        reading.refresh(tick);
        Some(last)
    }

    pub fn slowest(&mut self) -> Option<u64> {
        Some(self.pace.slowest()? as u64)
    }

    pub fn reported(&mut self) -> (Option<(usize, u64, u64)>, bool) {
        cache::probe::take()
    }

    pub fn retake(&mut self) {
        self.pace.retake();
    }

    fn woken(&self) -> bool {
        self.writer.0.swap(false, Ordering::Relaxed)
    }

    pub fn took(&mut self, end: u64) -> bool {
        self.pace.took(end);
        self.woken()
    }

    pub fn took_committed(&mut self) -> bool {
        self.pace.took_committed();
        self.woken()
    }

    pub fn commit(&mut self, cost: u64) -> u64 {
        self.pace.commit(cost)
    }

    pub fn shed(&mut self, end: u64) -> bool {
        self.pace.shed(end);
        self.woken()
    }

    pub fn park(&mut self) -> u64 {
        self.pace.park(&waiter(&self.writer))
    }

    pub fn written(&self) -> u64 {
        self.pace.written()
    }

    pub fn read(&self) -> u64 {
        self.pace.read()
    }

    pub fn ahead(&self, partial: u64, window: u64) -> bool {
        self.pace.ahead(partial, window)
    }

    pub fn room(&self, partial: u64, window: u64, owed: bool) -> Option<u64> {
        self.pace.room(partial, window, || owed)
    }

    pub fn paces(&mut self, window: u64, reports: bool) -> (bool, u64) {
        let before = (self.pace.paces(), self.pace.window());
        self.pace.start(reports.then(cache::Report::probe));
        self.pace.pace_at(window);
        before
    }
}

pub fn receive_window(stream: Option<u64>, connection: Option<u64>) -> u64 {
    let connection = connection.and_then(std::num::NonZeroU64::new);
    pace::window(stream.map(|stream| ReceiveWindow::new(connection, stream)))
}

pub fn constants() -> [u64; 5] {
    [
        record::RUN_OVERHEAD,
        skips::RUN_OVERHEAD,
        pace::LOCAL,
        frame::SEGMENT as u64,
        group::ENTRY_HEAP,
    ]
}

pub fn bound(len: u64) -> u64 {
    flate::bound(len)
}

pub fn owned(bytes: &[u8]) -> (Vec<u8>, Vec<u8>) {
    (
        bytes.to_vec().into_bytes().to_vec(),
        bytes.into_bytes().to_vec(),
    )
}

pub fn jitter(hash: u64) -> Duration {
    clock::jitter(hash)
}

pub fn offset(unix: Duration, jitter: Duration) -> Duration {
    clock::offset(kio::clock::Wall::from_unix_secs(unix.as_secs()), jitter)
}

pub fn instant(nanos: u64) -> Instant {
    Instant::ZERO.saturating_add(Duration::from_nanos(nanos))
}

pub fn nanos(at: Instant) -> u64 {
    at.saturating_duration_since(Instant::ZERO).as_nanos() as u64
}

// ---- Who is woken

#[derive(Default)]
pub struct Gate {
    idle: Option<Box<Idle<u8>>>,
    list: WaiterList,
    flags: [Arc<Flag>; 2],
}

impl Gate {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn read(&mut self, key: u8, task: u8, pending: bool, changes: bool) -> bool {
        let task = waiter(&self.flags[usize::from(task % 2)]);
        if Idle::parked(&self.idle, key, &task) {
            return false;
        }
        let mut idle = Idle::start(&mut self.idle, &task);
        idle.with_waiter(|it| self.list.register(it));
        if changes {
            self.list.wake();
        }
        idle.finish(&mut self.idle, key, pending);
        true
    }

    pub fn change(&mut self) {
        self.list.wake();
    }

    pub fn disarm(&mut self) {
        Idle::disarm(&mut self.idle);
    }

    pub fn reopen(&mut self) {
        Idle::reopen(&mut self.idle);
    }

    pub fn woken(&mut self) -> u64 {
        raised(&self.flags)
    }
}

pub struct Owed {
    learning: Option<Learning<u64>>,
    later: Later<u64>,
    flags: [Arc<Flag>; 8],
    waiters: [Waiter; 8],
}

impl Owed {
    pub fn new() -> Self {
        let learning = Learning::new();
        let flags: [Arc<Flag>; 8] = Default::default();
        Self {
            later: learning.later(),
            learning: Some(learning),
            waiters: flags.each_ref().map(waiter),
            flags,
        }
    }

    pub fn leave(&mut self, task: u8) {
        let task = usize::from(task % 8);
        self.waiters[task] = waiter(&self.flags[task]);
    }

    pub fn resolve(&mut self, answer: u64) -> u64 {
        if let Some(learning) = &self.learning {
            learning.resolve(Ok(answer));
        }
        raised(&self.flags)
    }

    pub fn give_up(&mut self) -> u64 {
        self.learning = None;
        raised(&self.flags)
    }

    pub fn peek(&self) -> Option<u64> {
        self.later.peek()?.ok()
    }

    pub fn poll(&mut self, task: u8) -> Option<Option<u64>> {
        match self.later.poll(&self.waiters[usize::from(task % 8)]) {
            Poll::Ready(answer) => Some(answer.ok()),
            Poll::Pending => None,
        }
    }
}

pub struct Keys {
    wakes: [Arc<QueueWake<u8>>; 4],
    queue: kio::Queue<u8>,
}

impl Keys {
    pub fn new() -> Self {
        let queue = kio::Queue::new();
        Self {
            wakes: [0, 1, 2, 3].map(|key| QueueWake::new(key, queue.clone())),
            queue,
        }
    }

    pub fn wake(&mut self, key: u8) {
        self.wakes[usize::from(key % 4)].wake_by_ref();
    }

    pub fn pop(&mut self) -> Option<u64> {
        let key = self.queue.try_pop().ok()??;
        self.wakes[usize::from(key)].popped();
        Some(key.into())
    }
}

/// Notes its number when it runs, or when it is dropped before.
struct Job {
    number: u64,
    done: bool,
    ran: Arc<Mutex<Vec<u64>>>,
    cancelled: Arc<Mutex<Vec<u64>>>,
}

impl Drop for Job {
    fn drop(&mut self) {
        if !self.done {
            self.cancelled.lock().unwrap().push(self.number);
        }
    }
}

pub struct Jobs {
    handles: Vec<Tasks>,
    weak: TasksWeak,
    set: Option<TaskSet>,
    ran: Arc<Mutex<Vec<u64>>>,
    cancelled: Arc<Mutex<Vec<u64>>>,
}

impl Jobs {
    pub fn new() -> Self {
        let (tasks, set) = TaskSet::new();
        Self {
            weak: tasks.downgrade(),
            handles: vec![tasks],
            set: Some(set),
            ran: Arc::default(),
            cancelled: Arc::default(),
        }
    }

    pub fn claim(&mut self) {
        self.handles.extend(self.handles.first().cloned());
    }

    pub fn release(&mut self) {
        self.handles.pop();
    }

    pub fn is_orphaned(&self) -> bool {
        self.weak.poll_orphaned(&Waiter::noop()).is_ready()
    }

    pub fn push(&mut self, number: u64) {
        let (ran, cancelled) = (self.ran.clone(), self.cancelled.clone());
        let mut job = Job {
            number,
            done: false,
            ran,
            cancelled,
        };
        self.weak.push(move |_: &Waiter| {
            job.done = true;
            job.ran.lock().unwrap().push(job.number);
            Poll::Ready(())
        });
    }

    pub fn run(&mut self) -> (Vec<u64>, bool) {
        let ended = match &mut self.set {
            Some(set) => set.poll(&Waiter::noop()).is_ready(),
            None => true,
        };
        let mut ran = std::mem::take(&mut *self.ran.lock().unwrap());
        ran.sort();
        (ran, ended)
    }

    pub fn close(&mut self) {
        self.set = None;
    }

    pub fn cancelled(&mut self) -> Vec<u64> {
        std::mem::take(&mut *self.cancelled.lock().unwrap())
    }
}

/// Frames as moq-net compresses them, one after the other.
pub fn deflated(frames: &[Vec<u8>]) -> Vec<Vec<u8>> {
    let mut encoder = flate::Encoder::new();
    frames.iter().map(|it| encoder.frame(it).to_vec()).collect()
}

/// What moq-net reads, given how long each frame says it is, up to the first that it refuses.
pub fn inflated(frames: &[(Vec<u8>, usize)]) -> Vec<Result<Vec<u8>, &'static str>> {
    let mut decoder = flate::Decoder::new();
    let mut all = Vec::new();
    for (frame, size) in frames {
        let frame = Payload::from(bytes::Bytes::copy_from_slice(frame));
        let result = match decoder.frame(&frame, *size) {
            Ok(mut it) => Ok(it.copy_to_bytes(it.remaining()).to_vec()),
            Err(crate::Error::WrongSize) => Err("wrong size"),
            Err(_) => Err("malformed"),
        };
        let failed = result.is_err();
        all.push(result);
        if failed {
            break;
        }
    }
    all
}
