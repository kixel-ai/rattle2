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
//! assert!(matches!(tracks.commands().write(group, b"hello", 0), Some(Taken::All)));
//! assert_eq!(tracks.poll(&reader, &mut context), Poll::Ready(Step::Group(0)));
//! assert_eq!(tracks.poll(&reader, &mut context), Poll::Ready(Step::Chunk { len: 5, left: 0 }));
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

pub use moq_track::{
    Came, Config, Ended, Engine, Event, Group, Moment, Newest, Order, Pin, Range, Session, Start,
    Taken, Track,
};
use std::ops::Deref;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::{Context, Poll, Waker};

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// A reader of one track. Give it back with [`Tracks::close_reader`], also once its track is closed. If it is only dropped,
/// its place, what it has on record and its last [`Waker`] stay until the [`Tracks`] end.
/// Other [`Tracks`] see it as closed and cannot change it.
pub struct Reader {
    id: moq_track::Reader,
    owner: u64,
    /// Which of the wakers is its.
    waker: usize,
}

/// What a reader finds next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Some bytes of a frame, which [`Tracks::bytes`] gives until something changes, and how many of the frame follow. So the
    /// frame's first chunk says how large it is, and its last one that none do.
    Chunk { len: u32, left: u64 },
    /// A group starts.
    Group(u64),
    /// The group ends, and that was all of it.
    Finished(u64),
    /// The group ends, but its publisher may have had more of it.
    Cut(u64),
    /// The group's frames before the one with this index are gone, which the reader didn't have all of. It goes on there.
    Shed(u64),
    /// The rest of the group is left out. If it `is_late`, its time was up for this reader, and else it is gone: it was
    /// evicted, or its publisher dropped it.
    Dropped { key: u64, is_late: bool },
    /// The groups up to this one won't come.
    Skipped(u64),
    /// There is nothing more.
    End(Ended),
}

/// The engine, and the tasks that wait for it. Those that still do are woken when it is dropped.
pub struct Tracks {
    id: u64,
    engine: Engine,
    wakers: Vec<Option<Waker>>,
    free: Vec<usize>,
}

impl Tracks {
    pub fn new(config: Config) -> Self {
        Self {
            // Exhaustion must never give a new engine an old reader's identity.
            id: NEXT_ID
                .try_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
                .unwrap_or_else(|_| std::process::abort()),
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
        Some(Reader {
            id,
            owner: self.id,
            waker,
        })
    }

    /// Ends a reader. Returns a foreign reader unchanged so its owner can close it.
    pub fn close_reader(&mut self, reader: Reader) -> Option<Reader> {
        if !self.owns(&reader) {
            return Some(reader);
        }
        self.engine.close_reader(reader.id);
        if let Some(waker) = self.wakers.get_mut(reader.waker) {
            *waker = None;
            self.free.push(reader.waker);
        }
        self.wake();
        None
    }

    /// What the reader gets next.
    pub fn poll(&mut self, reader: &Reader, context: &mut Context<'_>) -> Poll<Step> {
        if !self.owns(reader) {
            return Poll::Ready(Step::End(Ended::Closed));
        }
        let step = match self.engine.poll(reader.id, reader.waker as u64) {
            moq_track::Step::Wait => {
                match self.wakers.get_mut(reader.waker) {
                    Some(Some(waker)) => waker.clone_from(context.waker()),
                    Some(none) => *none = Some(context.waker().clone()),
                    None => {}
                }
                Poll::Pending
            }
            moq_track::Step::Chunk { len, left } => Poll::Ready(Step::Chunk { len, left }),
            moq_track::Step::Group(key) => Poll::Ready(Step::Group(key)),
            moq_track::Step::Finished(key) => Poll::Ready(Step::Finished(key)),
            moq_track::Step::Cut(key) => Poll::Ready(Step::Cut(key)),
            moq_track::Step::Shed(frame) => Poll::Ready(Step::Shed(frame)),
            moq_track::Step::Dropped { key, is_late } => {
                Poll::Ready(Step::Dropped { key, is_late })
            }
            moq_track::Step::Skipped(key) => Poll::Ready(Step::Skipped(key)),
            moq_track::Step::End(why) => Poll::Ready(Step::End(why)),
        };
        // A reader that moves on can make room, or give up a place that others wait in.
        self.wake();
        step
    }

    /// The bytes of the chunk that `poll` gave last.
    pub fn bytes(&self, reader: &Reader) -> Option<&[u8]> {
        if !self.owns(reader) {
            return None;
        }
        self.engine.bytes(reader.id)
    }

    /// The time of the frame that the last chunk is of, if it came with one.
    pub fn time(&self, reader: &Reader) -> Option<u64> {
        if !self.owns(reader) {
            return None;
        }
        self.engine.time(reader.id)
    }

    /// From now on the reader stays with a group for this long once a later one came: so many ticks, and while the media is
    /// less than so far past it.
    pub fn set_budget(&mut self, reader: &Reader, budget: Moment) {
        if !self.owns(reader) {
            return;
        }
        self.engine.set_budget(reader.id, budget);
        self.wake();
    }

    /// The reader stops before this group. One that it is in, it still reads to the end.
    pub fn set_end(&mut self, reader: &Reader, end: u64) {
        if !self.owns(reader) {
            return;
        }
        self.engine.set_end(reader.id, end);
        self.wake();
    }

    /// What the reader wants the track's publisher to send, or nothing if it takes what is there. [`Event::Asked`] says that
    /// [`Commands::demand`] changed.
    pub fn ask(&mut self, reader: &Reader, range: Option<Range>) {
        if !self.owns(reader) {
            return;
        }
        self.engine.ask(reader.id, range);
        self.wake();
    }

    /// Bills a reader for what it has on record elsewhere. False if there is no room for more.
    pub fn record(&mut self, reader: &Reader, bytes: u64) -> bool {
        if !self.owns(reader) {
            return false;
        }
        self.engine.record(reader.id, bytes)
    }

    fn owns(&self, reader: &Reader) -> bool {
        reader.owner == self.id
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
///
/// Nobody can put another engine in its place, whose readers would never hear of it:
///
/// ```compile_fail,E0594
/// # use rattle_track::{Config, Engine, Tracks};
/// let mut tracks = Tracks::new(Config::new(16 << 20));
/// *tracks.commands() = Engine::new(Config::new(16 << 20));
/// ```
pub struct Commands<'a> {
    tracks: &'a mut Tracks,
}

impl Deref for Commands<'_> {
    type Target = Engine;

    fn deref(&self) -> &Engine {
        &self.tracks.engine
    }
}

/// The engine's commands, but for a reference to it, which could replace it along with everyone who waits.
impl Commands<'_> {
    /// Ends every track, group and reader, and frees them all. No other command does anything from now on.
    pub fn end(&mut self) {
        self.tracks.engine.end()
    }

    /// What else there is to do.
    pub fn pop_event(&mut self) -> Option<Event> {
        self.tracks.engine.pop_event()
    }

    /// Starts a session, whose tracks' live edges and floors may hold `limit` bytes together. `floors` says that it
    /// publishes from this process, so its tracks keep some of the past.
    pub fn open_session(&mut self, limit: Option<u64>, floors: bool) -> Option<Session> {
        self.tracks.engine.open_session(limit, floors)
    }

    /// Ends a session, after its tracks are closed.
    pub fn close_session(&mut self, session: Session) {
        self.tracks.engine.close_session(session)
    }

    /// Opens a track, of which those with a lower rank lose their live edges first. `fills` says that the source can be
    /// asked for groups that were evicted.
    pub fn open_track(
        &mut self,
        session: Option<Session>,
        rank: u64,
        fills: bool,
    ) -> Option<Track> {
        self.tracks.engine.open_track(session, rank, fills)
    }

    /// Changes which live edges are shed first.
    pub fn set_rank(&mut self, track: Track, rank: u64) {
        self.tracks.engine.set_rank(track, rank)
    }

    /// No more groups come. What is there stays until it is evicted or expires, also the newest.
    pub fn finish_track(&mut self, track: Track) {
        self.tracks.engine.finish_track(track)
    }

    /// Drops a track with all of its groups. Its readers find that it is gone.
    pub fn close_track(&mut self, track: Track) {
        self.tracks.engine.close_track(track)
    }

    /// Starts a group, or answers a `Fetch` for it. `None` if it is there, if the track takes no more, or if there is no
    /// room for it.
    pub fn begin(&mut self, track: Track, key: u64) -> Option<Group> {
        self.tracks.engine.begin(track, key)
    }

    /// Nobody has the group that a `Fetch` asked for.
    pub fn refuse(&mut self, track: Track, key: u64) {
        self.tracks.engine.refuse(track, key)
    }

    /// Writes some of a frame, of which `left` bytes follow later. `None` if the group is gone or finished, or if that isn't
    /// what the frame's first bytes said. After [`Taken::Part`], the rest goes with the same `left`, but nothing here
    /// wakes a writer once there is room for it.
    pub fn write(&mut self, group: Group, bytes: &[u8], left: u64) -> Option<Taken> {
        self.tracks.engine.write(group, bytes, left)
    }

    /// The same for a frame with a time, which each part of it says. `None` too if that is before the last frame's, or not
    /// between the times of the groups around it. Nothing is written then, and the group stays open, so end or abort it.
    pub fn write_timed(
        &mut self,
        group: Group,
        time: u64,
        bytes: &[u8],
        left: u64,
    ) -> Option<Taken> {
        self.tracks.engine.write_timed(group, time, bytes, left)
    }

    /// Ends a group. Its last frame has to be whole, or the group is dropped.
    pub fn finish(&mut self, group: Group) -> bool {
        self.tracks.engine.finish(group)
    }

    /// Ends a group that may have had more than what came. Its readers get all that did, and then [`Step::Cut`]. As with
    /// [`Commands::finish`], its last frame has to be whole, or the group is dropped.
    pub fn cut(&mut self, group: Group) -> bool {
        self.tracks.engine.cut(group)
    }

    /// Ends a group at this time, before which no later group starts. If one of its frames is later, or another group starts
    /// before, the group is dropped.
    pub fn finish_at(&mut self, group: Group, end: u64) -> bool {
        self.tracks.engine.finish_at(group, end)
    }

    /// The track starts at this group, so a reader waits for it even if later ones come first.
    pub fn expect(&mut self, track: Track, first: u64) {
        self.tracks.engine.expect(track, first)
    }

    /// The groups from `from` to before `end` never come, or came already. Nobody waits for them any more.
    pub fn skip(&mut self, track: Track, from: u64, end: u64) {
        self.tracks.engine.skip(track, from, end)
    }

    /// The track's publisher keeps no group for longer than this, so nobody waits for one that is as late.
    pub fn set_age(&mut self, track: Track, age: Moment) {
        self.tracks.engine.set_age(track, age)
    }

    /// What a track's readers ask for together, the most urgent first, if that may have changed since the last time.
    pub fn demand(&mut self, track: Track) -> Option<Vec<Range>> {
        self.tracks.engine.demand(track)
    }

    /// Another source feeds the track. [`Event::Fetch`] asks it for each group that the last one didn't finish and a reader is
    /// in, but for the newest: its subscription goes on with that where [`Engine::came`] says. Nothing may write for the last
    /// one any more.
    pub fn reroute(&mut self, track: Track) {
        self.tracks.engine.reroute(track)
    }

    /// Asks the source for the rest of a group that it didn't finish, by another [`Event::Fetch`]. [`Commands::begin`] then
    /// gives the group again, and [`Engine::came`] says from where it goes on. If no reader is in it, or this source was asked
    /// twice already, it is dropped, and the answer is false.
    pub fn retry(&mut self, group: Group) -> bool {
        self.tracks.engine.retry(group)
    }

    /// Drops a group that this side couldn't finish. A reader can ask for it again if the source has it.
    pub fn abort(&mut self, group: Group) {
        self.tracks.engine.abort(group)
    }

    /// Keeps a track's groups between two keys, both included, when there is too much. An unused one still expires,
    /// and a live edge still loses frames to its session's own limit. `None` if pins would hold more than they may, or if
    /// the track ended.
    pub fn pin(&mut self, track: Track, first: u64, last: u64) -> Option<Pin> {
        self.tracks.engine.pin(track, first, last)
    }

    /// Lets a pin's groups go.
    pub fn unpin(&mut self, pin: Pin) {
        self.tracks.engine.unpin(pin)
    }

    /// Keeps an encoder of so many bytes for whoever needs one next. False if there are enough, and it has to go.
    pub fn park_encoder(&mut self, bytes: u64) -> bool {
        self.tracks.engine.park_encoder(bytes)
    }

    /// Takes an unused encoder. False if there is none.
    pub fn take_encoder(&mut self) -> bool {
        self.tracks.engine.take_encoder()
    }

    /// Changes the capacity, and evicts down to it at once. What is remembered of late and evicted groups stays until a write
    /// pays for it.
    pub fn resize(&mut self, capacity: u64) {
        self.tracks.engine.resize(capacity)
    }

    /// The time. It never goes back. Wakes the readers that waited for long enough.
    pub fn advance(&mut self, now: u64) {
        self.tracks.engine.advance(now)
    }

    /// Evicts what nobody used for long. Call it twice in each [`Config::with_expiry`].
    pub fn sweep(&mut self) {
        self.tracks.engine.sweep()
    }
}

impl Drop for Commands<'_> {
    fn drop(&mut self) {
        self.tracks.wake();
    }
}
