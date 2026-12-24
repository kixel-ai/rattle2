//! What the models of both sessions share: a bounded transport between two endpoints, which picks any order, and the scenes that
//! come to the same end in both. Each says what its own sessions are told, what they lose, and what has to hold.

use crate::{Act, Bug, End, FIRST_GROUP, Input, SCENE, Scene, World, holds, session};
use klaw::Disabled;
use session::{Endpoint, Event, Step, Stream, Track};

pub const PUBLISHER: usize = 0;
pub const SUBSCRIBER: usize = 1;

/// What the publisher writes into each group: one frame.
pub fn frame(key: u64, size: u64) -> Vec<u8> {
    (0..size).map(|it| (key * 50 + it) as u8).collect()
}

/// The rule that the planted bugs break.
pub const NOTHING_SAID: &str = "the subscriber got neither the track nor a reason";

/// As few streams as an endpoint works with: three of each kind, and one group at once.
pub const FEW: Scene = Scene {
    streams: 12,
    at_once: 1,
    ..SCENE
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ended {
    Complete,
    Unsubscribed,
    Refused(u32),
}

/// One direction of a stream, by who sends and its name there.
pub type Name = (usize, u64);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Lane {
    /// What the receiver calls it, once it knows of it.
    pub receiver: Option<u64>,
    /// Its place among those that the sender opened.
    pub order: usize,
    pub is_bidi: bool,
    pub bytes: Vec<u8>,
    /// The sender has more.
    pub is_full: bool,
    /// The receiver takes nothing now.
    pub is_held: bool,
    pub fin: bool,
    pub reset: Option<u32>,
    pub stop: Option<u32>,
    /// Its opener wants no answer, and the peer hasn't heard of the stream.
    pub answer: Option<u32>,
    /// The receiver knows its end, or wants no more.
    pub is_over: bool,
}

impl Lane {
    pub fn new(receiver: Option<u64>, is_bidi: bool, order: usize) -> Lane {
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

impl End {
    /// Accepts a stream, if it has room for one.
    pub fn accept(&mut self, is_bidi: bool) -> Option<u64> {
        let stream = self.end.accept(is_bidi)?;
        self.streams.insert(stream.serial(), stream);
        Some(stream.serial())
    }

    /// Tells it what an endpoint of any session is told. Gives how many bytes it took.
    pub fn tell_any(&mut self, groups: &mut u64, input: &Input) -> u64 {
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
            #[allow(unreachable_patterns, reason = "one session is told nothing else")]
            _ => unreachable!("its own session tells it"),
        }
        0
    }

    /// Reads all that is there of its track, as an application would after each step.
    pub fn read_track(&mut self) {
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

pub fn group(end: &mut Endpoint, track: Track, key: u64, size: u64) {
    let group = end.begin(track, key).expect("room");
    let bytes = frame(key, size);
    assert_eq!(end.write(group, &bytes, 0), Some(bytes.len()));
    assert!(end.finish(group));
}

impl World {
    /// An endpoint as it is now.
    pub fn end(&self, side: usize) -> End {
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
    pub fn tell(&mut self, side: usize, end: &mut End, input: Input) -> u64 {
        let mut groups = self.groups;
        let answer = end.tell(&mut groups, &input);
        self.told[side].push(input);
        self.drive(side, end);
        answer
    }

    /// Does what an endpoint of any session asks for. Gives the event back if it is about something else.
    pub fn carry(&mut self, side: usize, end: &mut End, event: Event) -> Option<Event> {
        match event {
            Event::Open {
                stream, is_bidi, ..
            } => {
                let is_its = |(name, it): &(&Name, &Lane)| name.0 == side && it.is_bidi == is_bidi;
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
                    return None;
                };
                if !lane.is_over {
                    lane.is_over = true;
                    lane.stop = Some(code);
                    lane.bytes.clear();
                }
            }
            Event::Read(stream) => {
                self.incoming(side, stream.serial())
                    .expect("it sent some")
                    .is_held = false;
            }
            Event::Complete(_) => self.end_with(Ended::Complete),
            Event::Unsubscribed(_) => self.end_with(Ended::Unsubscribed),
            Event::Refused(_, code) => self.end_with(Ended::Refused(code)),
            _ => return Some(event),
        }
        None
    }

    /// The sender finished a lane, or reset it.
    pub fn end_lane(&mut self, name: Name, reset: Option<u32>) {
        let bug = self.scene.bug;
        let lane = self.lane(name);
        let is_group = name.0 == PUBLISHER && name.1 >= FIRST_GROUP && !lane.is_bidi;
        if lane.fin || lane.reset.is_some() {
            self.broken = Some("a stream ended twice");
        } else if reset.is_none() && !(bug == Bug::EarlyReset && is_group) {
            lane.fin = true;
        } else {
            lane.reset = Some(reset.unwrap_or(1));
        }
    }

    pub fn end_with(&mut self, outcome: Ended) {
        if self.outcome.replace(outcome).is_some() {
            self.broken = Some("the subscription ended twice");
        }
    }

    pub fn lane(&mut self, name: Name) -> &mut Lane {
        self.lanes.get_mut(&name).expect("it was opened")
    }

    /// The lane on which `side` receives what it calls so, unless the peer hasn't heard of the stream.
    pub fn incoming(&mut self, side: usize, name: u64) -> Option<&mut Lane> {
        self.lanes
            .iter_mut()
            .find(|((from, _), lane)| *from != side && lane.receiver == Some(name))
            .map(|(_, lane)| lane)
    }

    /// Writes as much as there is room for.
    pub fn write(&mut self, side: usize, end: &mut End, stream: Stream) {
        let name = (side, stream.serial());
        let room = self.scene.room;
        loop {
            let bytes = end.end.bytes(stream).to_vec();
            if !bytes.is_empty() && self.is_barred(name) {
                self.broken = Some("a group went to a peer without rights");
            }
            let lane = self.lane(name);
            let count = bytes.len().min(room - lane.bytes.len());
            lane.is_full = count < bytes.len();
            if lane.is_full && count == 0 {
                return;
            }
            if count > 0 && self.loses(name) && !self.has_lost {
                self.has_lost = true;
            } else {
                self.lane(name).bytes.extend(&bytes[..count]);
            }
            let input = Input::Wrote(name.1, count);
            end.tell(&mut 0, &input);
            self.told[side].push(input);
            if bytes.is_empty() {
                return;
            }
        }
    }

    /// What the receiver calls a lane, which it accepts if it has to and can. Before that it accepts those of the same kind
    /// that were opened earlier, as QUIC gives them in order. `None` if it had room for some of them only.
    pub fn accept(&mut self, name: Name, end: &mut End) -> Result<Option<u64>, Disabled> {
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

    pub fn deliver(&mut self, name: Name) -> Result<(), Disabled> {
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

    pub fn receive(&mut self, name: Name, receiver: u64, end: &mut End) {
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

    pub fn act(&mut self, side: usize, input: Input) {
        let mut end = self.end(side);
        self.tell(side, &mut end, input);
    }

    /// Does what may happen between any two endpoints.
    pub fn step_any(&mut self, act: Act) -> Result<(), Disabled> {
        match act {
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
            _ => unreachable!("its own session does it"),
        }
        Ok(())
    }

    /// The same for whether it may.
    pub fn can_any(&self, act: &Act) -> bool {
        let scene = &self.scene;
        let groups = scene.before + scene.later;
        let lane = |name| self.lanes.get(name);
        match act {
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
            _ => unreachable!("its own session says so"),
        }
    }

    /// All of those, whether they may happen or not.
    pub fn acts(&self, out: &mut Vec<Act>) {
        for name in self.lanes.keys() {
            out.extend([
                Act::Deliver(*name),
                Act::Cut(*name),
                Act::Stop(*name),
                Act::Write(*name),
            ]);
        }
        out.extend([Act::Group, Act::End, Act::Leave, Act::Update]);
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
