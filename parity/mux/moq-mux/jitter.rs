//! What `cases.rt` of the jitter buffer calls, by the names that `rattle/moq_jitter/src/jitter.rt` has for the port.

use std::task::Poll;
use std::time::Duration;

use kio::clock::{Deadlines, Instant};

use super::{Arrival, Buffer, Decode, Delivered, Engine, Error, Handoff, Place, Push, Ready};

#[derive(Clone, Copy)]
pub(crate) struct Given {
    pub track: usize,
    pub ticket: u64,
    pub arrived: u64,
    pub read: u64,
    pub floor: Option<u64>,
    pub decode: i128,
    pub restart: u64,
    pub sync: bool,
    pub leading: bool,
    pub cost: usize,
    pub opens: bool,
    pub gap: bool,
}

#[derive(Clone, Copy)]
pub(crate) struct Out {
    pub track: usize,
    pub ticket: u64,
    pub first: bool,
    pub generation: u64,
    pub decode: i128,
    pub deadline: u64,
    pub cost: usize,
    pub sync: bool,
    pub leading: bool,
    pub after_loss: bool,
}

pub(crate) enum Refusal {
    Drift(f64),
    Lag,
    Retired,
    /// Only the port has a fixed number of tracks.
    #[expect(dead_code, reason = "the script matches it")]
    Unknown,
}

pub(crate) enum Next {
    Ready(Out),
    Wait(Option<u64>),
    Failed(Refusal),
}

pub(crate) enum Pushed {
    Kept,
    Late,
    Waiting,
}

pub(crate) struct Stats {
    pub dropped: u64,
    pub trimmed: u64,
    pub out_of_tolerance: u64,
    pub margin_epoch: u64,
    pub drift: Option<f64>,
    pub offset: Option<f64>,
    pub margin: Option<f64>,
    pub lasting_margin: Option<f64>,
    pub spare_seen: Option<f64>,
}

/// The script's clock starts here, which leaves room before the oldest instant that a host can name.
const START: u64 = 1_000_000_000_000_000;

pub(crate) struct Jitter {
    buffer: Buffer<u16, u64>,
    clock: Deadlines,
    start: Instant,
}

fn refusal(error: Error) -> Refusal {
    match error {
        Error::Drift { ppm, .. } => Refusal::Drift(ppm),
        Error::Lag => Refusal::Lag,
        Error::Retired => Refusal::Retired,
    }
}

fn keys(tracks: &[usize]) -> Vec<u16> {
    tracks.iter().map(|&it| key(it)).collect()
}

fn key(track: usize) -> u16 {
    u16::try_from(track).expect("a small track")
}

impl Jitter {
    pub(crate) fn new(delay: u64, _tracks: usize, max_bytes: usize, replay: bool) -> Jitter {
        let mut buffer = Buffer::new(Duration::from_nanos(delay));
        buffer.active.max_bytes = max_bytes;
        buffer.active.replay = replay;
        let start = Instant::now();
        Jitter {
            buffer,
            clock: Deadlines::new(start),
            start,
        }
    }

    fn at_instant(&self, at: u64) -> Instant {
        match at.checked_sub(START) {
            Some(after) => self.start + Duration::from_nanos(after),
            None => self.start - Duration::from_nanos(START - at),
        }
    }

    fn nanos(&self, at: Instant) -> u64 {
        let after = u64::try_from(at.saturating_duration_since(self.start).as_nanos());
        let before = u64::try_from(self.start.saturating_duration_since(at).as_nanos());
        START + after.expect("a near time") - before.expect("a near time")
    }

    /// Runs this at that time.
    fn then<R>(&mut self, now: u64, run: impl FnOnce(&mut Buffer<u16, u64>) -> R) -> R {
        self.clock.advance(self.at_instant(now));
        let _entered = self.clock.enter();
        run(&mut self.buffer)
    }

    /// Runs this at the time that it is.
    fn now<R>(&mut self, run: impl FnOnce(&mut Buffer<u16, u64>) -> R) -> R {
        let _entered = self.clock.enter();
        run(&mut self.buffer)
    }

    fn out(&self, it: Ready<u16, u64>) -> Out {
        Out {
            track: it.track.into(),
            ticket: it.item,
            first: it.first,
            generation: it.generation,
            decode: it.decode.as_nanos(),
            deadline: self.nanos(it.deadline),
            cost: it.bytes,
            sync: it.place.sync,
            leading: it.place.leading,
            after_loss: it.place.after_loss,
        }
    }

    fn back(&self, it: Out) -> Ready<u16, u64> {
        Ready {
            track: key(it.track),
            generation: it.generation,
            item: it.ticket,
            decode: Decode::from_nanos(it.decode),
            deadline: self.at_instant(it.deadline),
            first: it.first,
            bytes: it.cost,
            place: Place {
                sync: it.sync,
                leading: it.leading,
                after_loss: it.after_loss,
            },
        }
    }

    pub(crate) fn push(&mut self, it: Given, now: u64) -> Result<Pushed, Refusal> {
        let own = std::mem::size_of::<Arrival<u64>>();
        let arrival = Arrival {
            arrived: self.at_instant(it.arrived),
            read: self.at_instant(it.read),
            deadline_floor: it.floor.map(|it| self.at_instant(it)),
            decode: Decode::from_nanos(it.decode),
            restart: it.restart,
            sync: it.sync,
            leading: it.leading,
            bytes: it.cost.checked_sub(own).expect("a cost above its own"),
            delivered: Delivered {
                opens: it.opens,
                gap: it.gap,
            },
            item: it.ticket,
        };
        match self.then(now, |buffer| buffer.push(key(it.track), arrival)) {
            Ok(Push::Queued) => Ok(Pushed::Kept),
            Ok(Push::Late) => Ok(Pushed::Late),
            Ok(Push::Waiting) => Ok(Pushed::Waiting),
            Err(it) => Err(refusal(it)),
        }
    }

    fn next(&self, polled: Poll<Result<Ready<u16, u64>, Error>>, wake: Option<Instant>) -> Next {
        match polled {
            Poll::Ready(Ok(it)) => Next::Ready(self.out(it)),
            Poll::Ready(Err(it)) => Next::Failed(refusal(it)),
            Poll::Pending => Next::Wait(wake.map(|it| self.nanos(it))),
        }
    }

    pub(crate) fn poll(&mut self, now: u64) -> Next {
        let (polled, wake) = self.then(now, |buffer| {
            let polled = buffer.active.poll_next(&kio::Waiter::noop());
            let front = buffer.active.front_available(None).map(|(at, _)| at);
            let ends = buffer.active.acquired_by();
            (polled, front.into_iter().chain(ends).min())
        });
        self.next(polled, wake)
    }

    pub(crate) fn poll_pending(&mut self, now: u64) -> Next {
        let (polled, wake) = self.then(now, |buffer| {
            let polled = buffer.poll_pending(&kio::Waiter::noop());
            let wake = buffer.pending().and_then(|it| {
                let front = it.engine.front_available(Some(&it.held)).map(|(at, _)| at);
                front.into_iter().chain(it.engine.acquired_by()).min()
            });
            (polled, wake)
        });
        self.next(polled, wake)
    }

    /// The port also says when to ask again, which moq-mux keeps in a timer.
    pub(crate) fn full(&mut self, track: usize, now: u64) -> (bool, Option<u64>) {
        let full = self.then(now, |buffer| {
            buffer.full(&key(track), &kio::Waiter::noop())
        });
        (full, None)
    }

    pub(crate) fn holds(&self, track: usize) -> bool {
        self.buffer.holds(&key(track))
    }

    pub(crate) fn peek(&self, track: usize) -> Option<u64> {
        self.buffer.peek(&key(track)).copied()
    }

    pub(crate) fn follows_loss(&self, track: usize) -> bool {
        self.buffer.follows_loss(&key(track))
    }

    pub(crate) fn front_deadline(&self) -> Option<u64> {
        self.buffer.front_deadline().map(|it| self.nanos(it))
    }

    pub(crate) fn placement(&self, track: usize, restart: u64, decode: i128) -> Option<u64> {
        let decode = Decode::from_nanos(decode);
        let at = self.buffer.placement(&key(track), restart, decode);
        at.map(|it| self.nanos(it))
    }

    pub(crate) fn projected(&self, track: usize, restart: u64, decode: i128) -> Option<u64> {
        let decode = Decode::from_nanos(decode);
        let at = self.buffer.projected(&key(track), restart, decode);
        at.map(|it| self.nanos(it))
    }

    pub(crate) fn at(&self, generation: u64, decode: i128) -> Option<u64> {
        let at = self.buffer.at(generation, Decode::from_nanos(decode));
        at.map(|it| self.nanos(it))
    }

    pub(crate) fn stats(&self) -> Stats {
        let it: &Engine<u16, u64> = self.buffer.reporting();
        Stats {
            dropped: it.dropped(),
            trimmed: it.trimmed(),
            out_of_tolerance: it.out_of_tolerance(),
            margin_epoch: it.margin_epoch(),
            drift: it.drift(),
            offset: it.offset(),
            margin: it.margin(),
            lasting_margin: it.lasting_margin(),
            spare_seen: it.spare_seen(),
        }
    }

    pub(crate) fn shed(&mut self, before: u64) {
        let before = self.at_instant(before);
        self.now(|buffer| buffer.shed(before));
    }

    pub(crate) fn discard(&mut self, track: usize, first: bool) {
        // Of the frame it reads only these two.
        let ready = self.back(Out {
            track,
            ticket: 0,
            first,
            generation: 0,
            decode: 0,
            deadline: START,
            cost: 0,
            sync: false,
            leading: false,
            after_loss: false,
        });
        self.now(|buffer| buffer.discard(&ready));
    }

    pub(crate) fn lose(&mut self, track: usize, ahead: bool) {
        self.now(|buffer| buffer.lose(&key(track), ahead));
    }

    pub(crate) fn forget(&mut self, track: usize) {
        self.now(|buffer| buffer.forget(&key(track)));
    }

    pub(crate) fn expect(&mut self, tracks: &[usize]) {
        self.now(|buffer| buffer.active.expect(keys(tracks)));
    }

    pub(crate) fn await_held(&mut self, tracks: &[usize], span: u64) {
        self.now(|buffer| {
            buffer
                .active
                .await_held(keys(tracks), Duration::from_nanos(span))
        });
    }

    pub(crate) fn hold_behind(&mut self, tracks: &[usize], span: u64) {
        self.now(|buffer| {
            buffer
                .active
                .hold_behind(keys(tracks), Duration::from_nanos(span))
        });
    }

    pub(crate) fn start(&mut self, tracks: &[usize], expect: &[usize]) {
        self.now(|buffer| buffer.start(keys(tracks), keys(expect)));
    }

    pub(crate) fn expect_pending(&mut self, tracks: &[usize], expect: &[usize]) {
        self.now(|buffer| buffer.expect_pending(keys(tracks), keys(expect)));
    }

    pub(crate) fn await_pending_held(&mut self, tracks: &[usize], span: u64) {
        self.now(|buffer| buffer.await_pending_held(keys(tracks), Duration::from_nanos(span)));
    }

    pub(crate) fn hold_pending(&mut self, it: Out) {
        let ready = self.back(it);
        self.now(|buffer| buffer.hold_pending(ready));
    }

    pub(crate) fn take_pending(&mut self) -> Vec<Out> {
        let all = self.now(|buffer| buffer.take_pending());
        all.into_iter().map(|it| self.out(it)).collect()
    }

    pub(crate) fn resume_pending(&mut self) -> Option<Out> {
        let it = self.now(|buffer| buffer.resume_pending());
        it.map(|it| self.out(it))
    }

    pub(crate) fn commit(&mut self, it: Out, now: u64) {
        let ready = self.back(it);
        self.then(now, |buffer| buffer.commit(ready))
            .expect("near times");
    }

    pub(crate) fn cancel(&mut self) {
        self.now(|buffer| buffer.cancel());
    }

    pub(crate) fn adopted(&mut self) {
        self.now(|buffer| buffer.adopted());
    }

    pub(crate) fn has_pending(&self) -> bool {
        self.buffer.has_pending()
    }

    pub(crate) fn pending_failed(&self) -> bool {
        matches!(self.buffer.handoff.as_deref(), Some(Handoff::Rejected))
    }

    pub(crate) fn is_committed(&self) -> bool {
        self.buffer.is_committed()
    }
}
