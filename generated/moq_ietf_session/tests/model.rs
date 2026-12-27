//! Checks with `klaw` that two endpoints come to rest over a bounded transport: whatever order the transport picks, the
//! subscriber gets the whole track or a reason, and no stream stays open but for both SETUPs.
//!
//! An endpoint is a function of what it was told, so a state has both lists of inputs and what is under way. Each step
//! replays an endpoint, so this runs the translated code itself, and no copy of its rules. Orders in which only different
//! endpoints did something merge.
//!
//! Only in release builds, as it takes 7 times as long in debug.
#![cfg(all(not(debug_assertions), not(miri), target_pointer_width = "64"))]

use std::collections::{BTreeMap, BTreeSet};

use klaw::{Disabled, Error, Fair, Fairness, Machine, Property, Stats, Trace};
use moq_ietf_session as session;
use moq_ietf_session::{Endpoint, Event, Limits, Reader, Start, Stream, Track};

#[path = "../../session_model.rs"]
mod session_model;
#[path = "../../session_scenes.rs"]
mod session_scenes;

use session_model::{Ended, FEW, Lane, NOTHING_SAID, Name, PUBLISHER, SUBSCRIBER, group};

/// What the publisher calls the first stream that has a group, after the one with its SETUP.
const FIRST_GROUP: u64 = 1;

/// What the subscriber calls its Subscribe Stream.
const SUBSCRIBE: u64 = 1;

/// What a peer says that has no such track.
const NOT_FOUND: u32 = 0x10;

/// What breaks, as if the publisher had this bug.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Bug {
    None,
    /// Its first answer to SUBSCRIBE, the name of the track, is lost.
    LostAnswer,
    /// It resets a group's stream where it should end it.
    EarlyReset,
}

/// How the subscriber comes by what it gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Asks {
    /// It subscribes to the track by its name.
    Subscribe,
    /// It lists tracks, takes the one that the publisher offers, and ends the list with its subscription.
    ListTracks,
    /// It lists namespaces, and wants no track.
    ListNames,
}

/// What the publisher does by itself, one after the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Change {
    /// It offers the track only now.
    Offer,
    /// It has a namespace, or doesn't any more.
    Announce,
    Unannounce,
    /// The same namespace, by a PUBLISH_NAMESPACE.
    Push,
    Pull,
}

/// The namespace of the changes, as the subscriber hears of it.
const SPACE: &str = "a/x";

/// Who does what.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Scene {
    bug: Bug,
    asks: Asks,
    changes: &'static [Change],
    /// The publisher offers the track.
    is_offered: bool,
    /// How many groups are there from the start, and how many come later.
    before: u64,
    later: u64,
    /// The track ended before anybody asked for it.
    is_over: bool,
    /// The subscriber may leave, or ask for an end before this group.
    leaves: bool,
    ends: Option<u64>,
    /// How many bytes a direction of a stream holds, and a group's frame has.
    room: usize,
    size: u64,
    /// How many streams an endpoint has, and groups at once for the subscription.
    streams: u32,
    at_once: u32,
    /// Use the other two request slots of FEW for tracks the publisher doesn't have.
    fill_requests: bool,
    /// SETUP may come after anything else, and not only first.
    is_setup_late: bool,
    /// The timers of an endpoint fire at any time, as nobody says how long anything else takes.
    has_time: bool,
}

const SCENE: Scene = Scene {
    bug: Bug::None,
    asks: Asks::Subscribe,
    changes: &[],
    is_offered: true,
    before: 1,
    later: 1,
    is_over: false,
    leaves: false,
    ends: None,
    room: 64,
    size: 12,
    streams: 256,
    at_once: 32,
    fill_requests: false,
    is_setup_late: false,
    has_time: false,
};

/// What an endpoint was told.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Input {
    Accept(bool),
    Recv(u64, Vec<u8>),
    Fin(u64),
    Reset(u64, u32),
    Stopped(u64, u32),
    Wrote(u64, usize),
    Group,
    End,
    Leave,
    Update(u64),
    Advance(u64),
    Change(Change),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Act {
    /// The bytes of a lane come, or its end.
    Deliver(Name),
    /// Its reset comes, maybe before its bytes.
    Cut(Name),
    /// The sender hears that the receiver wants no more.
    Stop(Name),
    /// There is room again.
    Write(Name),
    Group,
    End,
    Leave,
    Update,
    /// The publisher's next change.
    Change,
    /// The next timer of an endpoint fires.
    Tick(usize),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct World {
    scene: Scene,
    told: [Vec<Input>; 2],
    lanes: BTreeMap<Name, Lane>,
    groups: u64,
    is_ended: bool,
    has_left: bool,
    has_updated: bool,
    has_lost: bool,
    outcome: Option<Ended>,
    /// How many of the publisher's changes there were.
    changed: usize,
    /// The publisher's PUBLISH, and how many groups there were when it answered on that, which starts what it had paused.
    offer: Option<(u64, Option<u64>)>,
    /// Which of the other requests got a refusal.
    refused: Vec<u64>,
    /// The subscriber gave up a group while it still wanted all, as too many came before the name of their track, or one came too
    /// late. Then only time says that it won't come.
    has_lost_group: bool,
    /// Who closed the connection.
    closed: Option<usize>,
    /// The time of each endpoint. They may differ by any amount, as a timer can fire late.
    clocks: [u64; 2],
    /// An endpoint closed the connection, or gave a stream two ends.
    broken: Option<&'static str>,
}

/// An endpoint as its inputs left it.
struct End {
    end: Endpoint,
    streams: BTreeMap<u64, Stream>,
    track: Track,
    /// How long each frame is.
    size: u64,
    subscription: Option<Stream>,
    /// Its list of tracks, until that ended as it asked.
    listing: Option<Stream>,
    /// The namespaces that it knows of.
    names: BTreeSet<String>,
    /// The publisher's PUBLISH_NAMESPACE.
    pushed: Option<Stream>,
    reader: Option<Reader>,
    /// What the reader has of a group, the groups that it had, and whether it saw the end.
    bytes: Vec<u8>,
    groups: Vec<u64>,
    is_read: bool,
    broken: Option<&'static str>,
}

impl End {
    fn new(scene: Scene, side: usize) -> End {
        let limits = Limits {
            streams: scene.streams,
            groups: scene.at_once,
        };
        let mut end = Endpoint::with_limits(1 << 16, 256, 16, side == SUBSCRIBER, limits);
        let track = end.open_track().expect("room");
        let (mut reader, mut subscription, mut listing) = (None, None, None);
        if side == PUBLISHER {
            if scene.is_offered && !scene.changes.contains(&Change::Offer) {
                assert!(end.publish("a", "v", track));
            }
            for key in 0..scene.before {
                group(&mut end, track, key, scene.size);
            }
            if scene.is_over {
                end.finish_track(track);
            }
        } else if scene.asks == Asks::ListNames {
            subscription = end.subscribe_namespaces("a");
        } else if scene.asks == Asks::ListTracks {
            reader = Some(end.open_reader(track, Some(0)).expect("room"));
            listing = end.list_tracks("");
        } else {
            reader = Some(end.open_reader(track, Some(0)).expect("room"));
            subscription = end.subscribe("a", "v", Start::Oldest, None, 0, track);
            if scene.fill_requests {
                for name in ["audio", "text"] {
                    let sink = end.open_track().unwrap();
                    end.subscribe("a", name, Start::Oldest, None, 0, sink)
                        .unwrap();
                }
                let sink = end.open_track().unwrap();
                assert!(
                    end.subscribe("a", "more", Start::Oldest, None, 0, sink)
                        .is_none()
                );
            }
        }
        End {
            end,
            streams: BTreeMap::new(),
            track,
            size: scene.size,
            subscription,
            listing,
            names: BTreeSet::new(),
            pushed: None,
            reader,
            bytes: Vec::new(),
            groups: Vec::new(),
            is_read: false,
            broken: None,
        }
    }

    fn tell(&mut self, groups: &mut u64, input: &Input) -> u64 {
        match input {
            Input::Change(change) => self.change(*change),
            _ => return self.tell_any(groups, input),
        }
        0
    }

    fn change(&mut self, change: Change) {
        let is_done = match change {
            Change::Offer => self.end.publish("a", "v", self.track),
            Change::Announce => self.end.announce(SPACE),
            Change::Unannounce => self.end.unannounce(SPACE),
            Change::Push => {
                self.pushed = self.end.publish_namespace(SPACE);
                self.pushed.is_some()
            }
            Change::Pull => {
                self.end.unsubscribe(self.pushed.expect("it did"));
                true
            }
        };
        assert!(is_done, "{change:?}");
    }

    /// What the application does about an event, and nobody else has to. The same events come from the same inputs, so this is
    /// no input.
    fn heed(&mut self, event: &Event) -> bool {
        match *event {
            Event::Accepted(_) => {}
            Event::Offered(stream) => {
                assert_eq!(self.end.offered(stream), Some(("a", "v")));
                assert!(self.end.take(stream, None, 0, self.track));
                if self.subscription.replace(stream).is_some() {
                    self.broken = Some("a track was offered twice");
                }
            }
            Event::Announced => {
                while let Some((name, is_active)) = self.end.announced() {
                    let is_news = match is_active {
                        true => self.names.insert(name),
                        false => self.names.remove(&name),
                    };
                    if !is_news {
                        self.broken = Some("the news of a namespace is none");
                    }
                }
            }
            Event::Complete(stream) if Some(stream) == self.subscription => {
                if let Some(listing) = self.listing {
                    self.end.unsubscribe(listing);
                }
                return false;
            }
            Event::Unsubscribed(stream) if Some(stream) == self.listing => self.listing = None,
            Event::Unsubscribed(stream) if Some(stream) == self.pushed => self.pushed = None,
            _ => return false,
        }
        true
    }

    /// The next thing that the driver has to do.
    fn next(&mut self) -> Option<Event> {
        loop {
            match self.end.next() {
                Event::Busy => {}
                Event::Idle => {
                    self.read_track();
                    return None;
                }
                event => {
                    if let Event::Open { stream, .. } = event {
                        self.streams.insert(stream.serial(), stream);
                    }
                    if self.heed(&event) {
                        continue;
                    }
                    return Some(event);
                }
            }
        }
    }
}

impl World {
    /// Whether these bytes, which are the next on this lane, get lost.
    fn loses(&mut self, name: Name) -> bool {
        let is_answer = name.0 == PUBLISHER && self.lanes[&name].receiver == Some(SUBSCRIBE);
        self.scene.bug == Bug::LostAnswer && is_answer
    }

    /// Every peer may have everything.
    fn is_barred(&self, _: Name) -> bool {
        false
    }

    fn new(scene: Scene) -> World {
        let mut world = World {
            scene,
            told: [Vec::new(), Vec::new()],
            lanes: BTreeMap::new(),
            groups: scene.before,
            is_ended: scene.is_over,
            has_left: false,
            has_updated: false,
            has_lost: false,
            outcome: None,
            changed: 0,
            offer: None,
            refused: Vec::new(),
            has_lost_group: false,
            closed: None,
            clocks: [0; 2],
            broken: None,
        };
        for side in [PUBLISHER, SUBSCRIBER] {
            let mut end = End::new(scene, side);
            world.drive(side, &mut end);
        }
        if !scene.is_setup_late {
            for side in [PUBLISHER, SUBSCRIBER] {
                world.deliver((side, 0)).expect("it said SETUP");
            }
        }
        world
    }

    /// Does what an endpoint asks for.
    fn drive(&mut self, side: usize, end: &mut End) {
        while let Some(event) = end.next() {
            if self.closed.is_some() {
                self.broken = Some("a closed session goes on");
            }
            match event {
                Event::Open {
                    stream,
                    is_bidi: true,
                    ..
                } if side == PUBLISHER => self.offer = Some((stream.serial(), None)),
                // The PUBLISH itself is written at once.
                Event::Write(stream)
                    if let Some((offer, first @ None)) = &mut self.offer
                        && side == PUBLISHER
                        && stream.serial() == *offer
                        && self.lanes[&(side, *offer)].receiver.is_some() =>
                {
                    *first = Some(self.groups);
                }
                _ => {}
            }
            if let Event::Stop(stream, _) = event
                && let Some(lane) = self.incoming(side, stream.serial())
                && !lane.is_over
                && !lane.is_bidi
            {
                self.has_lost_group |= self.outcome.is_none();
            }
            if let Event::Refused(stream, NOT_FOUND) = event
                && self.scene.fill_requests
                && stream.serial() != SUBSCRIBE
            {
                if self.refused.contains(&stream.serial()) {
                    self.broken = Some("a request was refused twice");
                }
                self.refused.push(stream.serial());
                continue;
            }
            match self.carry(side, end, event) {
                None => {}
                Some(Event::Close(_)) => {
                    self.closed = Some(side);
                    self.broken = Some("the connection was closed");
                }
                Some(_) => unreachable!("`next` handles it"),
            }
        }
        if self.closed.is_none() && end.end.due() <= self.clocks[side] {
            self.broken = Some("something is due already");
        }
    }

    fn apply(&mut self, event: Act) -> Result<(), Disabled> {
        if !self.can(&event) {
            return Err(Disabled);
        }
        match event {
            Act::Tick(side) => {
                let mut end = self.end(side);
                let due = end.end.due();
                if due == u64::MAX {
                    return Err(Disabled);
                }
                self.clocks[side] = due;
                self.has_lost_group |= side == SUBSCRIBER && self.outcome.is_none();
                self.tell(side, &mut end, Input::Advance(due));
            }
            Act::Change => {
                let change = self.scene.changes[self.changed];
                self.changed += 1;
                self.act(PUBLISHER, Input::Change(change));
            }
            _ => return self.step_any(event),
        }
        Ok(())
    }

    /// Whether this may happen now, but for a stream that the receiver has no room for yet, and a timer that isn't set.
    fn can(&self, act: &Act) -> bool {
        self.broken.is_none()
            && self.closed.is_none()
            && match act {
                Act::Tick(_) => self.scene.has_time || self.has_lost_group,
                Act::Change => self.changed < self.scene.changes.len(),
                Act::Group | Act::End if self.scene.asks == Asks::ListNames => false,
                _ => self.can_any(act),
            }
    }

    /// A group waits for the name of its track.
    fn is_early(&self) -> bool {
        let is_it = |(name, it): (&Name, &Lane)| name.0 == PUBLISHER && !it.is_bidi && it.is_held;
        self.lanes.iter().any(is_it)
    }

    /// Nothing is under way, and no endpoint has a stream but for the two with a SETUP.
    fn is_at_rest(&self) -> bool {
        self.lanes.iter().all(|(name, it)| {
            let is_over = it.is_over && (it.fin || it.reset.is_some());
            let stays = !it.is_bidi && name.1 == 0 && !it.fin && it.reset.is_none();
            it.stop.is_none() && (is_over || stays && it.bytes.is_empty() && !it.is_full)
        }) && [PUBLISHER, SUBSCRIBER]
            .into_iter()
            .all(|side| self.end(side).end.is_quiet())
    }

    /// Whether the namespace is there, by the publisher's changes until now: first for who lists them, and then for all.
    fn has_space(&self) -> (bool, bool) {
        let changes = &self.scene.changes[..self.changed];
        let is_on = |on: Change, off: Change| {
            let mut all = changes.iter().rev().filter(|it| [on, off].contains(it));
            all.next() == Some(&on)
        };
        (
            is_on(Change::Announce, Change::Unannounce),
            is_on(Change::Push, Change::Pull),
        )
    }

    /// The subscriber knows of the namespaces that there are, and an end that it asked for left nothing.
    fn names_agree(&self) -> Result<(), &'static str> {
        let end = self.end(SUBSCRIBER);
        end.broken.map_or(Ok(()), Err)?;
        let (is_listed, is_pushed) = self.has_space();
        let is_there = is_pushed || is_listed && !self.has_left;
        if !end.names.iter().eq(is_there.then_some(SPACE).iter()) {
            return Err("the subscriber has other namespaces");
        }
        if self.has_left && self.outcome != Some(Ended::Unsubscribed) {
            return Err("the list has no end");
        }
        if !self.has_left && self.outcome.is_some() {
            return Err("the list ended by itself");
        }
        if self.has_left && !is_pushed && !self.is_at_rest() {
            return Err("a stream stays open");
        }
        Ok(())
    }

    /// What has to come at some time.
    fn is_settled(&self) -> bool {
        match self.scene.asks {
            Asks::ListNames => {
                self.changed == self.scene.changes.len() && self.names_agree().is_ok()
            }
            _ => self.outcome.is_some() && self.is_at_rest(),
        }
    }
}

impl Machine for World {
    type Event = Act;

    fn step(&self, event: Act, cx: &mut klaw::Step<'_, Self>) -> Result<(), Disabled> {
        let mut next = self.clone();
        next.apply(event)?;
        cx.replace(next);
        Ok(())
    }

    fn invariant(&self) -> Result<(), &'static str> {
        self.broken.map_or(Ok(()), Err)
    }

    fn events(&self, out: &mut Vec<Act>) {
        self.acts(out);
        out.extend([Act::Tick(PUBLISHER), Act::Tick(SUBSCRIBER), Act::Change]);
        // Skip events known to be disabled before cloning the world.
        out.retain(|it| self.can(it));
    }

    fn quiet(&self) -> Result<(), &'static str> {
        if self.scene.asks == Asks::ListNames {
            return self.names_agree();
        }
        if self.outcome.is_none() {
            return Err(NOTHING_SAID);
        }
        if !self.is_at_rest() {
            return Err("a stream stays open");
        }
        if self.scene.fill_requests && self.refused.len() != 2 {
            return Err("a missing track did not get its own refusal");
        }
        let Some(outcome) = self.outcome else {
            return Ok(());
        };
        let End {
            groups,
            is_read,
            broken,
            listing,
            ..
        } = self.end(SUBSCRIBER);
        broken.map_or(Ok(()), Err)?;
        if listing.is_some() {
            return Err("the list has no end");
        }
        if !is_read {
            return Err("a reader waits for a track that is over");
        }
        // What an update left out may have come before.
        let owed = match self.has_updated {
            true => self.groups.min(self.scene.ends.expect("it had one")),
            false => self.groups,
        };
        // One that was offered is paused, and what comes before the publisher hears otherwise is never sent.
        let first = match self.scene.asks {
            Asks::ListTracks => {
                let (_, first) = self.offer.ok_or("nobody offered it")?;
                first.ok_or("nobody took it")?
            }
            _ => 0,
        };
        match outcome {
            Ended::Complete if !self.scene.is_offered => Err("nobody has that track"),
            Ended::Complete if self.has_lost_group => Ok(()),
            Ended::Complete
                if !groups
                    .iter()
                    .copied()
                    .eq(first..first + groups.len() as u64) =>
            {
                Err("the groups are out of order")
            }
            Ended::Complete if first + (groups.len() as u64) < owed => {
                Err("the track is complete without all of its groups")
            }
            Ended::Unsubscribed if !self.has_left => Err("it never left"),
            Ended::Refused(code) if self.scene.is_offered || code != NOT_FOUND => {
                Err("it was refused for no reason")
            }
            _ => Ok(()),
        }
    }
}

/// What is under way comes at some time, and the publisher's track ends. The subscriber may stay as it is.
impl Fair for World {
    type Class = Act;

    fn fairness(&self, event: &Act, _: &Self, out: &mut Vec<Fairness<Act>>) {
        if !matches!(event, Act::Leave | Act::Update) {
            out.push(Fairness::Weak(*event));
        }
    }
}

enum Goal {
    State(&'static str, Box<dyn Fn(&World) -> bool + Sync>),
    Quiet(&'static str, Box<dyn Fn(&World) -> bool + Sync>),
}

fn live(scene: Scene, goals: Vec<Goal>) -> Result<Stats, Error<Trace<World>>> {
    let mut checker = klaw::checker(World::new(scene)).fingerprint();
    for goal in goals {
        checker = match goal {
            Goal::State(name, test) => checker.cover(name, test),
            Goal::Quiet(name, test) => checker.cover_quiet(name, test),
        };
    }
    checker
        .live(&[Property::eventually(
            "it ends as it should, and both endpoints come to rest",
            World::is_settled,
        )])
        .map(|report| report.stats)
}

/// Every order keeps the rules and comes to rest, and some end in each of these ways without a loss. `quiet` lets it end in
/// no other.
fn holds(scene: Scene, outcomes: &[Ended]) {
    const NAMES: [&str; 5] = [
        "outcome 1",
        "outcome 2",
        "outcome 3",
        "outcome 4",
        "outcome 5",
    ];
    assert!(
        outcomes.len() <= NAMES.len(),
        "too many outcomes: {outcomes:?}"
    );
    let mut goals: Vec<Goal> = outcomes
        .iter()
        .zip(NAMES)
        .map(|(outcome, name)| {
            let outcome = Some(*outcome);
            Goal::Quiet(
                name,
                Box::new(move |it| it.outcome == outcome && !it.has_lost_group),
            )
        })
        .collect();
    if scene == SCENE {
        goals.push(Goal::State("a group is early", Box::new(World::is_early)));
    }
    let stats = live(scene, goals)
        .unwrap_or_else(|error| panic!("{scene:?}, outcomes {outcomes:?}: {error}"));
    println!("{scene:?}: {stats:?}");
}

#[test]
fn a_full_request_share_drains_in_any_order() {
    let scene = Scene {
        fill_requests: true,
        before: 0,
        later: 0,
        is_over: true,
        ..FEW
    };
    holds(scene, &[Ended::Complete]);
}

#[test]
fn an_unknown_track_is_refused() {
    let scene = Scene {
        is_offered: false,
        later: 0,
        is_setup_late: true,
        ..SCENE
    };
    holds(scene, &[Ended::Refused(NOT_FOUND)]);
}

/// The timers may fire at any time, so a group whose alias isn't known yet may be given up, and so may those that PUBLISH_DONE
/// counted. The subscription ends all the same.
#[test]
fn time_stops_nobody() {
    let scene = Scene {
        has_time: true,
        later: 0,
        is_over: true,
        ..SCENE
    };
    holds(scene, &[Ended::Complete]);
}

/// The publisher has the track before the subscriber lists it. Nothing is asked for by its name.
#[test]
fn an_offered_track_comes_whole() {
    let scene = Scene {
        asks: Asks::ListTracks,
        ..SCENE
    };
    holds(scene, &[Ended::Complete]);
}

/// Or only gets it later, maybe before the list came, and maybe after its end.
#[test]
fn a_later_track_is_offered() {
    let scene = Scene {
        asks: Asks::ListTracks,
        changes: &[Change::Offer],
        ..SCENE
    };
    holds(scene, &[Ended::Complete]);
}

#[test]
fn few_streams_stop_no_offer() {
    let scene = Scene {
        asks: Asks::ListTracks,
        later: 3,
        ..FEW
    };
    holds(scene, &[Ended::Complete]);
}

/// Whenever a namespace comes and goes, by an answer to the list, by a request of its own or by both, the subscriber knows in
/// the end whether it is there. It may leave at any time, and then only the publisher's own request still says so.
#[test]
fn both_agree_on_namespaces() {
    const LISTED: &[Change] = &[Change::Announce, Change::Unannounce, Change::Announce];
    const PUSHED: &[Change] = &[Change::Push, Change::Pull, Change::Push];
    const BOTH: &[Change] = &[
        Change::Announce,
        Change::Push,
        Change::Unannounce,
        Change::Pull,
    ];
    let all = [(LISTED, 64), (PUSHED, 64), (BOTH, 64), (LISTED, 9)];
    for ((changes, room), leaves) in all.into_iter().flat_map(|it| [(it, false), (it, true)]) {
        let scene = Scene {
            asks: Asks::ListNames,
            changes,
            leaves,
            room,
            ..SCENE
        };
        let knows = |it: &World| !it.end(SUBSCRIBER).names.is_empty();
        let mut goals = vec![
            Goal::State("it knows of one", Box::new(knows)),
            Goal::State(
                "it forgot one",
                Box::new(move |it| {
                    it.has_space() == (false, false) && it.changed > 1 && !knows(it)
                }),
            ),
        ];
        if leaves {
            goals.push(Goal::Quiet("it left", Box::new(|it| it.has_left)));
        }
        let stats = live(scene, goals).unwrap_or_else(|error| panic!("{scene:?}: {error}"));
        println!("{scene:?}: {stats:?}");
    }
}

/// A subscriber that never hears of a namespace has others than the publisher.
#[test]
fn lost_news_is_found() {
    let scene = Scene {
        bug: Bug::LostAnswer,
        asks: Asks::ListNames,
        changes: &[Change::Announce],
        ..SCENE
    };
    live(scene, vec![]).expect_err("the bug passes");
}

#[test]
fn a_lost_answer_is_found() {
    let error = live(
        Scene {
            bug: Bug::LostAnswer,
            ..SCENE
        },
        vec![],
    )
    .expect_err("the bug passes");
    // It takes a PUBLISH_DONE for no answer, or waits for one.
    let rules = [Some(NOTHING_SAID), Some("the connection was closed")];
    assert!(rules.contains(&error.rule()), "{error}");
}

/// A reset may overtake the header, and then the subscriber can't tell what it lost. Only time ends that.
#[test]
fn an_early_reset_is_found() {
    let error = live(
        Scene {
            bug: Bug::EarlyReset,
            ..SCENE
        },
        vec![],
    )
    .expect_err("the bug passes");
    assert_eq!(error.rule(), Some(NOTHING_SAID), "{error}");
}
