//! Below `container/fmp4/export.rs`: runs the whole of an `Export` whose catalog changes. Its subscriptions are made as always, and
//! read queues. `cases.rt` of the writer calls this, by the names that `rattle/moq_mux_fmp4/src/catalogs.rt` has for the port.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::task::Poll;
use std::time::Duration;

use kio::clock::{Deadlines, Instant};

use super::{Chunk, Declaration, Error, Event, Export, Phase};
use crate::catalog::hang::Catalog;
use crate::container::source::{ExportSource, open};
use crate::heads::Rendition;
use crate::writer::{Given, Piece, frame, time};

pub(crate) use crate::container::source::open::{Cursor, Learnt};

pub(crate) struct Listed {
    pub name: Vec<u8>,
    pub place: u64,
    pub config: Rendition,
}

pub(crate) enum Mark {
    Frame(Given, u64, Option<Learnt>),
    Read,
    End((u64, u64)),
    Close,
    Finish,
    Fail,
}

pub(crate) enum Next {
    Init(Vec<u8>),
    Fragment(Piece),
    Wait,
    Done,
}

pub(crate) struct State {
    pub name: Vec<u8>,
    pub number: u32,
    pub stage: u8,
    pub is_described: bool,
    pub skips: u64,
    pub latest: Option<u64>,
    pub cursor: Cursor,
    pub declared: Option<Vec<u8>>,
}

type Queues = HashMap<(String, String), VecDeque<Mark>>;

thread_local! {
    static IS_ON: Cell<bool> = const { Cell::new(false) };
    static QUEUES: RefCell<Queues> = RefCell::default();
    static CATALOGS: RefCell<VecDeque<Catalog<()>>> = RefCell::default();
    static IS_ENDED: Cell<bool> = const { Cell::new(false) };
}

fn track(place: u64) -> String {
    format!("t{place}")
}

/// What a source has next, or `None` if no `Broadcast` runs.
pub(super) fn poll_event(
    name: &str,
    source: &mut ExportSource,
) -> Option<Poll<crate::Result<Option<Event>>>> {
    if !IS_ON.get() {
        return None;
    }
    let key = (name.to_string(), open::track(source));
    loop {
        let next = QUEUES.with_borrow_mut(|all| all.get_mut(&key).and_then(VecDeque::pop_front));
        let Some(mark) = next else {
            return Some(Poll::Pending);
        };
        let event = match mark {
            Mark::Read => {
                open::read(source);
                continue;
            }
            Mark::Frame(it, group, learnt) => {
                let frame = match frame(&it) {
                    Ok(frame) => frame,
                    Err(_) => return Some(Poll::Ready(Err(Error::NoMdat.into()))),
                };
                let at = Duration::try_from(frame.timestamp).expect("a small time");
                open::follow(source, at, group, learnt);
                let arrived = Instant::now();
                Some(Event::Frame { frame, arrived })
            }
            Mark::End(at) => Some(Event::FrameEnd {
                end: time(at).expect("a time"),
                opens: false,
            }),
            Mark::Close => {
                open::close(source);
                Some(Event::GroupEnd)
            }
            Mark::Finish => {
                source.stop();
                None
            }
            Mark::Fail => {
                open::fail(source);
                return Some(Poll::Ready(Err(Error::NoMoof.into())));
            }
        };
        return Some(Poll::Ready(Ok(event)));
    }
}

struct Catalogs;

impl crate::catalog::Stream for Catalogs {
    type Ext = ();

    fn poll_next(
        &mut self,
        _: &kio::Waiter,
    ) -> Poll<crate::Result<Option<moq_json::Timed<Catalog<()>>>>> {
        match CATALOGS.with_borrow_mut(VecDeque::pop_front) {
            Some(value) => Poll::Ready(Ok(Some(moq_json::Timed {
                value,
                at: moq_net::Timestamp::ZERO,
            }))),
            None if IS_ENDED.get() => Poll::Ready(Ok(None)),
            None => Poll::Pending,
        }
    }
}

pub(crate) struct Broadcast {
    export: Export<Catalogs>,
    clock: Deadlines,
    now: Instant,
}

impl Drop for Broadcast {
    fn drop(&mut self) {
        IS_ON.set(false);
    }
}

fn number(error: crate::Error) -> u8 {
    match error {
        crate::Error::Cmaf(Error::TrackUndescribed(_)) => 60,
        crate::Error::Cmaf(Error::TrackChanged(_)) => 63,
        crate::Error::Cmaf(Error::TrackAdded(_)) => 64,
        // As `Mark::Fail` says.
        crate::Error::Cmaf(Error::NoMoof) => 65,
        _ => 255,
    }
}

fn alone(it: &Declaration) -> Vec<u8> {
    let (traks, trexs) = (vec![it.trak.clone()], vec![it.trex.clone()]);
    let init = crate::container::fmp4::encode_init(it.ftyp.clone(), traks, trexs);
    init.expect("a small segment").to_vec()
}

impl Broadcast {
    pub(crate) fn new(cap: Option<u64>, share: Option<u64>, takes_late: bool) -> Broadcast {
        IS_ON.set(true);
        QUEUES.with_borrow_mut(HashMap::clear);
        CATALOGS.with_borrow_mut(VecDeque::clear);
        IS_ENDED.set(false);
        super::streams::set_share(share);
        let cap = cap.map(Duration::from_nanos);
        let export = Export::new(super::streams::source(), Catalogs).with_fragment_duration(cap);
        let export = if takes_late {
            export.with_late_tracks()
        } else {
            export
        };
        let now = Instant::now();
        Broadcast {
            export,
            clock: Deadlines::new(now),
            now,
        }
    }

    pub(crate) fn update(&mut self, list: Vec<Listed>) {
        let mut catalog = Catalog::<()>::default();
        for it in list {
            let name = String::from_utf8(it.name).expect("a letter");
            if it.config.is_video() {
                let mut config = it.config.video();
                config.track = Some(track(it.place));
                catalog.video.rotation = match it.config.turns {
                    1 => Some(90.0),
                    2 => Some(180.0),
                    3 => Some(270.0),
                    _ => None,
                };
                catalog.video.renditions.insert(name, config);
            } else {
                let mut config = it.config.audio();
                config.track = Some(track(it.place));
                catalog.audio.renditions.insert(name, config);
            }
        }
        CATALOGS.with_borrow_mut(|all| all.push_back(catalog));
    }

    pub(crate) fn end(&mut self) {
        IS_ENDED.set(true);
    }

    pub(crate) fn stop(&mut self) {
        self.export.stop();
    }

    pub(crate) fn wait(&mut self, nanos: u64) {
        let later = self.now.checked_add(Duration::from_nanos(nanos));
        self.now = later.expect("a time");
        self.clock.advance(self.now);
    }

    pub(crate) fn arrive(&mut self, name: &[u8], place: u64, mark: Mark) {
        let name = String::from_utf8(name.to_vec()).expect("a letter");
        QUEUES.with_borrow_mut(|all| {
            all.entry((name, track(place))).or_default().push_back(mark);
        });
    }

    pub(crate) fn poll(&mut self) -> Result<Next, u8> {
        let _entered = self.clock.enter();
        Ok(match self.export.poll_next_chunk(&kio::Waiter::noop()) {
            Poll::Pending => Next::Wait,
            Poll::Ready(Err(error)) => return Err(number(error)),
            Poll::Ready(Ok(None)) => Next::Done,
            Poll::Ready(Ok(Some(Chunk::Init(it)))) => Next::Init(it.to_vec()),
            Poll::Ready(Ok(Some(Chunk::Fragment(it)))) => Next::Fragment(Piece {
                bytes: it.data.to_vec(),
                duration: it.duration.as_nanos(),
                is_independent: it.independent,
            }),
        })
    }

    pub(crate) fn states(&self) -> Vec<State> {
        let there = self.export.tracks.iter().map(|it| (it, false));
        let aside = self.export.departed.iter().map(|it| (it, true));
        let all = there.chain(aside).map(|((name, track), is_aside)| {
            let (stage, skips, known) = match &track.phase {
                Phase::Reading(it) => (0, it.source.skips(), Some(it.source.resume())),
                Phase::Ended(it) => (1, it.source.skips(), Some(it.source.resume())),
                Phase::Lost(it) => (2, it.source.skips(), Some(it.source.resume())),
                Phase::Departed(it) => (if is_aside { 5 } else { 3 }, 0, Some(open::copy(it))),
                Phase::Stopped => (4, 0, None),
            };
            State {
                name: name.clone().into_bytes(),
                number: track.track_id,
                stage,
                is_described: track.described(),
                skips,
                latest: known.as_ref().and_then(open::latest),
                cursor: known.as_ref().map_or(Cursor::Start, open::cursor),
                declared: track.declaration.as_ref().map(alone),
            }
        });
        all.collect()
    }
}
