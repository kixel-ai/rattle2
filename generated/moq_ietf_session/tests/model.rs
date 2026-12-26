//! Checks with `klaw` that two endpoints come to rest over a bounded transport: whatever order the transport picks, the
//! subscriber gets the whole track or a reason, and no stream stays open but for both SETUPs.
//!
//! An endpoint is a function of what it was told, so a state has both lists of inputs and what is under way. Each step
//! replays an endpoint, so this runs the translated code itself, and no copy of its rules. Orders in which only different
//! endpoints did something merge.
//!
//! Only in release builds, as it takes 7 times as long in debug.
#![cfg(all(not(debug_assertions), not(miri), target_pointer_width = "64"))]

use std::collections::BTreeMap;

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

/// Who does what.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Scene {
    bug: Bug,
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
    /// SETUP may come after anything else, and not only first.
    is_setup_late: bool,
    /// The timers of an endpoint fire at any time, as nobody says how long anything else takes.
    has_time: bool,
}

const SCENE: Scene = Scene {
    bug: Bug::None,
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
        let (mut reader, mut subscription) = (None, None);
        if side == PUBLISHER {
            if scene.is_offered {
                assert!(end.publish("a", "v", track));
            }
            for key in 0..scene.before {
                group(&mut end, track, key, scene.size);
            }
            if scene.is_over {
                end.finish_track(track);
            }
        } else {
            reader = Some(end.open_reader(track, Some(0)).expect("room"));
            subscription = end.subscribe("a", "v", Start::Oldest, None, 0, track);
        }
        End {
            end,
            streams: BTreeMap::new(),
            track,
            size: scene.size,
            subscription,
            reader,
            bytes: Vec::new(),
            groups: Vec::new(),
            is_read: false,
            broken: None,
        }
    }

    fn tell(&mut self, groups: &mut u64, input: &Input) -> u64 {
        self.tell_any(groups, input)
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
            if let Event::Stop(stream, _) = event
                && let Some(lane) = self.incoming(side, stream.serial())
                && !lane.is_over
                && !lane.is_bidi
            {
                self.has_lost_group |= self.outcome.is_none();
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
        out.extend([Act::Tick(PUBLISHER), Act::Tick(SUBSCRIBER)]);
        // Skip events known to be disabled before cloning the world.
        out.retain(|it| self.can(it));
    }

    fn quiet(&self) -> Result<(), &'static str> {
        if self.outcome.is_none() {
            return Err(NOTHING_SAID);
        }
        if !self.is_at_rest() {
            return Err("a stream stays open");
        }
        let Some(outcome) = self.outcome else {
            return Ok(());
        };
        let End {
            groups,
            is_read,
            broken,
            ..
        } = self.end(SUBSCRIBER);
        broken.map_or(Ok(()), Err)?;
        if !is_read {
            return Err("a reader waits for a track that is over");
        }
        // What an update left out may have come before.
        let owed = match self.has_updated {
            true => self.groups.min(self.scene.ends.expect("it had one")),
            false => self.groups,
        };
        match outcome {
            Ended::Complete if !self.scene.is_offered => Err("nobody has that track"),
            Ended::Complete if self.has_lost_group => Ok(()),
            Ended::Complete if !groups.iter().copied().eq(0..groups.len() as u64) => {
                Err("the groups are out of order")
            }
            Ended::Complete if (groups.len() as u64) < owed => {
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

fn live(scene: Scene) -> Result<Stats, Error<Trace<World>>> {
    klaw::checker(World::new(scene))
        .fingerprint()
        .live(&[Property::eventually(
            "the subscription ends and both endpoints come to rest",
            |it: &World| it.outcome.is_some() && it.is_at_rest(),
        )])
        .map(|report| report.stats)
}

/// Every order keeps the rules and comes to rest, and some end in each of these ways without a loss. `quiet` lets it end in
/// no other.
fn holds(scene: Scene, outcomes: &[Ended]) {
    let stats = live(scene).unwrap_or_else(|error| panic!("{scene:?}: {error}"));
    println!("{scene:?}: {stats:?}");
    for outcome in outcomes {
        let end = klaw::checker(World::new(scene))
            .fingerprint()
            .find_quiet(|it| it.outcome == Some(*outcome) && !it.has_lost_group)
            .expect("no bound");
        assert!(end.is_some(), "{scene:?}: {outcome:?}");
    }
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

/// A group comes before the answer that names its track.
#[test]
fn a_group_waits_for_its_name() {
    let early = klaw::checker(World::new(SCENE))
        .find(World::is_early)
        .expect("no bound");
    assert!(early.is_some(), "no group was early");
}

#[test]
fn a_lost_answer_is_found() {
    let error = live(Scene {
        bug: Bug::LostAnswer,
        ..SCENE
    })
    .expect_err("the bug passes");
    // It takes a PUBLISH_DONE for no answer, or waits for one.
    let rules = [Some(NOTHING_SAID), Some("the connection was closed")];
    assert!(rules.contains(&error.rule()), "{error}");
}

/// A reset may overtake the header, and then the subscriber can't tell what it lost. Only time ends that.
#[test]
fn an_early_reset_is_found() {
    let error = live(Scene {
        bug: Bug::EarlyReset,
        ..SCENE
    })
    .expect_err("the bug passes");
    assert_eq!(error.rule(), Some(NOTHING_SAID), "{error}");
}

/// Two endpoints exhaust the smallest supported stream share and still drain the subscription.
#[test]
fn two_endpoint_stream_limit_scene() {
    holds(
        Scene {
            streams: 12,
            before: 0,
            later: 0,
            is_over: true,
            ..SCENE
        },
        &[Ended::Complete],
    );
}

/// A bounded request stream share is exercised with several peer groups, so admission and
/// request cleanup cannot rely on an unbounded request table.
#[test]
fn two_endpoint_request_limit_scene() {
    holds(
        Scene {
            streams: 12,
            before: 1,
            later: 2,
            is_over: true,
            ..SCENE
        },
        &[Ended::Complete],
    );
}
