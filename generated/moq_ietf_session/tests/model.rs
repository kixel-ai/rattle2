//! Checks with `klaw` that two endpoints come to rest over a bounded transport: whatever order the transport picks, the
//! subscriber gets the whole track or a reason, and no stream stays open but for both SETUPs.
//!
//! An endpoint is a function of what it was told, so a state has both lists of inputs and what is under way. Each step
//! replays an endpoint, so this runs the translated code itself, and no copy of its rules. Orders in which only different
//! endpoints did something merge.
//!
//! Only in release builds, as it takes 7 times as long in debug.
#![cfg(all(not(debug_assertions), not(miri), target_pointer_width = "64"))]
#![expect(
    clippy::result_large_err,
    reason = "an error has the trace that a failure prints"
)]

use std::collections::BTreeMap;

use klaw::{Disabled, Error, Explore, Fair, Machine, Property, Stats};
use moq_ietf_session::{Endpoint, Event, Limits, Reader, Start, Step, Stream, Track};

const PUBLISHER: usize = 0;
const SUBSCRIBER: usize = 1;

/// What the subscriber calls its Subscribe Stream.
const SUBSCRIBE: u64 = 1;

/// What a peer says that has no such track.
const NOT_FOUND: u32 = 0x10;

/// What the publisher writes into each group: one frame.
fn frame(key: u64, size: u64) -> Vec<u8> {
    (0..size).map(|it| (key * 50 + it) as u8).collect()
}

/// The rule that the planted bugs break.
const NOTHING_SAID: &str = "the subscriber got neither the track nor a reason";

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

/// As few streams as an endpoint works with: three of each kind, and one group at once.
const FEW: Scene = Scene {
    streams: 12,
    at_once: 1,
    ..SCENE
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
enum Ended {
    Complete,
    Unsubscribed,
    Refused(u32),
}

/// One direction of a stream, by who sends and its name there.
type Name = (usize, u64);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Lane {
    /// What the receiver calls it, once it knows of it.
    receiver: Option<u64>,
    /// Its place among those that the sender opened.
    order: usize,
    is_bidi: bool,
    bytes: Vec<u8>,
    /// The sender has more.
    is_full: bool,
    /// The receiver takes nothing now.
    is_held: bool,
    fin: bool,
    reset: Option<u32>,
    stop: Option<u32>,
    /// Its opener wants no answer, and the peer hasn't heard of the stream.
    answer: Option<u32>,
    /// The receiver knows its end, or wants no more.
    is_over: bool,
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

    /// Accepts a stream, if it has room for one.
    fn accept(&mut self, is_bidi: bool) -> Option<u64> {
        let stream = self.end.accept(is_bidi)?;
        self.streams.insert(stream.serial(), stream);
        Some(stream.serial())
    }

    /// Gives how many bytes it took.
    fn tell(&mut self, groups: &mut u64, input: &Input) -> u64 {
        let stream = |name: &u64| self.streams[name];
        match input {
            Input::Accept(is_bidi) => {
                self.accept(*is_bidi).expect("it had room");
            }
            Input::Recv(name, bytes) => return self.end.recv(stream(name), bytes) as u64,
            Input::Fin(name) => self.end.fin(stream(name)),
            Input::Reset(name, code) => self.end.reset(stream(name), *code),
            Input::Stopped(name, code) => self.end.stopped(stream(name), *code),
            Input::Wrote(name, count) => self.end.wrote(stream(name), *count),
            Input::Group => {
                group(&mut self.end, self.track, *groups, self.size);
                *groups += 1;
            }
            Input::End => self.end.finish_track(self.track),
            Input::Leave => self.end.unsubscribe(self.subscription.expect("it did")),
            Input::Update(end) => {
                self.end
                    .update(self.subscription.expect("it did"), 1, Some(*end));
            }
            Input::Advance(now) => self.end.advance(*now),
        }
        0
    }

    /// The next thing that the driver has to do.
    fn next(&mut self) -> Option<Event> {
        loop {
            match self.end.next() {
                Event::Busy => {}
                Event::Idle => {
                    self.read();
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

    /// Reads all that is there, as an application would after each step.
    fn read(&mut self) {
        let Some(reader) = self.reader else { return };
        loop {
            match self.end.poll(reader, 0) {
                Step::Wait => return,
                Step::End => {
                    self.is_read = true;
                    return;
                }
                Step::Group(_) => self.bytes.clear(),
                Step::Chunk { .. } => {
                    let chunk = self.end.chunk(reader).expect("it is there");
                    self.bytes.extend(chunk);
                }
                Step::Finished(key) if self.bytes == frame(key, self.size) => self.groups.push(key),
                Step::Finished(_) => self.broken = Some("a group has other bytes"),
                Step::Cut(_) => self.broken = Some("a whole group ended as if it was cut"),
                Step::Lost => {}
            }
        }
    }
}

fn group(end: &mut Endpoint, track: Track, key: u64, size: u64) {
    let group = end.begin(track, key).expect("room");
    let bytes = frame(key, size);
    assert_eq!(end.write(group, &bytes, 0), Some(bytes.len()));
    assert!(end.finish(group));
}

impl World {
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

    /// An endpoint as it is now.
    fn end(&self, side: usize) -> End {
        let mut end = End::new(self.scene, side);
        let mut groups = self.scene.before;
        while end.next().is_some() {}
        for input in &self.told[side] {
            end.tell(&mut groups, input);
            while end.next().is_some() {}
        }
        end
    }

    /// Tells an endpoint, and does what it asks for.
    fn tell(&mut self, side: usize, end: &mut End, input: Input) -> u64 {
        let mut groups = self.groups;
        let answer = end.tell(&mut groups, &input);
        self.told[side].push(input);
        self.drive(side, end);
        answer
    }

    /// Does what an endpoint asks for.
    fn drive(&mut self, side: usize, end: &mut End) {
        while let Some(event) = end.next() {
            if self.closed.is_some() {
                self.broken = Some("a closed session goes on");
            }
            match event {
                Event::Open {
                    stream, is_bidi, ..
                } => {
                    let is_its =
                        |(name, it): &(&Name, &Lane)| name.0 == side && it.is_bidi == is_bidi;
                    let order = self.lanes.iter().filter(is_its).count();
                    self.lanes
                        .insert((side, stream.serial()), Lane::new(None, is_bidi, order));
                }
                Event::Write(stream) => self.write(side, end, stream),
                Event::Finish(stream) => self.end_lane((side, stream.serial()), None),
                Event::Reset(stream, code) => {
                    self.end_lane((side, stream.serial()), Some(code));
                }
                Event::Stop(stream, code) => {
                    let Some(lane) = self.incoming(side, stream.serial()) else {
                        self.lane((side, stream.serial())).answer = Some(code);
                        continue;
                    };
                    let is_new = !lane.is_over;
                    if is_new {
                        lane.is_over = true;
                        lane.stop = Some(code);
                        lane.bytes.clear();
                    }
                    let is_group = !lane.is_bidi;
                    self.has_lost_group |= is_new && is_group && self.outcome.is_none();
                }
                Event::Read(stream) => {
                    self.incoming(side, stream.serial())
                        .expect("it sent some")
                        .is_held = false;
                }
                Event::Complete(_) => self.end_with(Ended::Complete),
                Event::Unsubscribed(_) => self.end_with(Ended::Unsubscribed),
                Event::Refused(_, code) => self.end_with(Ended::Refused(code)),
                Event::Close(_) => {
                    self.closed = Some(side);
                    self.broken = Some("the connection was closed");
                }
                Event::Busy | Event::Idle => unreachable!("`next` handles it"),
            }
        }
        if self.closed.is_none() && end.end.due() <= self.clocks[side] {
            self.broken = Some("something is due already");
        }
    }

    /// The sender finished a lane, or reset it.
    fn end_lane(&mut self, name: Name, reset: Option<u32>) {
        let bug = self.scene.bug;
        let lane = self.lane(name);
        let is_group = name.0 == PUBLISHER && name.1 > 0 && !lane.is_bidi;
        if lane.fin || lane.reset.is_some() {
            self.broken = Some("a stream ended twice");
        } else if reset.is_none() && !(bug == Bug::EarlyReset && is_group) {
            lane.fin = true;
        } else {
            lane.reset = Some(reset.unwrap_or(1));
        }
    }

    fn end_with(&mut self, outcome: Ended) {
        if self.outcome.replace(outcome).is_some() {
            self.broken = Some("the subscription ended twice");
        }
    }

    fn lane(&mut self, name: Name) -> &mut Lane {
        self.lanes.get_mut(&name).expect("it was opened")
    }

    /// The lane on which `side` receives what it calls so, unless the peer hasn't heard of the stream.
    fn incoming(&mut self, side: usize, name: u64) -> Option<&mut Lane> {
        self.lanes
            .iter_mut()
            .find(|((from, _), lane)| *from != side && lane.receiver == Some(name))
            .map(|(_, lane)| lane)
    }

    /// Writes as much as there is room for.
    fn write(&mut self, side: usize, end: &mut End, stream: Stream) {
        let room = self.scene.room;
        let is_answer =
            side == PUBLISHER && self.lanes[&(side, stream.serial())].receiver == Some(SUBSCRIBE);
        loop {
            let bytes = end.end.bytes(stream).to_vec();
            let lane = self.lane((side, stream.serial()));
            let count = bytes.len().min(room - lane.bytes.len());
            lane.is_full = count < bytes.len();
            if lane.is_full && count == 0 {
                return;
            }
            let is_lost = self.scene.bug == Bug::LostAnswer && is_answer && count > 0;
            if is_lost && !self.has_lost {
                self.has_lost = true;
            } else {
                self.lane((side, stream.serial()))
                    .bytes
                    .extend(&bytes[..count]);
            }
            let input = Input::Wrote(stream.serial(), count);
            end.tell(&mut 0, &input);
            self.told[side].push(input);
            if bytes.is_empty() {
                return;
            }
        }
    }

    /// What the receiver calls a lane, which it accepts if it has to and can. Before that it accepts those of the same kind
    /// that were opened earlier, as QUIC gives them in order. `None` if it had room for some of them only.
    fn accept(&mut self, name: Name, end: &mut End) -> Result<Option<u64>, Disabled> {
        if let Some(receiver) = self.lanes[&name].receiver {
            return Ok(Some(receiver));
        }
        let (to, is_bidi) = (1 - name.0, self.lanes[&name].is_bidi);
        let mut before: Vec<(usize, Name)> = (self.lanes.iter())
            .filter(|(it, lane)| it.0 == name.0 && lane.is_bidi == is_bidi)
            .filter(|(_, lane)| lane.receiver.is_none())
            .map(|(it, lane)| (lane.order, *it))
            .collect();
        before.sort_unstable();
        for (index, (_, it)) in before.into_iter().enumerate() {
            let Some(receiver) = end.accept(is_bidi) else {
                return if index > 0 { Ok(None) } else { Err(Disabled) };
            };
            self.told[to].push(Input::Accept(is_bidi));
            self.lane(it).receiver = Some(receiver);
            if is_bidi {
                let stop = self.lane(it).answer.take();
                let mut lane = Lane::new(Some(it.1), true, 0);
                lane.stop = stop;
                lane.is_over = stop.is_some();
                self.lanes.insert((to, receiver), lane);
            }
            self.drive(to, end);
            if it == name {
                return Ok(Some(receiver));
            }
        }
        unreachable!("it isn't accepted yet")
    }

    fn deliver(&mut self, name: Name) -> Result<(), Disabled> {
        if !self.can(&Act::Deliver(name)) {
            return Err(Disabled);
        }
        let is_end = self.lanes[&name].bytes.is_empty();
        let to = 1 - name.0;
        let mut end = self.end(to);
        let Some(receiver) = self.accept(name, &mut end)? else {
            return Ok(());
        };
        if !is_end {
            self.receive(name, receiver, &mut end);
        }
        // The end comes with the last bytes.
        let lane = self.lane(name);
        if lane.fin && !lane.is_over && !lane.is_full && lane.bytes.is_empty() {
            lane.is_over = true;
            self.tell(to, &mut end, Input::Fin(receiver));
        }
        Ok(())
    }

    fn receive(&mut self, name: Name, receiver: u64, end: &mut End) {
        let to = 1 - name.0;
        // Before the endpoint asks for the rest.
        let bytes = std::mem::take(&mut self.lane(name).bytes);
        self.lane(name).is_held = true;
        let input = Input::Recv(receiver, bytes.clone());
        let taken = end.tell(&mut 0, &input) as usize;
        self.told[to].push(input);
        let lane = self.lane(name);
        lane.is_held = taken < bytes.len();
        lane.bytes = bytes[taken..].to_vec();
        self.drive(to, end);
    }

    fn act(&mut self, side: usize, input: Input) {
        let mut end = self.end(side);
        self.tell(side, &mut end, input);
    }
}

impl Lane {
    fn new(receiver: Option<u64>, is_bidi: bool, order: usize) -> Lane {
        Lane {
            receiver,
            order,
            is_bidi,
            bytes: Vec::new(),
            is_full: false,
            is_held: false,
            fin: false,
            reset: None,
            stop: None,
            answer: None,
            is_over: false,
        }
    }
}

impl Machine for World {
    type Event = Act;
    type Output = ();

    fn step(&mut self, event: Act, _: &mut Vec<()>) -> Result<(), Disabled> {
        if !self.can(&event) {
            return Err(Disabled);
        }
        match event {
            Act::Deliver(name) => self.deliver(name)?,
            Act::Cut(name) => {
                let to = 1 - name.0;
                let mut end = self.end(to);
                let Some(receiver) = self.accept(name, &mut end)? else {
                    return Ok(());
                };
                let lane = self.lane(name);
                let code = lane.reset.expect("it was reset");
                lane.is_over = true;
                lane.bytes.clear();
                self.tell(to, &mut end, Input::Reset(receiver, code));
            }
            Act::Stop(name) => {
                let lane = self.lane(name);
                let code = lane.stop.take().expect("it was stopped");
                // A sender that ended already has nothing to stop.
                if !lane.fin && lane.reset.is_none() {
                    self.act(name.0, Input::Stopped(name.1, code));
                }
            }
            Act::Write(name) => {
                let mut end = self.end(name.0);
                let stream = end.streams[&name.1];
                self.write(name.0, &mut end, stream);
                self.drive(name.0, &mut end);
            }
            Act::Group => {
                self.act(PUBLISHER, Input::Group);
                self.groups += 1;
            }
            Act::End => {
                self.is_ended = true;
                self.act(PUBLISHER, Input::End);
            }
            Act::Leave => {
                self.has_left = true;
                self.act(SUBSCRIBER, Input::Leave);
            }
            Act::Update => {
                let end = self.scene.ends.expect("it asks for one");
                self.has_updated = true;
                self.act(SUBSCRIBER, Input::Update(end));
            }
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
        }
        Ok(())
    }

    fn invariant(&self) -> Result<(), &'static str> {
        self.broken.map_or(Ok(()), Err)
    }
}

impl World {
    /// Whether this may happen now, but for a stream that the receiver has no room for yet, and a timer that isn't set.
    fn can(&self, act: &Act) -> bool {
        let scene = &self.scene;
        let groups = scene.before + scene.later;
        let lane = |name| self.lanes.get(name);
        self.broken.is_none()
            && self.closed.is_none()
            && match act {
                Act::Deliver(name) => lane(name).is_some_and(|it| {
                    let has_more = !it.bytes.is_empty() || it.fin && !it.is_full;
                    has_more && !it.is_over && !it.is_held
                }),
                Act::Cut(name) => lane(name).is_some_and(|it| it.reset.is_some() && !it.is_over),
                Act::Stop(name) => lane(name).is_some_and(|it| it.stop.is_some()),
                Act::Write(name) => lane(name).is_some_and(|it| {
                    let has_room = it.bytes.len() < scene.room;
                    it.is_full && has_room && !it.is_over && it.reset.is_none()
                }),
                Act::Group => self.groups < groups && !self.is_ended,
                Act::End => self.groups == groups && !self.is_ended,
                Act::Leave => scene.leaves && !self.has_left && self.outcome.is_none(),
                Act::Update => scene.ends.is_some() && !self.has_updated && self.outcome.is_none(),
                Act::Tick(_) => scene.has_time || self.has_lost_group,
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

impl Explore for World {
    fn events(&self, out: &mut Vec<Act>) {
        for name in self.lanes.keys() {
            out.extend([
                Act::Deliver(*name),
                Act::Cut(*name),
                Act::Stop(*name),
                Act::Write(*name),
            ]);
        }
        out.extend([Act::Group, Act::End, Act::Leave, Act::Update]);
        out.extend([Act::Tick(PUBLISHER), Act::Tick(SUBSCRIBER)]);
        // To refuse one has `klaw` compare whole states.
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

    fn fairness(&self, event: &Act) -> Option<Act> {
        match event {
            Act::Leave | Act::Update => None,
            _ => Some(*event),
        }
    }

    fn strong(_: &Act) -> bool {
        false
    }
}

fn live(scene: Scene) -> Result<Stats, Error<World>> {
    klaw::checker(World::new(scene)).live(&[Property::eventually(
        "the subscription ends and both endpoints come to rest",
        |it: &World| it.outcome.is_some() && it.is_at_rest(),
    )])
}

/// Every order keeps the rules and comes to rest, and some end in each of these ways without a loss. `quiet` lets it end in
/// no other.
fn holds(scene: Scene, outcomes: &[Ended]) {
    let stats = live(scene).unwrap_or_else(|error| panic!("{scene:?}: {error}"));
    println!("{scene:?}: {stats:?}");
    for outcome in outcomes {
        let end = klaw::checker(World::new(scene))
            .find(|it, is_quiet| {
                is_quiet && it.outcome == Some(*outcome) && !it.has_lost_group
            })
            .expect("no bound");
        assert!(end.is_some(), "{scene:?}: {outcome:?}");
    }
}

#[test]
fn a_track_comes_whole() {
    holds(SCENE, &[Ended::Complete]);
}

#[test]
fn an_empty_track_ends() {
    let scene = Scene {
        before: 0,
        later: 0,
        is_setup_late: true,
        ..SCENE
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

/// A lane holds less than a message, so that every sender has to wait for room.
#[test]
fn a_full_lane_stops_nobody() {
    let scene = Scene {
        later: 0,
        room: 9,
        ..SCENE
    };
    holds(scene, &[Ended::Complete]);
}

/// Every group waits for the stream of the one before it.
#[test]
fn few_streams_stop_nobody() {
    holds(FEW, &[Ended::Complete]);
}

/// Two groups, of which the subscriber then wants those before `end`. Each is longer than its lane, so the one that has the
/// subscription's stream ends only once the subscriber reads it, and it does so after an answer.
fn updated(end: u64) -> Scene {
    Scene {
        before: 2,
        later: 0,
        is_over: true,
        ends: Some(end),
        size: 70,
        ..FEW
    }
}

/// Nor do they once the subscriber asks for another end, in whatever order both hear of it.
#[test]
fn few_streams_stop_no_update() {
    holds(updated(2), &[Ended::Complete]);
}

#[test]
fn few_streams_stop_no_update_to_less() {
    holds(updated(1), &[Ended::Complete]);
}

/// Here the session has no stream left before the subscription has all that it may.
#[test]
fn a_full_table_stops_no_update() {
    let scene = Scene {
        before: 3,
        later: 0,
        is_over: true,
        ends: Some(3),
        at_once: 32,
        ..FEW
    };
    holds(scene, &[Ended::Complete]);
}

#[test]
fn a_subscriber_can_leave() {
    let scene = Scene {
        leaves: true,
        later: 0,
        ..SCENE
    };
    holds(scene, &[Ended::Complete, Ended::Unsubscribed]);
}

#[test]
fn a_subscriber_can_ask_for_less() {
    let scene = Scene {
        ends: Some(1),
        later: 0,
        ..SCENE
    };
    holds(scene, &[Ended::Complete]);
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
        .find(|it, _| it.is_early())
        .expect("no bound");
    assert!(early.is_some(), "no group was early");
}

/// The model keeps `klaw`'s own rules, and no two states share a fingerprint.
#[test]
fn the_model_is_sound() {
    let scene = Scene { later: 0, ..SCENE };
    klaw::checker(World::new(scene))
        .audit()
        .exact()
        .check()
        .unwrap_or_else(|error| panic!("{error}"));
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
