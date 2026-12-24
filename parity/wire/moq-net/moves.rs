//! What `rattle/moq_track/src/moves.rt` does, with moq-net's own track: groups that readers ask for, from a route that another
//! one replaces at any time. `../patch.sh` makes this a module of `model/track.rs`.

use std::sync::Arc;
use std::task::Poll;

use super::super::{Timescale, Timestamp, broadcast, frame, group, resume};
use super::{Fetching, Info, Producer, RouteProducer, RouteRequest};
use crate::{Error, StreamError};

const SLOTS: usize = 4;
const LONGEST: u64 = 23;

enum Reader {
    Asks(kio::Pending<Fetching>),
    Reads(group::Consumer, Option<frame::Consumer>),
}

/// A group that the route writes, or a frame of it that isn't whole.
enum Open {
    Between(group::Producer),
    Within(frame::Producer, group::Handle),
}

#[derive(Default)]
struct Slot {
    key: u64,
    reader: Option<Reader>,
    bytes: u64,
    hash: u64,
    asked: Option<super::fill::GroupFill>,
    group: Option<Open>,
    gave: bool,
    /// How many whole frames came of it, and how much of the next one.
    frames: u64,
    offset: u64,
    moved: bool,
    /// The route came within a frame, and whether it lost the group since.
    within: bool,
    lost: bool,
}

fn slot(key: u64) -> Slot {
    Slot {
        key,
        ..Default::default()
    }
}

fn info() -> Info {
    Info::timed().with_timescale(Timescale::SECOND)
}

fn copy() -> Producer {
    let copy = Producer::new(
        Arc::new(broadcast::Info::default()),
        "moves".to_string(),
        info(),
    );
    copy.received();
    copy
}

fn size(key: u64, frame: u64) -> u64 {
    key.wrapping_mul(7).wrapping_add(frame.wrapping_mul(5)) % LONGEST + 1
}

fn byte(key: u64, frame: u64, offset: u64) -> u8 {
    (key * 31 + frame * 17 + offset) as u8
}

impl Slot {
    /// The route starts what it was asked for. It gives a frame from its start, also if a part of it came from the last route.
    fn answer(&mut self, tell: &mut impl FnMut(u64, u64)) {
        let Some(asked) = self.asked.take() else {
            return;
        };
        let start = asked.frame_start();
        self.gave = false;
        let Ok(Some(group)) = asked.accept_from(info(), group::Bounds { start, end: None }) else {
            return;
        };
        tell(5, start);
        self.group = Some(Open::Between(group));
        if self.offset > 0 && start == self.frames {
            self.begin();
        }
    }

    /// Starts the next frame, with what came of it before.
    fn begin(&mut self) {
        let Some(Open::Between(group)) = self.group.take() else {
            return;
        };
        let timestamp = Timestamp::new(self.key, Timescale::SECOND).unwrap();
        let handle = group.handle().clone();
        let mut frame = group
            .create_frame(frame::Info {
                size: size(self.key, self.frames),
                timestamp,
            })
            .unwrap();
        let came: Vec<u8> = (0..self.offset)
            .map(|at| byte(self.key, self.frames, at))
            .collect();
        if !came.is_empty() {
            frame.write(bytes::Bytes::from(came)).unwrap();
        }
        self.group = Some(Open::Within(frame, handle));
    }

    fn write(&mut self, count: u64) {
        if self.group.is_none() {
            return;
        }
        let left = size(self.key, self.frames) - self.offset;
        let count = match count {
            0 if self.offset == 0 => return,
            0 => left,
            _ => count.min(left),
        };
        self.gave = true;
        if self.offset == 0 {
            self.begin();
        }
        let Some(Open::Within(mut frame, handle)) = self.group.take() else {
            return;
        };
        let piece: Vec<u8> = (0..count)
            .map(|at| byte(self.key, self.frames, self.offset + at))
            .collect();
        frame.write(bytes::Bytes::from(piece)).unwrap();
        self.offset += count;
        self.group = Some(if count == left {
            self.frames += 1;
            self.offset = 0;
            Open::Between(frame.finish().unwrap())
        } else {
            Open::Within(frame, handle)
        });
    }

    fn read(&mut self, tell: &mut impl FnMut(u64, u64)) {
        let waiter = kio::Waiter::noop();
        let mut end = 0;
        loop {
            match self.reader.as_mut() {
                None => return,
                Some(Reader::Asks(fetch)) => match kio::Task::poll(&mut **fetch, &waiter) {
                    Poll::Pending => break,
                    Poll::Ready(Ok(group)) => self.reader = Some(Reader::Reads(group, None)),
                    Poll::Ready(Err(_)) => {
                        end = 4;
                        break;
                    }
                },
                Some(Reader::Reads(group, now @ None)) => match group.poll_next_frame(&waiter) {
                    Poll::Pending => break,
                    Poll::Ready(Ok(Some(frame))) => *now = Some(frame),
                    Poll::Ready(Ok(None)) => {
                        end = 3;
                        break;
                    }
                    Poll::Ready(Err(_)) => {
                        end = 4;
                        break;
                    }
                },
                Some(Reader::Reads(_, now @ Some(_))) => {
                    match now.as_mut().unwrap().poll_read_chunk(&waiter) {
                        Poll::Pending => break,
                        Poll::Ready(Ok(Some(bytes))) => {
                            for it in bytes {
                                self.hash =
                                    self.hash.wrapping_mul(31).wrapping_add(u64::from(it) + 1);
                                self.bytes += 1;
                            }
                        }
                        Poll::Ready(Ok(None)) => *now = None,
                        Poll::Ready(Err(_)) => {
                            end = 4;
                            break;
                        }
                    }
                }
            }
        }
        tell(self.bytes, self.hash);
        if end > 0 {
            tell(end, self.key);
            *self = slot(self.key + SLOTS as u64);
        }
    }
}

struct Route {
    copy: Producer,
    requests: super::Requests,
}

fn route(routes: &resume::Producer) -> Route {
    let copy = copy();
    let requests = copy.requests();
    routes.serve(copy.consume());
    Route { copy, requests }
}

pub fn trace(bytes: &[u8]) -> Vec<u8> {
    let at = |index: usize| bytes.get(index).map_or(0, |it| u64::from(*it));
    let mut words = Vec::new();
    let mut tell = |word: u64, more: u64| {
        words.extend_from_slice(&word.to_le_bytes());
        words.extend_from_slice(&more.to_le_bytes());
    };
    let waiter = kio::Waiter::noop();
    let routes = resume::Producer::new();
    let logical: RouteProducer = RouteRequest::new(
        Arc::new(broadcast::Info::default()),
        "moves",
        routes.consume(),
    )
    .accept(info());
    let mut now = route(&routes);
    let mut slots: Vec<_> = (0..SLOTS as u64).map(slot).collect();
    let mut step = 0;
    while step < bytes.len() {
        let (op, more) = (at(step), at(step + 1));
        step += 2;
        tell(op, more);
        let it = &mut slots[(op / 16) as usize % SLOTS];
        match op % 16 {
            0..=3 => {
                if it.reader.is_none() {
                    it.bytes = 0;
                    it.hash = 0;
                    it.reader = Some(Reader::Asks(logical.consume().fetch_group(it.key, None)));
                }
            }
            4 | 5 => it.answer(&mut tell),
            6..=9 => it.write(more % 12 + 1),
            10 => {
                it.write(0);
                if let Some(Open::Between(group)) = it.group.take() {
                    group.finish().unwrap();
                }
            }
            11 => {
                if let Some(asked) = it.asked.take() {
                    asked.reject(Error::Stream(StreamError::NotFound));
                }
            }
            // A reader within a frame counts how often it asked a route apart from the group's reader, so then moq-net asks that
            // route up to twice more. Ours counts them together.
            14 if it.within && it.lost => {}
            14 => {
                if it.gave {
                    let lost = Error::Stream(StreamError::Evicted);
                    it.moved |= it.group.is_some();
                    it.lost |= it.group.is_some();
                    // Nobody has any of it, so the next one who comes asks for all of it.
                    if it.group.is_some() && it.reader.is_none() {
                        (it.frames, it.offset) = (0, 0);
                    }
                    match it.group.take() {
                        Some(Open::Between(group)) => drop(group.handle().abort(lost)),
                        Some(Open::Within(_frame, handle)) => drop(handle.abort(lost)),
                        None => {}
                    }
                }
            }
            15 => {
                if it.reader.take().is_some() && it.moved {
                    *it = slot(it.key + SLOTS as u64);
                }
            }
            _ => {
                let last = std::mem::replace(&mut now, route(&routes));
                for it in &mut slots {
                    it.asked = None;
                    it.group = None;
                    it.moved = true;
                    (it.within, it.lost) = (it.offset > 0, false);
                    if it.reader.is_none() {
                        *it = slot(it.key + SLOTS as u64);
                    }
                }
                drop(last.requests);
                drop(last.copy);
            }
        }
        for it in &mut slots {
            it.read(&mut tell);
        }
        while let Poll::Ready(Ok(Some(fill))) = now.requests.poll_requested_fill(&waiter) {
            for key in fill.start().group..fill.end() {
                let it = &mut slots[(key % SLOTS as u64) as usize];
                if it.key == key && fill.is_wanted(key) {
                    it.asked = Some(fill.group(key));
                    it.gave = false;
                }
            }
        }
        for (index, it) in slots.iter().enumerate() {
            tell(it.asked.is_some().into(), index as u64);
        }
    }
    words
}
