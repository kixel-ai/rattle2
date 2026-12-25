//! Two endpoints over lanes that a test can block, for the tests of both sessions. Each says what its own types are, and which of
//! its streams have groups.

use crate::{FIRST_GROUP, session};
use session::{Endpoint, Event, Reader, Step, Stream, Track};

/// One direction of a stream.
pub struct Lane {
    pub from: usize,
    pub sender: Stream,
    /// `None` while the receiver has no room for the stream.
    pub receiver: Option<Stream>,
    pub is_bidi: bool,
    /// What the sender opened, and not the way back.
    pub is_group: bool,
    pub bytes: Vec<u8>,
    /// The sender has more than there is room for.
    pub is_full: bool,
    pub fin: bool,
    pub reset: Option<u32>,
    pub is_over: bool,
}

impl Lane {
    fn new(from: usize, sender: Stream, is_bidi: bool) -> Lane {
        Lane {
            from,
            sender,
            receiver: None,
            is_bidi,
            is_group: !is_bidi && sender.serial() >= FIRST_GROUP,
            bytes: Vec::new(),
            is_full: false,
            fin: false,
            reset: None,
            is_over: false,
        }
    }
}

#[derive(Default)]
pub struct Pair {
    pub ends: Vec<Endpoint>,
    pub lanes: Vec<Lane>,
    pub events: Vec<(usize, Event)>,
    /// Nothing is written to the lanes of groups.
    pub is_stuck: bool,
    /// How many bytes each of those holds, if that is bounded.
    pub room: Option<usize>,
    /// Nothing arrives from this lane.
    pub held: Option<usize>,
    /// What an endpoint wants no answer of, which has no room at the peer yet.
    unanswered: Vec<(usize, Stream, u32)>,
}

impl Pair {
    pub fn new(publisher: Endpoint, subscriber: Endpoint) -> Pair {
        Pair {
            ends: vec![publisher, subscriber],
            ..Pair::default()
        }
    }

    pub fn write(&mut self, at: usize) {
        let lane = &mut self.lanes[at];
        if self.is_stuck && lane.is_group {
            return;
        }
        let room = self.room.filter(|_| lane.is_group).unwrap_or(usize::MAX);
        let end = &mut self.ends[lane.from];
        loop {
            let bytes = end.bytes(lane.sender);
            let count = bytes.len().min(room - lane.bytes.len());
            lane.is_full = count < bytes.len();
            if lane.is_full && count == 0 {
                return;
            }
            lane.bytes.extend(&bytes[..count]);
            end.wrote(lane.sender, count);
            if count == 0 {
                return;
            }
        }
    }

    pub fn find(&self, from: usize, stream: Stream) -> usize {
        let is_it = |it: &Lane| it.from == from && it.sender.serial() == stream.serial();
        self.lanes.iter().position(is_it).expect("it was opened")
    }

    pub fn open(&mut self, from: usize, sender: Stream, is_bidi: bool) {
        self.lanes.push(Lane::new(from, sender, is_bidi));
        self.accept(self.lanes.len() - 1);
    }

    /// What the receiver calls a lane, if it has room for it and for those of its kind before it.
    pub fn accept(&mut self, at: usize) -> Option<Stream> {
        let (from, is_bidi) = (self.lanes[at].from, self.lanes[at].is_bidi);
        for before in 0..=at {
            let lane = &mut self.lanes[before];
            if (lane.from, lane.is_bidi) != (from, is_bidi) || lane.receiver.is_some() {
                continue;
            }
            let receiver = self.ends[1 - from].accept(is_bidi)?;
            lane.receiver = Some(receiver);
            if is_bidi {
                let mut back = Lane::new(1 - from, receiver, true);
                back.receiver = Some(lane.sender);
                let sender = lane.sender.serial();
                let is_it = |it: &(usize, Stream, u32)| it.0 == from && it.1.serial() == sender;
                if let Some(at) = self.unanswered.iter().position(is_it) {
                    back.is_over = true;
                    let (.., code) = self.unanswered.swap_remove(at);
                    self.ends[1 - from].stopped(receiver, code);
                }
                self.lanes.push(back);
            }
        }
        self.lanes[at].receiver
    }

    /// Does what an endpoint asks for. Whether it asked for anything.
    pub fn drive(&mut self, from: usize) -> bool {
        let mut moved = false;
        loop {
            let event = self.ends[from].next();
            match event {
                Event::Busy => continue,
                Event::Idle => return moved,
                Event::Open {
                    stream, is_bidi, ..
                } => self.open(from, stream, is_bidi),
                Event::Write(stream) => self.write(self.find(from, stream)),
                Event::Finish(stream) => {
                    let at = self.find(from, stream);
                    self.lanes[at].fin = true;
                }
                Event::Reset(stream, code) => {
                    let at = self.find(from, stream);
                    self.lanes[at].bytes.clear();
                    self.lanes[at].reset = Some(code);
                }
                Event::Stop(stream, code) => {
                    let is_it = |it: &Lane| {
                        it.from != from && it.receiver.map(Stream::serial) == Some(stream.serial())
                    };
                    match self.lanes.iter().position(is_it) {
                        Some(at) => {
                            self.lanes[at].is_over = true;
                            self.ends[1 - from].stopped(self.lanes[at].sender, code);
                        }
                        // The peer hasn't seen the stream yet.
                        None => self.unanswered.push((from, stream, code)),
                    }
                }
                _ => {}
            }
            self.events.push((from, event));
            moved = true;
        }
    }

    pub fn deliver(&mut self, at: usize) -> bool {
        if self.held == Some(at) || self.lanes[at].is_over {
            return false;
        }
        let Some(receiver) = self.accept(at) else {
            return false;
        };
        let lane = &mut self.lanes[at];
        let end = &mut self.ends[1 - lane.from];
        if !lane.bytes.is_empty() {
            let taken = end.recv(receiver, &lane.bytes);
            lane.bytes.drain(..taken);
            if lane.is_full && taken > 0 {
                self.write(at);
            }
            return taken > 0;
        }
        match lane.reset {
            Some(code) => end.reset(receiver, code),
            None if lane.fin => end.fin(receiver),
            None => return false,
        }
        lane.is_over = true;
        true
    }

    pub fn settle(&mut self) {
        loop {
            let mut moved = self.drive(0) | self.drive(1);
            for at in 0..self.lanes.len() {
                moved |= self.deliver(at);
            }
            if !moved {
                return;
            }
        }
    }

    /// The lane of the group that was sent `at` first.
    pub fn group(&self, at: usize) -> usize {
        let groups = self.lanes.iter().enumerate().filter(|(_, it)| it.is_group);
        groups.map(|(at, _)| at).nth(at).expect("it was sent")
    }

    pub fn groups(&self) -> usize {
        self.lanes.iter().filter(|it| it.is_group).count()
    }

    pub fn is_complete(&self, stream: Stream) -> bool {
        self.events
            .iter()
            .any(|(at, it)| *at == 1 && is_complete(it, stream))
    }
}

pub fn is_complete(event: &Event, stream: Stream) -> bool {
    matches!(event, Event::Complete(it) if it.serial() == stream.serial())
}

pub fn put(end: &mut Endpoint, track: Track, key: u64, frame: &[u8]) {
    let group = end.begin(track, key).unwrap();
    assert_eq!(end.write(group, frame, 0), Some(frame.len()));
    assert!(end.finish(group));
}

#[derive(Debug, PartialEq)]
pub enum Read {
    Group(u64),
    Frame(Vec<u8>),
    Finished,
    Cut,
    Lost,
}

/// What a reader finds until it has to wait.
pub fn read(end: &mut Endpoint, reader: Reader) -> Vec<Read> {
    let (mut all, mut frame) = (Vec::new(), Vec::new());
    loop {
        match end.poll(reader, 9) {
            Step::Wait | Step::End => return all,
            Step::Group(key) => all.push(Read::Group(key)),
            Step::Chunk { left, .. } => {
                frame.extend(end.chunk(reader).unwrap());
                if left == 0 {
                    all.push(Read::Frame(std::mem::take(&mut frame)));
                }
            }
            Step::Finished(_) => all.push(Read::Finished),
            Step::Cut(_) => all.push(Read::Cut),
            Step::Lost => all.push(Read::Lost),
        }
    }
}
