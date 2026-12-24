//! A buffer for moq-mux's own tests, which has the port do all that the real one does, and compares what they answer.

use std::cell::Cell;
use std::ops::{Deref, DerefMut};
use std::task::Poll;
use std::time::Duration;

use kio::clock::Instant;
use moq_jitter::{Given, Jitter, Next, Out, Pushed, Refusal};

use super::{Arrival, Decode, Engine, Error, Push, Ready};

pub(crate) struct Buffer<K, T> {
    real: super::Buffer<K, T>,
    /// None once a test changes what only the real one has.
    port: Option<Jitter>,
    /// The port numbers its tracks, in the order of moq-mux's keys.
    tracks: Cell<usize>,
    tickets: u64,
    calls: u64,
}

fn nanos(at: Instant) -> u64 {
    let since = at.duration_since(Instant::ZERO).as_nanos();
    u64::try_from(since).expect("nanoseconds that fit")
}

fn span(it: Duration) -> u64 {
    u64::try_from(it.as_nanos()).unwrap_or(u64::MAX)
}

fn tracks(keys: &[u16]) -> Vec<usize> {
    keys.iter().map(|&it| it.into()).collect()
}

fn refused(error: &Error) -> Refusal {
    match *error {
        Error::Drift { ppm, .. } => Refusal::Drift(ppm),
        Error::Lag => Refusal::Lag,
        Error::Retired => Refusal::Retired,
    }
}

/// As the port says it, but for the ticket, which moq-mux doesn't have.
fn out<T>(it: &Ready<u16, T>, ticket: u64) -> Out {
    Out {
        track: it.track.into(),
        ticket,
        first: it.first,
        generation: it.generation,
        decode: it.decode.as_nanos(),
        deadline: nanos(it.deadline),
        cost: it.bytes,
        sync: it.place.sync,
        leading: it.place.leading,
        after_loss: it.place.after_loss,
    }
}

fn ticket(it: &Next) -> u64 {
    match it {
        Next::Ready(it) => it.ticket,
        _ => 0,
    }
}

impl<K, T> Deref for Buffer<K, T> {
    type Target = super::Buffer<K, T>;

    fn deref(&self) -> &Self::Target {
        &self.real
    }
}

/// For what the port has no name for.
impl<K, T> DerefMut for Buffer<K, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.port = None;
        &mut self.real
    }
}

impl<K, T> Drop for Buffer<K, T> {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            println!(
                "the port agreed on {} calls{}",
                self.calls,
                if self.port.is_none() {
                    ", and then left"
                } else {
                    ""
                }
            );
        }
    }
}

impl<T> Buffer<u16, T> {
    fn over(real: super::Buffer<u16, T>) -> Self {
        let engine = &real.active;
        let port = Jitter::new(span(engine.delay), 0, engine.max_bytes, engine.replay);
        Self {
            real,
            port: Some(port),
            tracks: Cell::new(0),
            tickets: 0,
            calls: 0,
        }
    }

    pub(crate) fn new(delay: Duration) -> Self {
        Self::over(super::Buffer::new(delay))
    }

    pub(crate) fn replay(mut self) -> Self {
        self.real.active.replay = true;
        Self::over(super::Buffer {
            active: std::mem::replace(&mut self.real.active, Engine::new(Duration::ZERO)),
            handoff: None,
        })
    }

    pub(crate) fn with_max_bytes(mut self, bytes: usize) -> Self {
        self.real.active.max_bytes = bytes;
        Self::over(super::Buffer {
            active: std::mem::replace(&mut self.real.active, Engine::new(Duration::ZERO)),
            handoff: None,
        })
    }

    /// Has the port know these tracks.
    fn known(&mut self, keys: &[u16]) {
        let most = keys.iter().map(|&it| usize::from(it) + 1).max();
        while self.tracks.get() < most.unwrap_or(0) {
            self.port.iter_mut().for_each(Jitter::add);
            self.tracks.set(self.tracks.get() + 1);
        }
    }

    /// Runs a call on both, and compares what is left behind.
    fn both<R>(
        &mut self,
        keys: &[u16],
        real: impl FnOnce(&mut super::Buffer<u16, T>) -> R,
        port: impl FnOnce(&mut Jitter, u64, &R),
    ) -> R {
        self.known(keys);
        let now = nanos(kio::clock::now());
        let answer = real(&mut self.real);
        if let Some(it) = &mut self.port {
            port(it, now, &answer);
            self.calls += 1;
            self.agrees();
        }
        answer
    }

    fn agrees(&self) {
        let Some(port) = &self.port else { return };
        let (real, it) = (self.real.reporting(), port.stats());
        let bits = |it: Option<f64>| it.map(f64::to_bits);
        assert_eq!(
            (it.dropped, it.trimmed, it.out_of_tolerance, it.margin_epoch),
            (
                real.dropped(),
                real.trimmed(),
                real.out_of_tolerance(),
                real.margin_epoch()
            )
        );
        assert_eq!(
            [
                it.drift,
                it.offset,
                it.margin,
                it.lasting_margin,
                it.spare_seen
            ]
            .map(bits),
            [
                real.drift(),
                real.offset(),
                real.margin(),
                real.lasting_margin(),
                real.spare_seen()
            ]
            .map(bits)
        );
        assert_eq!(port.front_deadline(), self.real.front_deadline().map(nanos));
        assert_eq!(port.has_pending(), self.real.has_pending());
        assert_eq!(port.is_committed(), self.real.is_committed());
        assert_eq!(port.pending_failed(), self.real.pending_failed());
        for track in 0..self.tracks.get() {
            let key = u16::try_from(track).expect("a small key");
            assert_eq!(port.holds(track), self.real.holds(&key));
            assert_eq!(port.follows_loss(track), self.real.follows_loss(&key));
        }
    }

    pub(crate) fn push(&mut self, key: u16, arrival: Arrival<T>) -> Result<Push, Error> {
        self.tickets += 1;
        let given = Given {
            track: key.into(),
            ticket: self.tickets,
            arrived: nanos(arrival.arrived),
            read: nanos(arrival.read),
            floor: arrival.deadline_floor.map(nanos),
            decode: arrival.decode.as_nanos(),
            restart: arrival.restart,
            sync: arrival.sync,
            leading: arrival.leading,
            cost: arrival.cost(),
            opens: arrival.delivered.opens,
            gap: arrival.delivered.gap,
        };
        self.both(
            &[key],
            |it| it.push(key, arrival),
            |it, now, answer| {
                let expected = match answer {
                    Ok(Push::Queued) => Ok(Pushed::Kept),
                    Ok(Push::Late) => Ok(Pushed::Late),
                    Ok(Push::Waiting) => Ok(Pushed::Waiting),
                    Err(it) => Err(refused(it)),
                };
                assert_eq!(it.push(given, now), expected);
            },
        )
    }

    pub(crate) fn poll_next(&mut self, waiter: &kio::Waiter) -> Poll<Result<Ready<u16, T>, Error>> {
        self.both(
            &[],
            |it| {
                let polled = it.active.poll_next(waiter);
                (it.active.next_deadline(), polled)
            },
            |it, now, (wake, polled)| {
                let said = it.poll(now);
                let expected = match polled {
                    Poll::Ready(Ok(it)) => Next::Ready(out(it, ticket(&said))),
                    Poll::Ready(Err(it)) => Next::Failed(refused(it)),
                    Poll::Pending => Next::Wait(wake.map(nanos)),
                };
                assert_eq!(said, expected);
            },
        )
        .1
    }

    pub(crate) fn poll_pending(
        &mut self,
        waiter: &kio::Waiter,
    ) -> Poll<Result<Ready<u16, T>, Error>> {
        self.both(
            &[],
            |it| {
                let polled = it.poll_pending(waiter);
                let wake = it
                    .pending()
                    .and_then(|it| it.engine.next_available_deadline(Some(&it.held)));
                (wake, polled)
            },
            |it, now, (wake, polled)| {
                let said = it.poll_pending(now);
                let expected = match polled {
                    Poll::Ready(Ok(it)) => Next::Ready(out(it, ticket(&said))),
                    Poll::Ready(Err(it)) => Next::Failed(refused(it)),
                    Poll::Pending => Next::Wait(wake.map(nanos)),
                };
                assert_eq!(said, expected);
            },
        )
        .1
    }

    pub(crate) fn full(&mut self, key: &u16, waiter: &kio::Waiter) -> bool {
        self.both(
            &[*key],
            |it| it.full(key, waiter),
            |it, now, full| assert_eq!(it.full((*key).into(), now).0, *full),
        )
    }

    pub(crate) fn expect(&mut self, keys: impl IntoIterator<Item = u16>) {
        let keys: Vec<u16> = keys.into_iter().collect();
        self.both(
            &keys,
            |it| it.active.expect(keys.iter().copied()),
            |it, _, ()| it.expect(&tracks(&keys)),
        );
    }

    pub(crate) fn await_held(&mut self, keys: Vec<u16>, length: Duration) {
        self.both(
            &keys,
            |it| it.active.await_held(keys.clone(), length),
            |it, _, ()| it.await_held(&tracks(&keys), span(length)),
        );
    }

    pub(crate) fn hold_behind(&mut self, keys: Vec<u16>, length: Duration) {
        self.both(
            &keys,
            |it| it.active.hold_behind(keys.clone(), length),
            |it, _, ()| it.hold_behind(&tracks(&keys), span(length)),
        );
    }

    pub(crate) fn start(
        &mut self,
        keys: impl IntoIterator<Item = u16>,
        expect: impl IntoIterator<Item = u16>,
    ) {
        let (keys, expect) = (Vec::from_iter(keys), Vec::from_iter(expect));
        self.both(
            &[&keys[..], &expect].concat(),
            |it| it.start(keys.iter().copied(), expect.iter().copied()),
            |it, _, ()| it.start(&tracks(&keys), &tracks(&expect)),
        );
    }

    pub(crate) fn expect_pending(
        &mut self,
        keys: impl IntoIterator<Item = u16>,
        expect: impl IntoIterator<Item = u16>,
    ) {
        let (keys, expect) = (Vec::from_iter(keys), Vec::from_iter(expect));
        self.both(
            &[&keys[..], &expect].concat(),
            |it| it.expect_pending(keys.iter().copied(), expect.iter().copied()),
            |it, _, ()| it.expect_pending(&tracks(&keys), &tracks(&expect)),
        );
    }

    pub(crate) fn hold_pending(&mut self, ready: Ready<u16, T>) {
        let given = out(&ready, 0);
        self.both(
            &[],
            |it| it.hold_pending(ready),
            |it, _, ()| it.hold_pending(given),
        );
    }

    pub(crate) fn take_pending(&mut self) -> Vec<Ready<u16, T>> {
        self.both(
            &[],
            |it| it.take_pending(),
            |it, _, all| {
                let mut said = it.take_pending();
                // The port has no order, and moq-mux that of its keys.
                said.sort_by_key(|it| it.track);
                said.iter_mut().for_each(|it| it.ticket = 0);
                assert_eq!(said, all.iter().map(|it| out(it, 0)).collect::<Vec<_>>());
            },
        )
    }

    pub(crate) fn commit(&mut self, ready: Ready<u16, T>) -> Result<(), moq_net::TimeOverflow> {
        let given = out(&ready, 0);
        let answer = self.real.commit(ready);
        if answer.is_err() {
            // The port saturates.
            self.port = None;
        }
        self.both(&[], |_| {}, |it, now, ()| it.commit(given, now));
        answer
    }

    pub(crate) fn cancel(&mut self) {
        self.both(&[], |it| it.cancel(), |it, _, ()| it.cancel());
    }

    pub(crate) fn adopted(&mut self) {
        self.both(&[], |it| it.adopted(), |it, _, ()| it.adopted());
    }

    pub(crate) fn lose(&mut self, key: &u16, ahead: bool) {
        self.both(
            &[*key],
            |it| it.lose(key, ahead),
            |it, _, ()| it.lose((*key).into(), ahead),
        );
    }

    pub(crate) fn forget(&mut self, key: &u16) {
        self.both(
            &[*key],
            |it| it.forget(key),
            |it, _, ()| it.forget((*key).into()),
        );
    }

    pub(crate) fn shed(&mut self, before: Instant) {
        self.both(
            &[],
            |it| it.shed(before),
            |it, _, ()| it.shed(nanos(before)),
        );
    }

    pub(crate) fn discard(&mut self, ready: &Ready<u16, T>) {
        self.both(
            &[],
            |it| it.discard(ready),
            |it, _, ()| it.discard(ready.track.into(), ready.first),
        );
    }

    pub(crate) fn at(&self, generation: u64, decode: Decode) -> Option<Instant> {
        let at = self.real.at(generation, decode);
        if let Some(it) = &self.port {
            assert_eq!(it.at(generation, decode.as_nanos()), at.map(nanos));
        }
        at
    }

    pub(crate) fn projected(&self, key: &u16, restart: u64, decode: Decode) -> Option<Instant> {
        let at = self.real.projected(key, restart, decode);
        if let Some(it) = self
            .port
            .as_ref()
            .filter(|_| usize::from(*key) < self.tracks.get())
        {
            assert_eq!(
                it.projected((*key).into(), restart, decode.as_nanos()),
                at.map(nanos)
            );
        }
        at
    }

    pub(crate) fn placement(&self, key: &u16, restart: u64, decode: Decode) -> Option<Instant> {
        let at = self.real.placement(key, restart, decode);
        if let Some(it) = self
            .port
            .as_ref()
            .filter(|_| usize::from(*key) < self.tracks.get())
        {
            assert_eq!(
                it.placement((*key).into(), restart, decode.as_nanos()),
                at.map(nanos)
            );
        }
        at
    }
}
