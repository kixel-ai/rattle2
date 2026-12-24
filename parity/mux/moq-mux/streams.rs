//! Below `container/fmp4/export.rs`: runs the whole of an `Export`, whose sources read a script instead of a subscription.
//! `cases.rt` of the writer calls this, by the names that `rattle/moq_mux_fmp4/src/streams.rt` has for the port.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::task::Poll;
use std::time::Duration;

use hang::catalog::{AAC, AudioCodec, AudioConfig};
use kio::clock::Instant;

use super::{Chunk, Event, Export, Feed, Fmp4Track, Rendition};
use crate::catalog::hang::Catalog;
use crate::container::fmp4::muxer::open::video;
use crate::container::source::{ExportSource, open};
use crate::writer::{Given, Kind, Piece, frame, number, time};

#[derive(Clone, Copy)]
pub(crate) struct Track {
    pub kind: Kind,
    pub has_cadence: bool,
    pub is_described: bool,
}

pub(crate) enum Mark {
    Frame(Given, bool),
    End((u64, u64)),
    Close,
    Finish,
}

pub(crate) enum Next {
    Init,
    Fragment(Piece),
    Wait,
    Done,
}

/// An event, or the end, and whether it says what the catalog leaves out.
type Arrived = VecDeque<(Option<Event>, bool)>;

thread_local! {
    static ARRIVED: RefCell<HashMap<String, Arrived>> = RefCell::default();
    static SHARE: Cell<usize> = const { Cell::new(super::INIT_SHARE) };
    static SOURCE: crate::Source = {
        let (origin, driver) = moq_net::origin::Producer::new(moq_net::origin::Config::default());
        let broadcast = moq_net::broadcast::Info::new().produce();
        let source = crate::Source::new(origin.consume(), broadcast.consume());
        std::mem::forget((origin, driver, broadcast));
        source
    };
}

/// `poll_next_chunk` compares with this in place of `INIT_SHARE`.
pub(super) fn share() -> usize {
    SHARE.get()
}

pub(super) fn set_share(share: Option<u64>) {
    SHARE.set(share.map_or(super::INIT_SHARE, |it| it as usize));
}

/// A broadcast that has nothing.
pub(super) fn source() -> crate::Source {
    SOURCE.with(Clone::clone)
}

/// `poll_next_chunk` calls this in place of `ExportSource::poll_event`.
pub(super) fn poll_event(
    name: &str,
    source: &mut ExportSource,
) -> Poll<crate::Result<Option<Event>>> {
    if let Some(event) = super::catalogs::poll_event(name, source) {
        return event;
    }
    ARRIVED.with_borrow_mut(
        |arrived| match arrived.get_mut(name).and_then(VecDeque::pop_front) {
            Some((event, describes)) => {
                if describes {
                    open::resolve(source);
                }
                Poll::Ready(Ok(event))
            }
            None => Poll::Pending,
        },
    )
}

/// A catalog that says nothing more.
struct Silent;

impl crate::catalog::Stream for Silent {
    type Ext = ();

    fn poll_next(
        &mut self,
        _: &kio::Waiter,
    ) -> Poll<crate::Result<Option<moq_json::Timed<Catalog<()>>>>> {
        Poll::Pending
    }
}

pub(crate) struct Stream(Export<Silent>);

fn name(track: usize) -> String {
    format!("{track:03}")
}

impl Track {
    fn config(&self) -> Rendition {
        let kind = self.kind;
        if !kind.is_video {
            let codec = if kind.is_opus {
                AudioCodec::Opus
            } else {
                AudioCodec::AAC(AAC { profile: 2 })
            };
            let mut config = AudioConfig::new(codec, 48_000, 2);
            if !kind.is_opus {
                config.description = Some(bytes::Bytes::from_static(b"\x11\x90"));
            }
            return Rendition::Audio(config);
        }
        let mut config = video(kind);
        config.description = Some(bytes::Bytes::from_static(b"\x01\x64\x00\x28\xff\xe0\x00"));
        if !self.is_described {
            (config.coded_width, config.coded_height) = (None, None);
        }
        Rendition::Video(config, None)
    }
}

impl Stream {
    pub(crate) fn new(
        tracks: &[Track],
        cap: Option<u64>,
        share: Option<u64>,
    ) -> Result<Stream, u8> {
        // The port has this as `FRAME_COST`.
        let empty = crate::container::Frame::new(moq_net::Timestamp::ZERO, bytes::Bytes::new());
        assert_eq!(crate::container::consumer::frame_cost(&empty), 120);
        ARRIVED.with_borrow_mut(HashMap::clear);
        set_share(share);
        let source = source();
        let cap = cap.map(Duration::from_nanos);
        let mut export = Export::new(source.clone(), Silent).with_fragment_duration(cap);
        for (index, it) in tracks.iter().enumerate() {
            moq_net::Timescale::new(it.kind.scale).map_err(|_| 9)?;
            let name = name(index);
            let config = it.config();
            let subscribed = config.subscribe(&source, &name, crate::container::Delay::default());
            let mut own = subscribed.expect("a container").expect("a track");
            open::plain(&mut own);
            let mut track =
                Fmp4Track::new(own, config, export.next_track_id).expect("a usual scale");
            export.next_track_id += 1;
            track.timescale = it.kind.scale;
            track.default_frame = it
                .has_cadence
                .then(|| Duration::from_nanos(it.kind.cadence));
            track.describe(&name).expect("a usual track");
            assert_eq!(track.described(), it.is_described || !it.kind.is_video);
            export.tracks.insert(name, track);
        }
        Ok(Stream(export))
    }

    pub(crate) fn arrive(&mut self, track: usize, mark: Mark) -> Result<(), u8> {
        let mark = match mark {
            Mark::Frame(it, describes) => {
                let (frame, arrived) = (frame(&it)?, Instant::now());
                (Some(Event::Frame { frame, arrived }), describes)
            }
            Mark::End(at) => {
                let (end, opens) = (time(at)?, false);
                (Some(Event::FrameEnd { end, opens }), false)
            }
            Mark::Close => (Some(Event::GroupEnd), false),
            Mark::Finish => (None, false),
        };
        ARRIVED.with_borrow_mut(|all| all.entry(name(track)).or_default().push_back(mark));
        Ok(())
    }

    pub(crate) fn end(&mut self) {
        if self.0.catalog.live() {
            self.0.catalog = Feed::Ended;
        }
    }

    pub(crate) fn stop(&mut self) {
        self.0.stop();
    }

    pub(crate) fn poll(&mut self) -> Result<Next, u8> {
        Ok(match self.0.poll_next_chunk(&kio::Waiter::noop()) {
            Poll::Pending => Next::Wait,
            Poll::Ready(Err(error)) => return Err(number(error)),
            Poll::Ready(Ok(None)) => Next::Done,
            Poll::Ready(Ok(Some(Chunk::Init(_)))) => Next::Init,
            Poll::Ready(Ok(Some(Chunk::Fragment(it)))) => Next::Fragment(Piece {
                bytes: it.data.to_vec(),
                duration: it.duration.as_nanos(),
                is_independent: it.independent,
            }),
        })
    }
}
