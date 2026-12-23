//! moq-net's tracks, groups, readers and cache for one worker, on an engine that Rattle proved. There is no lock and no
//! reference count: whoever has the [`Tracks`] by `&mut` drives them.
//!
//! ```
//! use rattle_track::{Config, Step, Taken, Tracks};
//! use std::task::{Context, Poll, Waker};
//!
//! let mut tracks = Tracks::new(Config::new(16 << 20));
//! let track = tracks.commands().open_track(None, 0, false).expect("room");
//! let reader = tracks.open_reader(track, None, u64::MAX, u64::MAX).expect("room");
//! let mut context = Context::from_waker(Waker::noop());
//! assert_eq!(tracks.poll(&reader, &mut context), Poll::Pending);
//!
//! // This wakes the reader.
//! let group = tracks.commands().begin(track, 0).expect("room");
//! assert!(matches!(tracks.commands().write(group, b"hello", true), Some(Taken::All)));
//! assert_eq!(tracks.poll(&reader, &mut context), Poll::Ready(Step::Group(0)));
//! assert_eq!(tracks.poll(&reader, &mut context), Poll::Ready(Step::Chunk { len: 5, last: true }));
//! assert_eq!(tracks.bytes(&reader), Some(&b"hello"[..]));
//! ```
//!
//! In the engine, whoever waits is owed a wake by a value that Rattle lets nobody lose. Here that value is a number, and
//! this crate has the [`Waker`] that belongs to it. Rattle proved the engine's MIR. This crate, and the translation of that
//! MIR to Rust, are only tested.

#![forbid(unsafe_code)]
#![deny(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]

pub use moq_track::{Config, Engine, Event, Group, Pin, Session, Taken, Track};
use std::ops::{Deref, DerefMut};
use std::task::{Context, Poll, Waker};

/// A reader of one track. Give it back with [`Tracks::close_reader`], also once its track is closed. If it is only dropped,
/// its place, what it has on record and its last [`Waker`] stay until the [`Tracks`] end.
pub struct Reader {
    id: moq_track::Reader,
    /// Which of the wakers is its.
    waker: usize,
}

/// What a reader finds next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Some bytes of a frame, which [`Tracks::bytes`] gives until something changes. `last` says that the frame ends.
    Chunk { len: u32, last: bool },
    /// A group starts.
    Group(u64),
    /// The group ends.
    Finished(u64),
    /// The group's frames up to here are gone.
    Shed(u64),
    /// The group is gone, or it took too long, so its rest is left out.
    Dropped(u64),
    /// The groups up to this one won't come.
    Skipped(u64),
    /// The track or the reader's range ends.
    End,
}

/// The engine, and the tasks that wait for it. Those that still do are woken when it is dropped.
pub struct Tracks {
    engine: Engine,
    wakers: Vec<Option<Waker>>,
    free: Vec<usize>,
}

impl Tracks {
    pub fn new(config: Config) -> Self {
        Self {
            engine: Engine::new(config),
            wakers: Vec::new(),
            free: Vec::new(),
        }
    }

    /// What there is, without changing it.
    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    /// To change something. Whoever has to look again is woken once this is dropped, so keep it for a batch.
    ///
    /// Readers are opened and polled by the methods of [`Tracks`], since those of the engine take a number for a waker.
    pub fn commands(&mut self) -> Commands<'_> {
        Commands { tracks: self }
    }

    /// Reads a track's groups from `start` on, or from its newest one, to before `end`. Once there is a later group, it
    /// waits for `budget` ticks for each one.
    pub fn open_reader(
        &mut self,
        track: Track,
        start: Option<u64>,
        end: u64,
        budget: u64,
    ) -> Option<Reader> {
        let id = self.engine.open_reader(track, start, end, budget)?;
        let waker = self.free.pop().unwrap_or_else(|| {
            self.wakers.push(None);
            self.wakers.len().saturating_sub(1)
        });
        Some(Reader { id, waker })
    }

    /// Ends a reader.
    pub fn close_reader(&mut self, reader: Reader) {
        self.engine.close_reader(reader.id);
        self.wake();
        if let Some(waker) = self.wakers.get_mut(reader.waker) {
            *waker = None;
            self.free.push(reader.waker);
        }
    }

    /// What the reader gets next.
    pub fn poll(&mut self, reader: &Reader, context: &mut Context<'_>) -> Poll<Step> {
        let step = match self.engine.poll(reader.id, reader.waker as u64) {
            moq_track::Step::Wait => {
                match self.wakers.get_mut(reader.waker) {
                    Some(Some(waker)) => waker.clone_from(context.waker()),
                    Some(none) => *none = Some(context.waker().clone()),
                    None => {}
                }
                Poll::Pending
            }
            moq_track::Step::Chunk { len, last } => Poll::Ready(Step::Chunk { len, last }),
            moq_track::Step::Group(key) => Poll::Ready(Step::Group(key)),
            moq_track::Step::Finished(key) => Poll::Ready(Step::Finished(key)),
            moq_track::Step::Shed(position) => Poll::Ready(Step::Shed(position)),
            moq_track::Step::Dropped(key) => Poll::Ready(Step::Dropped(key)),
            moq_track::Step::Skipped(key) => Poll::Ready(Step::Skipped(key)),
            moq_track::Step::End => Poll::Ready(Step::End),
        };
        // A reader that moves on can make room, or give up a place that others wait in.
        self.wake();
        step
    }

    /// The bytes of the chunk that `poll` gave last.
    pub fn bytes(&self, reader: &Reader) -> Option<&[u8]> {
        self.engine.bytes(reader.id)
    }

    /// Bills a reader for what it has on record elsewhere. False if there is no room for more.
    pub fn record(&mut self, reader: &Reader, bytes: u64) -> bool {
        self.engine.record(reader.id, bytes)
    }

    fn wake(&mut self) {
        while let Some(index) = self.engine.pop_woken() {
            let waker = usize::try_from(index)
                .ok()
                .and_then(|it| self.wakers.get(it));
            if let Some(Some(waker)) = waker {
                waker.wake_by_ref();
            }
        }
    }
}

impl Drop for Tracks {
    fn drop(&mut self) {
        self.engine.end();
        self.wake();
    }
}

/// The engine to change. Whoever has to look again is woken when this is dropped.
pub struct Commands<'a> {
    tracks: &'a mut Tracks,
}

impl Deref for Commands<'_> {
    type Target = Engine;

    fn deref(&self) -> &Engine {
        &self.tracks.engine
    }
}

impl DerefMut for Commands<'_> {
    fn deref_mut(&mut self) -> &mut Engine {
        &mut self.tracks.engine
    }
}

impl Drop for Commands<'_> {
    fn drop(&mut self) {
        self.tracks.wake();
    }
}
