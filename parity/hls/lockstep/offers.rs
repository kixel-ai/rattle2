//! What a server asks the port about one playlist: whether the lists have it or wait for it, and what the URL of a segment or of an
//! init segment needs. A child of moq-hls's `export/rendition.rs`.

use std::task::Poll;
use std::time::Duration;

use bytes::Bytes;

use super::super::Sources;
use super::super::log::{count, same};
use super::super::text::port_kind;
use super::beside::served;
use super::open::{Served, fetched};
use super::segments::{At, Id, Parts};
use super::{Rendition, Result};

/// How the port names the segment of a URL.
pub(in super::super) fn port_name(id: &Id) -> (Option<&[u8]>, &[u8], port::By) {
    let by = match id.at {
        At::Sequence(segment) => port::By::Number(segment),
        At::Pts(millis) => port::By::Millis(millis),
    };
    (
        id.generation.as_deref().map(str::as_bytes),
        id.tag.as_bytes(),
        by,
    )
}

impl Rendition {
    /// What the port says of this playlist, unless it no longer goes along.
    pub(crate) fn ask_port<T>(&self, ask: impl FnOnce(&port::Rendition) -> T) -> Option<T> {
        self.port_to_read().map(|chain| ask(&chain.port))
    }

    /// The init segment that a URL names, unless the port no longer goes along.
    pub(crate) fn port_init(&self, hash: &[u8]) -> Option<Option<Bytes>> {
        let source = self.ask_port(|it| it.init_source(hash))?;
        let turn = |it: &Rendition| it.twin.place.get().map(|it| it.turn());
        Some(source.map(|source| {
            let lineage = self.lineage();
            let mut all = lineage.iter().map(|it| &**it).chain([self]);
            let owner = all.find(|it| turn(it) == Some(source));
            let init = owner.and_then(|it| it.run().init);
            let init = init.expect("the port has the init segments of these");
            init.bytes.clone()
        }))
    }

    fn port_binding(&self) -> port::Binding {
        let noop = kio::Waiter::noop();
        let binding = self.poll_media(&noop);
        if self.media.refusal().is_some() {
            port::Binding::Denied
        } else if self.media.is_minted() {
            port::Binding::Unnamed
        } else if self.live.unserved() {
            port::Binding::Unserved
        } else {
            match binding.poll_status(&noop) {
                Poll::Ready(moq_mux::binding::Status::Unannounced) => port::Binding::Unannounced,
                _ => port::Binding::Open,
            }
        }
    }

    /// How far it is, which its port has to say too, unless that no longer goes along.
    fn port_standing(&self) -> port::Standing {
        // It may ask for a playlist, which can build an init segment.
        self.port_sibling();
        let window = self.live.window();
        let standing = port::Standing {
            phase: if window.failed.is_some() {
                port::Phase::Failed
            } else if self.live.lists() {
                port::Phase::Live
            } else {
                port::Phase::Ended
            },
            has_rows: !window.segments.is_empty(),
            has_older: self
                .lineage()
                .iter()
                .any(|it| !it.live.window().segments.is_empty()),
            has_init: self.run().init.is_some(),
        };
        let Some(chain) = self.port_to_read() else {
            count("how far a rendition is", "without its port");
            return standing;
        };
        let mut port = chain.port.standing();
        if port.phase == port::Phase::Failed {
            // Each lets go of older tracks when it wants, and nothing asks for them anymore.
            port.has_older = standing.has_older;
        }
        same("how far a rendition is", &standing, &port);
        count("how far a rendition is", "the same");
        standing
    }

    /// What the port calls an offer, once both answer the same of this one.
    pub(in super::super) fn port_offer(&self, catalog: port::Phase) -> port::Offer {
        let offer = port::Offer {
            kind: port_kind(self.kind),
            is_enabled: self.is_enabled(),
            binding: self.port_binding(),
            standing: self.port_standing(),
        };
        let noop = kio::Waiter::noop();
        let real = [
            ("refused", self.poll_refused(&noop).is_ready()),
            ("awaited", self.poll_servable(&noop)),
            ("playable", self.poll_playable(&noop).is_ready()),
            ("represented", self.poll_represented(&noop).is_ready()),
            ("listed", self.is_enabled() && self.is_advertised()),
        ];
        let port = [
            ("refused", offer.is_refused()),
            ("awaited", offer.is_awaited()),
            ("playable", offer.is_playable()),
            ("represented", offer.is_represented()),
            ("listed", offer.is_listed(catalog)),
        ];
        same("an offer", &(offer, real), &(offer, port));
        for (name, is_so) in real {
            if is_so {
                count("an offer", name);
            }
        }
        offer
    }

    /// Whether a request for a segment waits until one is listed.
    pub(super) fn same_wait(&self, id: &Id, real: &Poll<()>) {
        if let Some(chain) = self.port_to_read() {
            let (generation, tag, by) = port_name(id);
            let port = chain.port.awaits(generation, tag, by);
            same("a wait for a segment", &real.is_pending(), &port);
            let end = if port { "it waits" } else { "it doesn't" };
            count("a wait for a segment", end);
        }
    }

    /// Which groups a request for a segment then needs, or one for a segment that has to be listed.
    pub(super) fn same_fetch(&self, id: &Id, is_listed: bool, real: &Result<Option<Parts>>) {
        if self.port_to_read().is_none() {
            return;
        }
        let turn = |it: &Rendition| it.twin.place.get().map(|it| it.turn());
        let needs = fetched(self, id, turn)
            .and_then(|(turn, groups, served)| Some((turn?, groups, served)));
        let Some(chain) = self.port_to_read() else {
            return;
        };
        let (generation, tag, by) = port_name(id);
        let port = chain.port.fetch(generation, tag, by);
        let port = port.map(|(turn, groups, it)| (turn, groups.to_vec(), served(it)));
        same("what a segment needs", &needs, &port);
        let is_there = port.is_some_and(|it| !is_listed || it.2 == Served::Whole);
        same("a segment", &matches!(real, Ok(Some(_))), &is_there);
        let end = match needs {
            Some((_, _, Served::Whole)) => "all of it",
            Some((_, _, Served::SoFar)) => "what there is so far",
            Some((_, _, Served::ButLast)) => "all before a cut",
            None => "nothing",
        };
        count("what a segment needs", end);
    }

    /// Whose init segment a URL names.
    pub(super) fn same_init(&self, hash: &str, real: &Result<Option<(Bytes, Sources)>>) {
        let Ok(real) = real else {
            return;
        };
        let lineage = self.lineage();
        // A server that may not read an older track doesn't say its init segment, and the port doesn't know of that.
        let is_denied = |it: &Rendition| it.is_minted() || it.authorize().is_err();
        if lineage.iter().any(|it| is_denied(it)) {
            return count("an init segment", "of what may not be read");
        }
        let Some(port) = self.port_init(hash.as_bytes()) else {
            return;
        };
        same(
            "an init segment",
            &real.as_ref().map(|it| &it.0),
            &port.as_ref(),
        );
        let own = self.run().init;
        let end = match port {
            None => "that it doesn't have",
            Some(_) if own.is_some_and(|it| *it.hash == *hash) => "of the newest track",
            Some(_) => "of an older track",
        };
        count("an init segment", end);
    }
}

pub(super) fn same_rate(bytes: usize, duration: Duration, length: Duration, real: u64) {
    let port = port::bit_rate(bytes as u64, duration.as_nanos(), length.as_nanos());
    same("a bit rate", &real, &port);
    count("a bit rate", "the same");
}
