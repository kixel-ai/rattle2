//! `kuic-sock`'s own code by the names that `rattle/kuic_demux` and the queue of `rattle/kuic_endpoint` have for the port.

use std::net::{IpAddr, Ipv6Addr, SocketAddr};

use kuic_sock::{admission, demux};

/// `kuic-sock`'s maps seed themselves.
pub(crate) struct Seeds {
    pub(crate) key0: u64,
    pub(crate) key1: u64,
}

impl Seeds {
    fn forget(self) {
        let _ = (self.key0, self.key1);
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub(crate) struct Addr {
    pub(crate) ip: u128,
    pub(crate) port: u16,
}

impl Addr {
    /// As a socket of both families gives it.
    fn socket(self) -> SocketAddr {
        SocketAddr::new(IpAddr::V6(Ipv6Addr::from_bits(self.ip)), self.port)
    }

    /// As a socket of IPv4 alone does, if it is one.
    fn canonical(self) -> SocketAddr {
        SocketAddr::new(self.socket().ip().to_canonical(), self.port)
    }
}

pub(crate) use demux::{Discard, Route};

#[derive(Copy, Clone, PartialEq, Eq)]
pub(crate) enum Holder {
    WebRtc,
    Srt(u64),
}

/// `kuic-sock` ends a pin when its owner drops it.
pub(crate) struct Flows {
    it: demux::Flows,
    pins: Vec<(Addr, Holder, demux::Pin)>,
    owners: Vec<demux::SrtOwner>,
    current: Option<u64>,
}

impl Flows {
    pub(crate) fn new(seeds: Seeds) -> Self {
        seeds.forget();
        Self {
            it: demux::Flows::default(),
            pins: Vec::new(),
            owners: Vec::new(),
            current: None,
        }
    }

    pub(crate) fn route(&self, from: Addr, datagram: &[u8]) -> Route {
        let route = self.it.route(from.socket(), datagram);
        assert_eq!(route, self.it.route(from.canonical(), datagram));
        route
    }

    pub(crate) fn srt_owner(&mut self) -> Option<u64> {
        self.owners.push(self.it.srt_owner());
        self.current = Some(self.owners.len() as u64 - 1);
        self.current
    }

    pub(crate) fn retire(&mut self, owner: u64) {
        self.owners[owner as usize].retire();
        if self.current == Some(owner) {
            self.current = None;
        }
    }

    /// `kuic-sock` gives a pin that does nothing to an owner that isn't current.
    pub(crate) fn pin(&mut self, from: Addr, holder: Holder) -> bool {
        let pin = match holder {
            Holder::WebRtc => self.it.pin(from.canonical()),
            Holder::Srt(owner) => self.owners[owner as usize].pin(from.socket()),
        };
        self.pins.push((from, holder, pin));
        holder == Holder::WebRtc || holder == self.current.map_or(Holder::WebRtc, Holder::Srt)
    }

    pub(crate) fn release(&mut self, from: Addr, holder: Holder) {
        let at = self
            .pins
            .iter()
            .position(|it| (it.0, it.1) == (from, holder));
        self.pins.remove(at.expect("a pin that it gave"));
    }
}

pub(crate) struct Waiting(demux::Queue<u64>);

impl Waiting {
    pub(crate) fn new(seeds: Seeds, capacity: u64) -> Self {
        seeds.forget();
        Self(demux::Queue::new(capacity as usize))
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn push(&mut self, source: Addr, cost: u64, item: u64) -> bool {
        self.0.push(source.socket(), cost as usize, item).is_ok()
    }

    pub(crate) fn pop(&mut self) -> Option<u64> {
        self.0.pop()
    }

    pub(crate) fn clear(&mut self, seeds: Seeds) {
        seeds.forget();
        self.0.clear();
    }
}

/// `kuic-sock` only tells whether it is closed, and since when by its own clock.
pub(crate) enum Phase {
    Open,
    Closed(()),
}

pub(crate) struct Admission {
    it: admission::Admission,
    active: Vec<admission::Admitted>,
}

impl Admission {
    pub(crate) fn new() -> Self {
        Self {
            it: Default::default(),
            active: Vec::new(),
        }
    }

    pub(crate) fn phase(&self) -> Phase {
        match self.it.poll_close(&kio::Waiter::noop()).is_ready() {
            true => Phase::Closed(()),
            false => Phase::Open,
        }
    }

    pub(crate) fn enter(&mut self) -> bool {
        let admitted = self.it.enter();
        let is_in = admitted.is_some();
        self.active.extend(admitted);
        is_in
    }

    pub(crate) fn leave(&mut self, _: u64) {
        self.active.pop();
    }

    pub(crate) fn drain(&mut self, _: u64) {
        self.it.drain();
    }

    pub(crate) fn stop(&mut self, _: u64) {
        self.it.stop();
    }
}
