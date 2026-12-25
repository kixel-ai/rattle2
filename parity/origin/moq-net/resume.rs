//! Runs scripts on moq-net's own resume, and makes them up. `patch.sh` adds this to moq-net's module `resume`, which is private to it.
//! What a script means is in `rattle/moq_origin/src/resumes.rt`, and this does the same with the real copies of a track and a real reader.

use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::{SessionError, Timestamp, broadcast, frame::Frame};

const SOURCES: usize = 3;
const GROUPS: u64 = 8;

/// How many frames a group has.
fn length(key: u64) -> u64 {
    1 + (key * 2) % 5
}

/// One route's copy, and what its source brought.
struct Source {
    copy: track::Producer,
    requests: track::Requests,
    fills: Vec<track::FillGroups>,
    groups: BTreeMap<u64, Part>,
    /// It said that it doesn't have these.
    dropped: BTreeSet<u64>,
    /// It served at some time.
    is_known: bool,
    /// Where the route after it began, if it was replaced.
    below: Option<u64>,
}

struct Part {
    written: u64,
    writer: Option<group::Producer>,
}

/// What the reader got of a group.
struct Got {
    /// Until it is over.
    group: Option<group::Consumer>,
    frames: u64,
    end: &'static str,
}

struct Runner {
    routes: Producer,
    _logical: track::RouteProducer,
    reader: track::Subscriber,
    sources: [Option<Source>; SOURCES],
    route: Option<usize>,
    /// The newest group that the reader had when the route came.
    from: u64,
    /// The groups that any source brought.
    made: BTreeSet<u64>,
    /// Those that the route ended before they were whole. moq gives up a group that a route was asked for twice once that one is gone, and the
    /// port waits for the next one.
    cuts: BTreeSet<u64>,
    /// Those that another source ended, or had when it went, since the route serves. moq counts these as asks of the route.
    charged: BTreeSet<u64>,
    /// Those that a source had already when it served again. moq doesn't count this one as asked for the rest.
    rejoined: BTreeSet<u64>,
    /// Those that some source didn't have.
    refused: BTreeSet<u64>,
    /// Who wrote each group last, unless one served since that has some of it.
    writers: BTreeMap<u64, usize>,
    never: BTreeSet<u64>,
    is_ended: bool,
    /// What the reader was told that a route doesn't have. It may still come from the next one.
    lost: BTreeSet<u64>,
    got: BTreeMap<u64, Got>,
    is_over: bool,
    /// What the step itself says.
    line: String,
    text: String,
}

struct Wake;

impl std::task::Wake for Wake {
    fn wake(self: Arc<Self>) {}
}

/// A task that didn't poll yet. One that waits gets the same answer until it is woken.
fn fresh() -> kio::Waiter {
    kio::Waiter::new(Arc::new(Wake).into())
}

fn blank() -> Source {
    let copy = track::Producer::new(
        Arc::new(broadcast::Info::default()),
        "video",
        track::Info::timed(),
    );
    copy.received();
    Source {
        requests: copy.requests(),
        copy,
        fills: Vec::new(),
        groups: BTreeMap::new(),
        dropped: BTreeSet::new(),
        is_known: false,
        below: None,
    }
}

impl Source {
    fn listen(&mut self) {
        while let Poll::Ready(Ok(Some(fill))) =
            self.requests.poll_requested_fill(&kio::Waiter::noop())
        {
            self.fills.push(fill);
        }
        self.fills.retain(|fill| fill.next_run().is_some());
    }

    /// The fill that asks for this group.
    fn asked(&mut self, key: u64) -> Option<&track::FillGroups> {
        self.listen();
        (self.fills.iter()).find(|fill| fill.is_wanted(key))
    }

    /// Begins a group, as an answer if it is asked for. False if the copy takes none.
    fn begin(&mut self, key: u64) -> bool {
        if self.groups.contains_key(&key) {
            return true;
        }
        let (written, writer) = match self.asked(key) {
            Some(fill) => (fill.frame_start(key), fill.accept(key, None)),
            None => (0, self.copy.claim_unopened(group::Info { start: key })),
        };
        let Ok(Some(writer)) = writer else {
            return false;
        };
        let part = Part {
            written,
            writer: Some(writer),
        };
        self.groups.insert(key, part);
        true
    }

    /// The next frame of a group, if the source is in it.
    fn write(&mut self, key: u64, until: u64) {
        let Some(part) = self.groups.get_mut(&key) else {
            return;
        };
        let Some(writer) = &mut part.writer else {
            return;
        };
        while part.written < until {
            let at = Timestamp::from_millis(key).expect("a small one");
            let payload = vec![key as u8, part.written as u8];
            if writer.write_frame(Frame::new(at, payload)).is_err() {
                part.writer = None;
                return;
            }
            part.written += 1;
        }
        if part.written == length(key) {
            // Without where it ends, moq asks the next route whether that was all.
            let _ = part.writer.take().expect("it is open").finish_at(key + 1);
        }
    }
}

impl Runner {
    fn new() -> Self {
        let routes = Producer::new();
        let info = Arc::new(broadcast::Info::default());
        let logical =
            track::RouteRequest::new(info, "video", routes.consume()).accept(track::Info::timed());
        let all = Subscription::default().with_ranges([track::Range::ALL]);
        let reading = std::pin::pin!(logical.consume().subscribe(all));
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        let Poll::Ready(Ok(reader)) = Future::poll(reading, &mut context) else {
            panic!("a reader")
        };
        Self {
            routes,
            _logical: logical,
            reader,
            sources: [(); SOURCES].map(|()| Some(blank())),
            route: None,
            from: 0,
            made: BTreeSet::new(),
            cuts: BTreeSet::new(),
            charged: BTreeSet::new(),
            rejoined: BTreeSet::new(),
            refused: BTreeSet::new(),
            writers: BTreeMap::new(),
            never: BTreeSet::new(),
            is_ended: false,
            lost: BTreeSet::new(),
            got: BTreeMap::new(),
            is_over: false,
            line: String::new(),
            text: String::new(),
        }
    }

    /// Whether the source is asked for this group, and the reader still misses it.
    fn is_asked(&self, at: usize, key: u64) -> bool {
        let is_over = self.got.get(&key).is_some_and(|it| !it.end.is_empty());
        if is_over || self.never.contains(&key) {
            return false;
        }
        let Some(source) = &self.sources[at] else {
            return false;
        };
        // It fetches the rest of a group that it is in from the next copy by itself.
        let is_ours = self.route == Some(at) || key < self.from;
        is_ours && source.fills.iter().any(|fill| fill.is_wanted(key))
            || source.copy.subscription().is_some_and(|asked| {
                asked.ranges.iter().any(|range| {
                    let start = match range.start {
                        track::Start::Time(start) => start,
                        _ => 0,
                    };
                    // The port has the last group of a copy that was replaced come from the next one, also if this one had none of it.
                    start <= key && range.end.is_none_or(|end| key < end)
                })
            })
    }

    /// Whether the reader is in this group.
    fn is_begun(&self, key: u64) -> bool {
        self.got.get(&key).is_some_and(|it| it.end.is_empty())
    }

    /// Whether the source said that it doesn't have this group.
    fn lacks(&self, at: usize, key: u64) -> bool {
        self.sources[at]
            .as_ref()
            .is_some_and(|it| it.dropped.contains(&key))
    }

    /// Whether a script has this step.
    fn is_step(&self, op: u8, key: u64) -> bool {
        let at = usize::from(op / 16) % SOURCES;
        match op % 16 {
            // moq cuts a reader off that is in a group from another source than the one that serves, if that one doesn't have it. The port
            // has it read on. So no script leads there.
            0 | 1 => !(0..GROUPS).any(|key| self.is_begun(key) && self.lacks(at, key)),
            // Once the route says that it lacks a group that came whole from a copy before it, moq lets that copy go, with all it still owed.
            10 | 11 => {
                let is_whole = self.got.get(&key).is_some_and(|it| !it.end.is_empty());
                let mut others =
                    (self.sources.iter().enumerate()).filter(|(other, _)| *other != at);
                !self.is_begun(key) && !(is_whole && self.route == Some(at))
                    || !others.any(|(_, it)| it.as_ref().is_some_and(|it| it.is_known))
            }
            2..=8 => {
                // moq reads on from any copy that has more of the group, but only from the one that serves if that has some of it. The port
                // has one source write it, until that one ends it or the one that serves has more.
                let has = |at: usize| {
                    self.sources[at]
                        .as_ref()
                        .is_some_and(|it| it.groups.contains_key(&key))
                };
                let is_last =
                    self.writers.get(&key) == Some(&at) && has(at) && !self.route.is_some_and(has);
                let is_writer = self.route == Some(at) || is_last;
                // One that was lost before still comes to the reader in moq. In the port, only a new reader gets it.
                // After the track's end, moq waits a while for what a replaced copy still has of a group that came. The port has no clock.
                let mut others = (0..SOURCES).filter(|other| *other != at);
                let is_through = self.is_ended && self.is_begun(key) && others.any(has);
                self.is_asked(at, key)
                    && !self.refused.contains(&key)
                    && (is_writer || !self.is_begun(key))
                    && !is_through
            }
            12 => {
                self.is_asked(at, key) && !self.refused.contains(&key) && !self.made.contains(&key)
            }
            // moq doesn't wait for the next source with a group that a copy is left of, or that the route was asked for twice. After the
            // track's end, it waits if it is in a group or if another copy is left, and else fails. The port leaves all that to the front.
            13 | 14 => {
                let is_known = |at: usize| self.sources[at].as_ref().is_some_and(|it| it.is_known);
                let has = |at: usize, key: &u64| {
                    self.sources[at]
                        .as_ref()
                        .is_some_and(|it| it.groups.contains_key(key))
                };
                let mut others = (0..SOURCES).filter(|other| *other != at);
                let mut begun = (0..GROUPS).filter(|key| self.is_begun(*key));
                if self.is_ended && self.route == Some(at) {
                    return begun.next().is_none() && !others.any(is_known);
                }
                !begun.any(|key| {
                    let is_left = self.writers.get(&key) == Some(&at)
                        && others.clone().any(|at| has(at, &key));
                    is_left
                        || [&self.charged, &self.cuts, &self.rejoined]
                            .iter()
                            .any(|it| it.contains(&key))
                })
            }
            // It counts what any source ended as an ask of the route, too.
            9 => {
                let is_counted = self.charged.contains(&key)
                    || self.route != Some(at) && self.cuts.contains(&key);
                // Nor does it wait after the last one for another source that may still bring the group.
                let mut others =
                    (self.sources.iter().enumerate()).filter(|(other, _)| *other != at);
                let is_owed = others.any(|(_, it)| {
                    it.as_ref()
                        .is_some_and(|it| it.is_known && !it.groups.contains_key(&key))
                });
                !is_counted
                    && !self.rejoined.contains(&key)
                    && !(self.cuts.contains(&key) && is_owed)
            }
            _ => true,
        }
    }

    fn step(&mut self, op: u8, key: u64) {
        let at = usize::from(op / 16) % SOURCES;
        let one = key..key + 1;
        match op % 16 {
            0 | 1 => {
                if self.route != Some(at) && !self.is_ended {
                    let source = self.sources[at].get_or_insert_with(blank);
                    source.is_known = true;
                    source.below = None;
                    self.routes.serve_from(source.copy.consume(), None);
                    self.writers
                        .retain(|key, _| !source.groups.contains_key(key));
                    self.route = Some(at);
                    self.cuts.clear();
                    self.charged.clear();
                    self.rejoined.extend(source.groups.keys());
                    self.from = self.got.last_key_value().map_or(0, |(key, _)| *key);
                    for (_, source) in self.sources.iter_mut().enumerate().filter(|it| it.0 != at) {
                        if let Some(source) = source {
                            source.below = Some(source.below.unwrap_or(u64::MAX).min(self.from));
                        }
                    }
                }
            }
            2..=8 => {
                let got = self.got.get(&key).map_or(0, |it| it.frames);
                if let Some(source) = &mut self.sources[at]
                    && source.begin(key)
                {
                    let next = source.groups[&key].written.max(got) + 1;
                    source.write(key, next.min(length(key)));
                    self.made.insert(key);
                    self.writers.insert(key, at);
                }
            }
            9 => {
                let source = self.sources[at].as_mut();
                if let Some(source) = source
                    && let Some(part) = source.groups.get_mut(&key)
                    && let Some(writer) = part.writer.take()
                {
                    source.groups.remove(&key);
                    if self.route == Some(at) {
                        &mut self.cuts
                    } else {
                        &mut self.charged
                    }
                    .insert(key);
                    let _ = writer
                        .handle()
                        .abort(Error::Stream(StreamError::DeliveryTimeout));
                }
            }
            10 | 11 => {
                if let Some(source) = &mut self.sources[at]
                    && !source.groups.contains_key(&key)
                    && !self.never.contains(&key)
                {
                    source.dropped.insert(key);
                    self.refused.insert(key);
                    source.requests.drop_groups(one).expect("it is there");
                }
            }
            12 => {
                if let Some(source) = &mut self.sources[at] {
                    source.copy.skip_groups(one);
                    self.never.insert(key);
                    self.line = format!("skip {key} ");
                }
            }
            13 | 14 => {
                if let Some(source) = self.sources[at].take() {
                    let gone = || Error::Stream(StreamError::Session(SessionError::Internal));
                    if self.route != Some(at) {
                        self.charged.extend(source.groups.keys());
                    }
                    for part in source.groups.into_values() {
                        if let Some(writer) = part.writer {
                            let _ = writer.handle().abort(gone());
                        }
                    }
                    let _ = source.copy.abort(gone());
                    if self.route == Some(at) {
                        self.route = None;
                    }
                }
            }
            _ => {
                if let Some(at) = self.route
                    && !self.is_ended
                    && key == 0
                {
                    let source = self.sources[at].as_mut().expect("it serves");
                    source
                        .copy
                        .finish_at(Position::group(GROUPS))
                        .expect("no group after that");
                    self.routes.end(Ok(()));
                    self.is_ended = true;
                }
            }
        }
    }

    /// What the reader gets now, and what each source is asked for.
    fn tell(&mut self) {
        let waiter = fresh();
        let skipped = std::mem::take(&mut self.line);
        let mut end = "";
        let mut is_through = false;
        let before: BTreeMap<_, _> = (self.got.iter())
            .map(|(key, got)| (*key, (got.frames, got.end)))
            .collect();
        // The end may show only once the last group was read.
        for _ in 0..3 {
            for _ in 0..64 {
                match self.reader.poll_recv_group(&fresh()) {
                    Poll::Ready(Ok(Some(group))) => {
                        let start = group.start;
                        let got = Got {
                            group: Some(group),
                            frames: 0,
                            end: "",
                        };
                        let had = self.got.insert(start, got);
                        assert!(had.is_none(), "{start} twice");
                    }
                    Poll::Ready(Ok(None)) => {
                        is_through = true;
                        break;
                    }
                    Poll::Ready(Err(_)) => {
                        end = "fails ";
                        break;
                    }
                    Poll::Pending => break,
                }
            }
            for (key, got) in &mut self.got {
                while let Some(group) = &mut got.group {
                    match group.poll_read_frame(&fresh()) {
                        Poll::Ready(Ok(Some(frame))) => {
                            assert_eq!(frame.payload[..], [*key as u8, got.frames as u8]);
                            got.frames += 1;
                            continue;
                        }
                        Poll::Ready(Ok(None)) => got.end = "whole ",
                        Poll::Ready(Err(_)) => got.end = "cut ",
                        Poll::Pending => break,
                    }
                    // moq keeps a copy that was replaced for as long as someone has a group of it.
                    got.group = None;
                }
            }
            // Its sessions end once nothing is left to bring. moq waits for that of the route, and the port only for the groups.
            let is_settled = |key: u64| {
                let is_read = self.got.get(&key).is_some_and(|it| !it.end.is_empty());
                // The route doesn't have it, and neither does one that may still bring it.
                let is_lost = (self.sources.iter().flatten()).all(|it| {
                    !it.is_known
                        || it.dropped.contains(&key)
                        || it.below.is_some_and(|below| key >= below)
                });
                is_read || self.never.contains(&key) || is_lost
            };
            if self.is_ended && self.route.is_some() && (0..GROUPS).all(is_settled) {
                self.sources = std::array::from_fn(|_| None);
                self.route = None;
            }
        }
        for (key, got) in &self.got {
            if before.get(key) != Some(&(got.frames, got.end)) && (got.frames, got.end) != (0, "") {
                self.text
                    .push_str(&format!("group {key} has {} {}", got.frames, got.end));
            }
        }
        self.text.push_str(&skipped);
        let mut lost = BTreeSet::new();
        while let Poll::Ready((run, hole)) = self.reader.poll_drop(&waiter) {
            if matches!(hole, track::Hole::Drop) {
                lost.extend(run.filter(|key| *key < GROUPS && !self.got.contains_key(key)));
            }
        }
        // For what is from before the route, moq fails the reader when the track ends, and doesn't say it before. The port does.
        lost.retain(|key| *key >= self.from && !self.lost.contains(key));
        for key in &lost {
            self.text.push_str(&format!("drop {key} "));
        }
        self.lost.extend(lost);
        for source in self.sources.iter_mut().flatten() {
            source.listen();
        }
        // moq asks a source that was replaced for less at times, never the one that serves.
        for key in 0..GROUPS {
            let has = |at: usize| {
                self.sources[at]
                    .as_ref()
                    .is_some_and(|it| it.groups.contains_key(&key))
            };
            if self
                .route
                .is_some_and(|at| self.is_asked(at, key) && !has(at) && !self.lacks(at, key))
            {
                self.text.push_str(&format!("asks {key} "));
            }
        }
        // It says so once it gave out the last group. The port waits for the end of each.
        if is_through && !(0..GROUPS).any(|key| self.is_begun(key)) {
            end = "over ";
        }
        self.is_over = !end.is_empty();
        self.text.push_str(end);
        self.text.push('\n');
    }
}

pub fn real(script: &[u8], _: bool) -> String {
    let mut runner = Runner::new();
    for step in script[1..].chunks(2) {
        let key = u64::from(step.get(1).copied().unwrap_or(0)) % GROUPS;
        assert!(runner.is_step(step[0], key), "not a script");
        runner.step(step[0], key);
        runner.tell();
        if runner.is_over {
            break;
        }
    }
    runner.text
}

/// Makes up a script.
pub fn script(below: &mut dyn FnMut(u64) -> u64) -> Vec<u8> {
    let mut script = vec![64];
    let ops: &[u64] = match below(3) {
        0 => &[0, 2, 3, 4, 5, 6, 7, 8],
        1 => &[0, 0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 13],
        _ => &[0, 0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 13, 15],
    };
    let mut runner = Runner::new();
    // Most scripts are about one group, as few of random ones cut it twice, or have it go on from one source to the next.
    let (one, most) = (below(GROUPS), below(4));
    // Every fourth one goes on to the end of the track, which a random one of any length hardly gets to.
    let is_through = below(4) == 0;
    let most = if is_through { 0 } else { most };
    for _ in 0..4 + below(if is_through { 160 } else { 60 }) {
        let mut op = (ops[below(ops.len() as u64) as usize] + 16 * below(SOURCES as u64)) as u8;
        let mut key = if below(4) < most { one } else { below(GROUPS) };
        if is_through
            && below(8) != 0
            && let Some(at) = runner.route
        {
            (op, key) = match below(24) {
                0 => (15, 0),
                1 => (12 + 16 * at as u8, key),
                _ => (2 + 16 * at as u8, key),
            };
        }
        if runner.is_over {
            break;
        }
        if runner.is_step(op, key) {
            script.extend([op, key as u8]);
            runner.step(op, key);
            runner.tell();
        }
    }
    script
}
