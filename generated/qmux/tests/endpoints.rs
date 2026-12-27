//! Checks every schedule of two translated endpoints with `klaw`, which a bounded transport joins. No proof about one of
//! them says that they go on together: the credit of a reader and the reason of a close have to arrive.
//!
//! The client sends a few bytes on one stream, waits until its transport took them, and closes. The server reads them, and
//! may close at any time. A task sleeps until its endpoint asks for it, and the transport has room for a few records.
//!
//! An endpoint can't be cloned or compared, so a state has all that it was asked so far, which is enough to make it again.
//! States are the same if their endpoints answer the same to all that [`probe`] asks. `states_that_are_the_same_go_on_alike`
//! checks that this holds.

// Miri would take hours for all schedules.
#![cfg(all(target_pointer_width = "64", not(miri)))]

use klaw::{Checker, Disabled, Error, Fair, Fairness, Machine, Property, Stats, Trace};
use qmux::{Cause, Config, End, Endpoint, Fail, VarInt, Version, Wake};
use std::collections::{HashMap, VecDeque};
use std::hash::{Hash, Hasher};

const CLIENT: usize = 0;
const SERVER: usize = 1;
const BYE: &[u8] = b"bye";
const ENOUGH: &[u8] = b"enough";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Bug {
    None,
    /// Doesn't wake the driver as a reader gives its credit back.
    LostCredit,
    /// Ends the transport as soon as the endpoint is closed, though it didn't send the reason yet.
    EarlyEnd,
    /// Has a reader do something else after each lease, before it waits for more.
    Pause,
}

/// What an endpoint was asked.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Call {
    Record(Vec<u8>),
    Ended,
    Transmit,
    Transmitted,
    Open,
    Write(u8),
    Finish,
    HasEnded,
    Accept,
    /// Takes what there is.
    Read,
    /// Takes all there is, until it waits.
    ReadAll,
    Close(&'static [u8]),
    Connected,
}

/// What makes an endpoint again, which says no more than [`Side::probed`] does.
#[derive(Clone, Debug, Default)]
struct Calls(Vec<Call>);

impl PartialEq for Calls {
    fn eq(&self, _: &Calls) -> bool {
        true
    }
}

impl Eq for Calls {}

impl Hash for Calls {
    fn hash<H: Hasher>(&self, _: &mut H) {}
}

/// What it answered.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Answer {
    Done,
    /// It wakes the task later.
    Wait,
    Lost,
    /// Only [`probe`] asks for what can't be.
    Refused,
    Record(Vec<u8>),
    Count(usize),
    Bytes(Vec<u8>, bool),
    Woken(Vec<String>),
    Seen(String),
}

/// What an application does next.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Task {
    Open,
    Write {
        left: u8,
    },
    Finish,
    /// The transport has to take all of it.
    Taken,
    Close,
    Accept,
    Read,
    /// The peer has to say that it closed.
    Closing,
    Done,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Side {
    calls: Calls,
    /// What [`probe`] says of its endpoint.
    probed: Vec<Answer>,
    task: Task,
    is_task_awake: bool,
    is_driver_awake: bool,
    /// Whether the writer waits for credit.
    is_blocked: bool,
    received: Vec<u8>,
    is_finished: bool,
    /// Whether it lost the stream, for its credit.
    is_evicted: bool,
    /// Its driver won't send any more.
    is_ended: bool,
    /// Why the connection ended, for this side.
    cause: Option<Told>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Told {
    Here(Vec<u8>),
    ByPeer(Vec<u8>),
    Otherwise,
}

/// What a transport carries one way.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Item {
    Record(Vec<u8>),
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Bounds {
    bytes: u8,
    /// What the server lets the client send ahead of its reader.
    window: u32,
    /// How many records the transport holds each way.
    room: usize,
    /// Whether the server may close at any time.
    closes: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct World {
    sides: [Side; 2],
    /// What each side sent that didn't arrive yet.
    ways: [VecDeque<Item>; 2],
    may_close: bool,
    bounds: Bounds,
    bug: Bug,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Event {
    /// The driver of this side writes at most one record.
    Drive(usize),
    /// The application of this side makes its next call.
    Run(usize),
    /// Something arrives at this side.
    Arrive(usize),
    /// The server gives up.
    GiveUp,
}

fn endpoint(side: usize, bounds: Bounds) -> Endpoint {
    let config = Config {
        version: Version::QMux02,
        is_server: side == SERVER,
        max_streams: VarInt::from_u32(1),
        receive_window: VarInt::from_u32(bounds.window),
        stream_receive_window: VarInt::from_u32(1000),
        send_window: 1000,
        ping_interval: None,
        send_fairness: true,
        // Nothing ends just because time passes.
        idle_timeout: None,
        max_record_size: VarInt::from_u32(16382),
        max_datagram_frame_size: None,
        datagram_receive_buffer: 0,
        datagram_send_buffer: 0,
        handshake_timeout: None,
        rtt_interval: None,
        jitter: 0,
    };
    Endpoint::new(config, None, 0).expect("its limits are valid")
}

/// The only stream there is.
fn stream() -> VarInt {
    VarInt::from_u32(2)
}

fn refused(fail: Fail) -> Answer {
    match fail {
        Fail::ConnectionLost => Answer::Lost,
        _ => Answer::Refused,
    }
}

fn answer(it: &mut Endpoint, call: &Call) -> Answer {
    match call {
        Call::Record(record) => it.handle_record(record, 0),
        Call::Ended => it.transport_closed(),
        Call::Transmitted => it.transmitted(),
        Call::Transmit => return it.transmit(0).map_or(Answer::Wait, Answer::Record),
        Call::Open => {
            return match it.open(true, None, 0) {
                Ok(Some(id)) => {
                    assert_eq!(id.get(), stream().get());
                    Answer::Done
                }
                Ok(None) => Answer::Wait,
                Err(fail) => refused(fail),
            };
        }
        Call::Write(count) => {
            return match it.write(stream(), &vec![7; *count as usize]) {
                Ok(Some(count)) => Answer::Count(count),
                Ok(None) => Answer::Wait,
                Err(fail) => refused(fail),
            };
        }
        Call::Finish => {
            return it.finish(stream()).map_or_else(refused, |()| Answer::Done);
        }
        Call::HasEnded => {
            return match it.ended(stream()) {
                Ok(Some(End::Finished)) => Answer::Done,
                Ok(None) => Answer::Wait,
                Ok(Some(_)) => Answer::Refused,
                Err(fail) => refused(fail),
            };
        }
        Call::Accept => {
            return match it.accept(true) {
                Ok(Some(_)) => Answer::Done,
                Ok(None) => Answer::Wait,
                Err(fail) => refused(fail),
            };
        }
        Call::Read => {
            return match it.lease(stream(), 1) {
                Ok(Some(lease)) => {
                    let bytes = it.leased(stream()).to_vec();
                    it.give_back(stream(), lease.len, None);
                    Answer::Bytes(bytes, lease.fin)
                }
                Ok(None) => Answer::Wait,
                Err(fail) => refused(fail),
            };
        }
        Call::ReadAll => {
            let mut all = Vec::new();
            loop {
                match answer(it, &Call::Read) {
                    Answer::Bytes(bytes, fin) => {
                        all.extend(bytes);
                        if fin {
                            return Answer::Bytes(all, true);
                        }
                    }
                    Answer::Wait if !all.is_empty() => return Answer::Bytes(all, false),
                    other => return other,
                }
            }
        }
        Call::Close(reason) => it.close(VarInt::from_u32(42), reason),
        Call::Connected => {
            return match it.closed() {
                true => Answer::Done,
                false => Answer::Wait,
            };
        }
    }
    Answer::Done
}

/// An endpoint that was asked all this.
fn again(side: usize, bounds: Bounds, calls: &Calls) -> Endpoint {
    let mut it = endpoint(side, bounds);
    for call in &calls.0 {
        answer(&mut it, call);
        while it.next_wake().is_some() {}
    }
    it
}

/// All that a later call can depend on: whoever waits, what is left to send or read, and the credit both ways.
fn probe(side: usize, bounds: Bounds, calls: &Calls) -> Vec<Answer> {
    let mut found = Vec::new();
    let mut ask = |it: &mut Endpoint, call: Call| {
        let answered = answer(it, &call);
        let is_over = !matches!(answered, Answer::Record(_));
        let woken = std::iter::from_fn(|| it.next_wake());
        let mut woken: Vec<String> = woken.map(|it| format!("{it:?}")).collect();
        // Each calls whoever waits, in any order.
        woken.sort();
        let (stats, progress) = (it.stats(), it.progress(stream()));
        let flags = (
            it.is_closed(),
            it.is_drained(),
            it.is_established(),
            it.timeout(),
        );
        found.extend([
            answered,
            Answer::Woken(woken),
            Answer::Seen(format!("{flags:?} {stats:?} {progress:?}")),
        ]);
        is_over
    };
    // The end of the transport wakes everyone.
    ask(&mut again(side, bounds, calls), Call::Ended);
    let mut it = again(side, bounds, calls);
    while !ask(&mut it, Call::Transmit) {
        ask(&mut it, Call::Transmitted);
    }
    // More than there can be credit for.
    for call in [
        Call::HasEnded,
        Call::Write(200),
        Call::Accept,
        Call::Read,
        Call::Finish,
    ] {
        ask(&mut it, call);
        while !ask(&mut it, Call::Transmit) {}
    }
    found
}

impl World {
    fn new(bounds: Bounds, bug: Bug) -> World {
        let side = |task| Side {
            calls: Calls::default(),
            probed: Vec::new(),
            task,
            is_task_awake: true,
            is_driver_awake: true,
            is_blocked: false,
            received: Vec::new(),
            is_finished: false,
            is_evicted: false,
            is_ended: false,
            cause: None,
        };
        World {
            sides: [side(Task::Open), side(Task::Accept)],
            ways: [VecDeque::new(), VecDeque::new()],
            may_close: bounds.closes,
            bounds,
            bug,
        }
    }

    /// Makes the endpoint again, asks it, and wakes whoever it says.
    fn call(&mut self, side: usize, call: Call) -> Answer {
        let this = &mut self.sides[side];
        let mut it = again(side, self.bounds, &this.calls);
        let answered = answer(&mut it, &call);
        while let Some(wake) = it.next_wake() {
            match wake {
                Wake::Transmit if self.bug == Bug::LostCredit && call == Call::ReadAll => {}
                Wake::Transmit => this.is_driver_awake = true,
                _ => this.is_task_awake = true,
            }
        }
        this.calls.0.push(call);
        this.probed = probe(side, self.bounds, &this.calls);
        this.cause = it.cause().map(|cause| match cause {
            Cause::LocallyClosed { reason, .. } => Told::Here(reason),
            Cause::ApplicationClosed { reason, .. } => Told::ByPeer(reason),
            _ => Told::Otherwise,
        });
        assert_eq!(it.is_closed(), this.cause.is_some());
        let is_over = match self.bug {
            Bug::EarlyEnd => it.is_closed(),
            _ => it.is_drained(),
        };
        if is_over && !this.is_ended {
            this.is_ended = true;
            self.ways[side].push_back(Item::End);
        }
        answered
    }

    fn drive(&mut self, side: usize) -> Result<(), Disabled> {
        let this = &mut self.sides[side];
        if !this.is_driver_awake || this.is_ended || self.ways[side].len() >= self.bounds.room {
            return Err(Disabled);
        }
        // It only sleeps once there is nothing left.
        this.is_driver_awake = false;
        if let Answer::Record(record) = self.call(side, Call::Transmit) {
            // A close that is drained by this already ended the transport, which is after the record.
            let ended = self.ways[side].pop_back_if(|it| *it == Item::End);
            self.ways[side].push_back(Item::Record(record));
            self.ways[side].extend(ended);
            self.call(side, Call::Transmitted);
            self.sides[side].is_driver_awake = true;
        }
        Ok(())
    }

    fn run(&mut self, side: usize) -> Result<(), Disabled> {
        let this = &mut self.sides[side];
        if !this.is_task_awake || this.task == Task::Done {
            return Err(Disabled);
        }
        this.is_task_awake = false;
        this.is_blocked = false;
        let task = this.task;
        let answered = self.call(
            side,
            match task {
                Task::Open => Call::Open,
                Task::Write { left } => Call::Write(left),
                Task::Finish => Call::Finish,
                Task::Taken => Call::HasEnded,
                Task::Close => Call::Close(BYE),
                Task::Accept => Call::Accept,
                Task::Read if self.bug == Bug::Pause => Call::Read,
                Task::Read => Call::ReadAll,
                Task::Closing => Call::Connected,
                Task::Done => unreachable!("it returned above"),
            },
        );
        let this = &mut self.sides[side];
        this.task = match (task, answered) {
            (_, Answer::Wait) => {
                this.is_blocked = matches!(task, Task::Write { .. });
                return Ok(());
            }
            (Task::Closing, _) => Task::Done,
            (_, Answer::Lost) => Task::Closing,
            (Task::Open, _) => Task::Write {
                left: self.bounds.bytes,
            },
            (Task::Write { left }, Answer::Count(count)) => match left - count as u8 {
                0 => Task::Finish,
                left => Task::Write { left },
            },
            (Task::Finish, _) => Task::Taken,
            (Task::Taken, _) => Task::Close,
            (Task::Close, _) => Task::Closing,
            (Task::Accept, _) => Task::Read,
            (Task::Read, Answer::Bytes(bytes, fin)) => {
                this.received.extend(bytes);
                this.is_finished = fin;
                if !fin && self.bug != Bug::Pause {
                    // It waits already.
                    return Ok(());
                }
                if fin { Task::Closing } else { Task::Read }
            }
            (Task::Read, Answer::Refused) => {
                this.is_evicted = true;
                Task::Closing
            }
            it => unreachable!("{it:?}"),
        };
        // It goes on at once.
        self.sides[side].is_task_awake = true;
        Ok(())
    }

    fn arrive(&mut self, side: usize) -> Result<(), Disabled> {
        match self.ways[1 - side].pop_front().ok_or(Disabled)? {
            Item::Record(record) => self.call(side, Call::Record(record)),
            Item::End => self.call(side, Call::Ended),
        };
        Ok(())
    }

    fn is_blocked(&self) -> bool {
        self.sides[CLIENT].is_blocked
    }

    fn is_closed(&self) -> bool {
        self.sides.iter().all(|it| it.cause.is_some())
    }

    fn is_told(&self) -> bool {
        let [client, server] = &self.sides;
        let told = |here: &Side, there: &Side| match &here.cause {
            Some(Told::Here(reason)) => match &there.cause {
                Some(Told::ByPeer(it)) => it == reason,
                // Both closed before they heard of it.
                Some(Told::Here(_)) => true,
                _ => false,
            },
            Some(Told::ByPeer(_)) => true,
            _ => false,
        };
        told(client, server) && told(server, client)
    }

    fn is_at_rest(&self) -> bool {
        self.ways.iter().all(VecDeque::is_empty)
            && self
                .sides
                .iter()
                .all(|it| it.is_ended && it.task == Task::Done)
    }

    fn apply(&mut self, event: Event) -> Result<(), Disabled> {
        match event {
            Event::Drive(side) => self.drive(side),
            Event::Run(side) => self.run(side),
            Event::Arrive(side) => self.arrive(side),
            Event::GiveUp => {
                if !self.may_close || self.sides[SERVER].cause.is_some() {
                    return Err(Disabled);
                }
                self.may_close = false;
                self.call(SERVER, Call::Close(ENOUGH));
                Ok(())
            }
        }
    }
}

impl Machine for World {
    type Event = Event;

    fn step(&self, event: Event, cx: &mut klaw::Step<'_, Self>) -> Result<(), Disabled> {
        let mut next = self.clone();
        next.apply(event)?;
        cx.replace(next);
        Ok(())
    }

    fn invariant(&self) -> Result<(), &'static str> {
        let [client, server] = &self.sides;
        if server.is_evicted {
            return Err("a reader that keeps up has its stream");
        }
        if server.received.len() > self.bounds.bytes as usize {
            return Err("nothing arrives twice");
        }
        if server.is_finished && server.received.len() < self.bounds.bytes as usize {
            return Err("a stream ends after all of it");
        }
        // `Otherwise` is what a transport that ends without a reason leaves.
        if [client, server]
            .iter()
            .any(|it| it.cause == Some(Told::Otherwise))
        {
            return Err("whoever hears of the end hears why");
        }
        Ok(())
    }

    fn events(&self, out: &mut Vec<Event>) {
        for side in [CLIENT, SERVER] {
            out.extend([Event::Drive(side), Event::Run(side), Event::Arrive(side)]);
        }
        out.push(Event::GiveUp);
    }

    fn quiet(&self) -> Result<(), &'static str> {
        if self.is_blocked() {
            return Err("a blocked writer gets credit");
        }
        if !self.is_told() {
            return Err("the reason of a close arrives");
        }
        match self.is_at_rest() {
            true => Ok(()),
            false => Err("nobody sleeps with work left"),
        }
    }
}

impl Fair for World {
    type Class = Event;

    /// All goes on that can, but the server doesn't have to give up.
    fn fairness(&self, event: &Event, _: &Self, out: &mut Vec<Fairness<Event>>) {
        if *event != Event::GiveUp {
            out.push(Fairness::Weak(*event));
        }
    }
}

fn check(world: World) -> Result<Stats, Error<Trace<World>>> {
    klaw::checker(world)
        .fingerprint()
        .check()
        .map(|report| report.stats)
}

type CoverGoal = (&'static str, Box<dyn Fn(&World) -> bool + Sync>);

fn live(checker: Checker<World>, goals: Vec<CoverGoal>) -> Result<Stats, Error<Trace<World>>> {
    let mut checker = checker.fingerprint();
    for (name, goal) in goals {
        checker = checker.cover(name, goal);
    }
    checker
        .live(&[
            Property::leads_to(
                "a blocked writer gets credit",
                World::is_blocked,
                |it: &World| !it.is_blocked(),
            ),
            Property::leads_to(
                "the reason of a close arrives",
                |it: &World| it.sides.iter().any(|it| it.cause.is_some()),
                |it: &World| it.is_closed() && it.is_told(),
            ),
            Property::settles("both sides come to rest", World::is_at_rest),
        ])
        .map(|report| report.stats)
}

const TIGHT: Bounds = Bounds {
    bytes: 3,
    window: 2,
    room: 1,
    closes: false,
};

/// The server may give up at any time.
const CROSSING: Bounds = Bounds {
    bytes: 2,
    window: 1,
    room: 1,
    closes: true,
};

fn come_to_rest(bounds: Bounds, goals: Vec<CoverGoal>) {
    let world = World::new(bounds, Bug::None);
    let lively = live(klaw::checker(world), goals).unwrap_or_else(|error| panic!("{error}"));
    assert!(lively.quiet > 0, "nothing came to its end");
    println!("{bounds:?}: {lively:?}");
}

#[test]
fn every_schedule_comes_to_rest() {
    come_to_rest(
        TIGHT,
        vec![
            ("a blocked writer", Box::new(World::is_blocked)),
            (
                "the rest of the stream after a close",
                Box::new(|it: &World| {
                    let server = &it.sides[SERVER];
                    server.cause.is_some() && server.task == Task::Read && server.received.len() < 3
                }),
            ),
        ],
    );
    come_to_rest(Bounds { window: 1, ..TIGHT }, vec![]);
}

#[test]
fn more_room_changes_nothing() {
    come_to_rest(Bounds { room: 2, ..TIGHT }, vec![]);
}

/// Its schedules are most of all. A build without optimizations, for which `snek test` sets the variable, has one byte less to send.
#[test]
fn crossing_closes_come_to_rest() {
    let bounds = if option_env!("SNEK_SMOKE").is_some() {
        Bounds {
            bytes: 1,
            ..CROSSING
        }
    } else {
        CROSSING
    };
    if option_env!("SNEK_SMOKE").is_some() {
        come_to_rest(bounds, vec![]);
        for goal in [
            Box::new(|it: &World| {
                it.sides
                    .iter()
                    .all(|it| matches!(it.cause, Some(Told::Here(_))))
            }) as Box<dyn Fn(&World) -> bool>,
            Box::new(|it: &World| {
                it.sides[SERVER].cause.is_some()
                    && !it.sides[SERVER].is_ended
                    && it.ways[SERVER].len() == 1
            }),
            Box::new(|it: &World| it.is_blocked() && it.sides[CLIENT].cause.is_some()),
        ] {
            let found = klaw::checker(World::new(CROSSING, Bug::None)).find(goal);
            assert!(found.expect("no bound").is_some());
        }
    } else {
        come_to_rest(
            bounds,
            vec![
                (
                    "both closed before hearing of it",
                    Box::new(|it: &World| {
                        it.sides
                            .iter()
                            .all(|it| matches!(it.cause, Some(Told::Here(_))))
                    }),
                ),
                (
                    "the transport is full as the endpoint closes",
                    Box::new(|it: &World| {
                        it.sides[SERVER].cause.is_some()
                            && !it.sides[SERVER].is_ended
                            && it.ways[SERVER].len() == 1
                    }),
                ),
                (
                    "a blocked writer hears of a close",
                    Box::new(|it: &World| it.is_blocked() && it.sides[CLIENT].cause.is_some()),
                ),
            ],
        );
    }
}

/// What each event makes of a world.
fn successors(world: &World) -> Vec<Option<World>> {
    let mut events = Vec::new();
    world.events(&mut events);
    let next = |event| {
        let mut next = world.clone();
        next.apply(event).ok().map(|()| next)
    };
    events.into_iter().map(next).collect()
}

/// Whenever the search takes a world for one that it knows, though its endpoints were asked something else, each event makes
/// the same of both. Klaw's own audit would try every history there is, which are too many.
#[test]
fn states_that_are_the_same_go_on_alike() {
    let mut known = HashMap::new();
    let mut queue = VecDeque::from([World::new(TIGHT, Bug::None)]);
    let mut merged = 0;
    while let Some(world) = queue.pop_front() {
        let calls = world.sides.each_ref().map(|it| it.calls.0.clone());
        let next = successors(&world);
        match known.get(&world) {
            None => {
                queue.extend(next.iter().flatten().cloned());
                known.insert(world, (calls, next));
            }
            Some((others, _)) if *others == calls => {}
            Some((others, expected)) => {
                assert_eq!(&next, expected, "after {calls:?} and {others:?}");
                merged += 1;
            }
        }
    }
    println!("{} states, and {merged} other ways to them", known.len());
    assert!(merged > 500);
}

#[track_caller]
fn assert_rule(found: Result<Stats, Error<Trace<World>>>, rule: &str) {
    match found {
        Ok(stats) => panic!("the bug passes: {stats:?}"),
        Err(error) => assert_eq!(error.rule(), Some(rule), "{error}"),
    }
}

#[test]
fn a_lost_credit_is_found() {
    let world = World::new(TIGHT, Bug::LostCredit);
    assert_rule(check(world), "a blocked writer gets credit");
}

#[test]
fn an_early_end_is_found() {
    for bounds in [TIGHT, CROSSING] {
        let world = World::new(bounds, Bug::EarlyEnd);
        assert_rule(check(world), "whoever hears of the end hears why");
    }
}

/// The engine only waits for a reader that polls. This one does so soon, but what arrives before that spends the window, so
/// it loses its stream. moq's own `kuic` does the same.
#[test]
fn a_reader_that_pauses_loses_its_stream() {
    let world = World::new(Bounds { window: 1, ..TIGHT }, Bug::Pause);
    assert_rule(check(world), "a reader that keeps up has its stream");
}
