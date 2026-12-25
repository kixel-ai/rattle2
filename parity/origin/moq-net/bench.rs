//! What judges in a script's origin, by moq's own judge and standby. `rattle/moq_origin/src/bench.rt` says what each step means, and this
//! does the same with moq's. The script makes up what the copies say.

use super::super::super::follow::{Following, follow_twin};
use super::super::super::rival::{Examine, Examined, Watched};
use super::super::super::standby::lag_twin::{
    IS_LOOKING, MADE_UP, MadeUp, OPENS, STANDBY, made_up, time,
};
use super::super::super::standby::{self, Standby, Verdict};
use super::super::judge_twin::IS_SILENT;
use super::*;

const NEW: MadeUp = MadeUp {
    reports: Vec::new(),
    is_accepted: false,
    is_over: false,
    debts: [(Some(0), false); 4],
    reach: None,
    budget: Duration::ZERO,
};

pub(super) struct Bench {
    timers: Deadlines,
    /// How many tracks were read.
    count: u64,
    judge: Option<Judged>,
    standby: Option<Pair>,
    sweep: Option<Examined>,
    sweeps: u64,
    /// Of the tracks that a script makes up.
    track: track::Producer,
    follower: Option<Follower>,
    /// The source of the next broadcast that it gets.
    next: Option<broadcast::Producer>,
}

/// Somebody who follows a path.
struct Follower {
    following: Following,
    /// The broadcast that it got last, until that closes.
    open: Option<(broadcast::Producer, broadcast::Consumer)>,
    last: Option<broadcast::WeakConsumer>,
}

struct Judged {
    task: JudgeTask,
    probes: kio::Producer<Probes>,
    /// How it was last shown.
    seen: String,
}

struct Pair {
    standby: Standby,
    budget: Duration,
    has_copy: bool,
    settling: Option<Instant>,
}

/// What readers put up with, by its number.
fn patience(number: u8) -> Duration {
    standby::budget(
        [
            Duration::from_secs(1),
            Duration::ZERO,
            Duration::from_secs(4),
            Duration::MAX,
        ][usize::from(number % 4)],
    )
}

fn reach(number: u8) -> Option<(u64, usize)> {
    (number % 8 != 0).then(|| (u64::from(number / 8 % 4), usize::from(number % 8)))
}

fn millis(at: Instant) -> u64 {
    time(at) / 1_000_000
}

impl Bench {
    pub(super) fn new() -> Self {
        MADE_UP.with_borrow_mut(HashMap::clear);
        follow_twin::MADE_UP.set(None);
        Self {
            timers: Deadlines::new(Instant::ZERO),
            count: 0,
            judge: None,
            standby: None,
            sweep: None,
            sweeps: 0,
            track: track::Producer::new(
                Arc::new(broadcast::Info::default()),
                "video",
                track::Info::default(),
            ),
            follower: None,
            next: None,
        }
    }

    /// Which probe reads this track.
    fn probe(&self, track: u8) -> Option<u64> {
        let state = self.judge.as_ref()?.probes.read();
        Some(state.fronts.get(&0)?.get(NAMES[usize::from(track % 3)])?.id)
    }

    /// Changes what moq's judge knows of a track.
    fn change(&self, track: u8, change: impl FnOnce(&mut Probe)) {
        let Some(judge) = &self.judge else { return };
        let mut state = judge.probes.write().ok().expect("it is open");
        let probe = state
            .fronts
            .get_mut(&0)
            .and_then(|it| it.get_mut(NAMES[usize::from(track % 3)]));
        if let Some(probe) = probe {
            change(probe);
        }
    }
}

const NAMES: [&str; 3] = ["one", "two", "three"];

impl Runner {
    fn judge(&mut self, path: Path, identity: Identity) {
        let shared = self.producer.shared.clone();
        let watch = shared.lock().watch(&shared, &path);
        let probes = kio::Producer::<Probes>::default();
        let timers = self.bench.timers.clone();
        let task = JudgeTask {
            twin: Default::default(),
            shared,
            path,
            identity,
            probes: probes.consume(),
            watch,
            seen: 0,
            horizons: Vec::new(),
            pass: VecDeque::new(),
            turned: false,
            doublings: 0,
            rival: None,
            heard: HashMap::new(),
            sweep: (None, 0),
            quiet: crate::clock::Deadline::new(&timers),
            timers,
        };
        MADE_UP.with_borrow_mut(|all| all.retain(|id, _| *id == STANDBY));
        self.bench.judge = Some(Judged {
            task,
            probes,
            seen: String::new(),
        });
    }

    pub(super) fn bench(&mut self, bytes: &mut Bytes) {
        let bench = &mut self.bench;
        match bytes.byte() % 32 {
            0 => {
                let path = path(bytes.byte());
                let identity = identity(bytes.byte());
                self.judge(path, identity);
            }
            1 => {
                let track = bytes.byte();
                let horizon = bytes.horizon();
                let budget = patience(bytes.byte());
                bench.count += 1;
                let id = bench.count;
                let last = bench.probe(track);
                let Some(judge) = &bench.judge else { return };
                MADE_UP.with_borrow_mut(|all| {
                    last.map(|it| all.remove(&it));
                    all.insert(id, MadeUp { budget, ..NEW });
                });
                let probe = Probe {
                    id,
                    horizon,
                    weak: bench.track.weak(),
                    copy: None,
                    owes: false,
                    swept: 0,
                    sweep: Arc::default(),
                    wake: Waker::noop().clone(),
                };
                let mut state = judge.probes.write().ok().expect("it is open");
                state
                    .fronts
                    .entry(0)
                    .or_default()
                    .insert(NAMES[usize::from(track % 3)].into(), probe);
            }
            2 => {
                let track = bytes.byte();
                let Some(judge) = &bench.judge else { return };
                let mut state = judge.probes.write().ok().expect("it is open");
                state
                    .fronts
                    .entry(0)
                    .or_default()
                    .remove(NAMES[usize::from(track % 3)]);
            }
            3 => {
                let [track, far] = std::array::from_fn(|_| bytes.byte());
                if let Some(id) = bench.probe(track) {
                    made_up(id, |it| it.reach = reach(far));
                    bench.change(track, |it| it.owes = far / 32 == 7);
                }
            }
            4 => {
                let [track, is_news] = std::array::from_fn(|_| bytes.byte());
                if let Some(id) = bench.probe(track) {
                    made_up(id, |it| {
                        it.is_accepted = true;
                        it.reports = if is_news % 4 > 0 {
                            vec![(0, 0)]
                        } else {
                            Vec::new()
                        };
                    });
                    bench.change(track, |_| {});
                }
            }
            5 => {
                let track = bytes.byte();
                let sweeps = bench.judge.as_ref().map_or(0, |it| it.task.sweep.1);
                bench.change(track, |it| it.swept = sweeps);
            }
            6 | 7 => {
                let span =
                    [5, 20, 250, 1000, 1000, 2000, 5000, 20000][usize::from(bytes.byte() % 8)];
                bench.timers.advance(
                    bench
                        .timers
                        .now()
                        .saturating_add(Duration::from_millis(span)),
                );
                self.look();
            }
            8 => {
                let budget = patience(bytes.byte());
                let doublings = (bytes.byte() % 4).into();
                MADE_UP.with_borrow_mut(|all| all.insert(STANDBY, NEW));
                OPENS.set(Some(STANDBY));
                let standby = Standby::new(Ok(None), budget, doublings, &bench.timers);
                bench.standby = Some(Pair {
                    standby,
                    budget,
                    has_copy: false,
                    settling: None,
                });
                self.look();
            }
            9 => {
                let [group, first, count] = std::array::from_fn(|_| bytes.byte());
                let first = u64::from(first % 8);
                let frames = first..=first + u64::from(count % 4);
                made_up(STANDBY, |it| {
                    let frames = frames.filter(|_| it.is_accepted);
                    it.reports = frames.map(|frame| ((group % 4).into(), frame)).collect();
                });
                self.look();
            }
            10 => {
                let [group, debt] = std::array::from_fn(|_| bytes.byte());
                let lacking = (debt % 16 < 12).then(|| (debt % 16).into());
                made_up(STANDBY, |it| {
                    it.debts[usize::from(group % 4)] = (lacking, debt / 16 % 2 == 1)
                });
                self.look();
            }
            11 => {
                let far = bytes.byte();
                if let Some(pair) = &mut bench.standby {
                    pair.has_copy = far / 32 != 7;
                    made_up(STANDBY, |it| it.reach = reach(far));
                }
                self.look();
            }
            12 => {
                let [widest, settling] = std::array::from_fn(|_| bytes.byte());
                let until = bench
                    .timers
                    .now()
                    .saturating_add(Duration::from_millis(u64::from(settling / 2) * 100));
                if let Some(pair) = &mut bench.standby {
                    pair.budget = patience(widest);
                    made_up(STANDBY, |it| it.is_over |= widest / 4 % 8 == 7);
                    pair.settling = (settling % 2 == 1).then_some(until);
                }
                self.look();
            }
            13 => {
                made_up(STANDBY, |it| it.is_accepted = true);
                self.look();
            }
            14 => {
                bench.sweeps += 1;
                bench.sweep = Some(Examined::new(bench.sweeps));
            }
            15 => self.sweep(bytes),
            16 => {
                let pin = bytes.byte();
                follow_twin::MADE_UP.set(Some(Default::default()));
                let pin = (pin % 3 == 2).then(|| identity(pin / 3));
                let following = self
                    .producer
                    .consume()
                    .follow(path(1), pin)
                    .expect("it may");
                self.bench.follower = Some(Follower {
                    following,
                    open: None,
                    last: None,
                });
                self.follow();
            }
            17 => {
                let [kind, who] = std::array::from_fn(|_| bytes.byte());
                let event = RouteEvent {
                    kind: [
                        RouteKind::Start,
                        RouteKind::Update,
                        RouteKind::Restart,
                        RouteKind::End,
                        RouteKind::Offline,
                    ][usize::from(kind % 5)],
                    announce: Announce {
                        prefix: path((kind / 5 % 4).saturating_sub(2)),
                        route: RouteInfo {
                            identity: Some(identity(who)),
                            ..RouteInfo::new()
                        },
                    },
                };
                follow_twin::MADE_UP
                    .with_borrow_mut(|it| it.as_mut().map(|it| it.events.push_back(event)));
                self.follow();
            }
            18 => {
                let [is, answer] = std::array::from_fn(|_| bytes.byte());
                let Some(Follower { open, last, .. }) = &mut bench.follower else {
                    return;
                };
                bench.next = None;
                if is % 2 == 1 {
                    *open = None;
                }
                let answer = match answer % 8 {
                    0..=3 => {
                        let who = answer / 8 % 7;
                        let identity = who.checked_sub(1).map(identity);
                        let source = broadcast::Info {
                            identity,
                            ..broadcast::Info::default()
                        }
                        .produce();
                        Some(Ok(source.consume())).inspect(|_| bench.next = Some(source))
                    }
                    4 => last.as_ref().map(|it| Ok(it.consume())),
                    5 => Some(Err(Error::Stream(crate::StreamError::Unroutable))),
                    _ => None,
                };
                follow_twin::MADE_UP.with_borrow_mut(|it| {
                    let it = it.as_mut().expect("somebody follows");
                    it.is_moved = is / 2 % 2 == 1;
                    it.is_told |= is / 4 % 2 == 1;
                    it.answer = answer;
                });
                self.follow();
            }
            _ => {}
        }
    }

    /// The follower gets all that it can.
    fn follow(&mut self) {
        let Some(follower) = &mut self.bench.follower else {
            return;
        };
        let mut said = String::new();
        while let Poll::Ready(result) = follower.following.poll_available(&kio::Waiter::noop()) {
            said += match result {
                Ok(None) => "gone ",
                Ok(Some(broadcast)) => {
                    follower.last = Some(broadcast.weak());
                    if let Some(source) = self.bench.next.take() {
                        follower.open = Some((source, broadcast));
                    }
                    "got "
                }
                Err(_) => "refused ",
            };
        }
        let (is_asking, is_settling) = follower.following.shown();
        self.text += &said;
        self.put("follows", bit(is_asking, 1) | bit(is_settling, 2));
        follow_twin::MADE_UP.with_borrow_mut(|it| it.as_mut().map(|it| it.answer = None));
    }

    fn sweep(&mut self, bytes: &mut Bytes) {
        let [bits, watched, sent, accepted] = std::array::from_fn(|_| bytes.byte());
        let now = self.bench.timers.now();
        let Some(sweep) = &mut self.bench.sweep else {
            return;
        };
        let routes: Vec<u64> = (0..8).filter(|bit| bits >> bit & 1 == 1).collect();
        let ago = |span: u8| now.saturating_sub(Duration::from_millis(u64::from(span) * 100));
        let watched = (watched / 64 != 3).then(|| Watched {
            route: (watched % 8).into(),
            sent: ago(sent),
            accepted: (accepted % 2 == 1).then(|| ago((accepted / 2).min(sent))),
        });
        match sweep.step(
            &routes,
            watched,
            accepted / 32 == 7,
            patience(sent % 4),
            now,
        ) {
            Examine::Done => self.word("done"),
            Examine::Move => self.word("move"),
            Examine::Until(at) => self.put("until", millis(at)),
            Examine::Wait => self.word("wait"),
        }
    }

    /// The standby has a look.
    fn look(&mut self) {
        let Some(Pair {
            standby,
            budget,
            has_copy,
            settling,
        }) = &mut self.bench.standby
        else {
            return;
        };
        let copy = has_copy.then(|| self.bench.track.consume());
        let mut said = Vec::new();
        IS_LOOKING.set(true);
        for _ in 0..3 {
            match standby.poll(copy.as_ref(), *budget, *settling, &kio::Waiter::noop()) {
                Poll::Ready(Verdict::Lagged) => said.push("lagged"),
                Poll::Ready(Verdict::Quiet) => said.push("quiet"),
                Poll::Pending => break,
            }
        }
        IS_LOOKING.set(false);
        let (until, owed, is_over) = standby.shown();
        let accepted = standby.accepted();
        let is_waiting = said.len() < 3;
        for word in said {
            self.word(word);
        }
        match until {
            _ if !is_waiting => {}
            _ if is_over => self.word("over"),
            until => self.put("until", millis(until.expect("it waits"))),
        }
        for [group, first, last, at, latest] in owed {
            self.put("owed", group);
            self.put("from", first);
            self.put("to", last);
            self.put("at", at / 1_000_000);
            self.put("latest", latest / 1_000_000);
        }
        if let Some(at) = accepted {
            self.put("accepted", millis(at));
        }
    }

    /// The judge does all that it can. Whether it found the stream silent.
    pub(super) fn judges(&mut self) -> bool {
        let Some(judge) = &mut self.bench.judge else {
            return false;
        };
        let path = judge.task.path.clone();
        while judge.task.step(&kio::Waiter::noop()).is_ready() {
            if IS_SILENT.take() {
                self.word("silent");
                self.put_table(&path);
                return true;
            }
        }
        OPENS.set(None);
        false
    }

    /// Shows the judge, if it changed.
    pub(super) fn show_judge(&mut self) {
        let Some(judge) = &mut self.bench.judge else {
            return;
        };
        MADE_UP.with_borrow_mut(|all| {
            all.iter_mut()
                .filter(|(id, _)| **id != STANDBY)
                .for_each(|(_, it)| it.reports.clear())
        });
        let mut state = String::new();
        if let Some(rival) = &judge.task.rival {
            let word = match rival.reach {
                RivalReach::Idle => "idle",
                RivalReach::Asking(_) => "waiting",
                RivalReach::Attached(_) => "attached",
                RivalReach::Spent => "spent",
            };
            state += &format!("rival {} {word} ", rival.route);
        }
        if judge.task.sweep.0.is_some() {
            state += &format!("sweep {} ", judge.task.sweep.1);
        }
        if let Some(at) = judge.task.quiet.deadline() {
            state += &format!("until {} ", millis(at));
        }
        if state != judge.seen {
            self.text += "judge ";
            self.text += &state;
            judge.seen = state;
        }
    }
}
