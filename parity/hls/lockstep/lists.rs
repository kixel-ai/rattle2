//! What a server asks the port about all renditions of a broadcast together, whenever something asks moq-hls. A child of moq-hls's
//! `export/renditions.rs`.

use std::sync::Arc;
use std::task::Poll;

use moq_net::Timestamp;

use super::super::log::{count, same};
use super::super::text::port_kind;
use super::{Producer, Rendition};

impl Producer {
    pub(in super::super) fn port_catalog(&self) -> port::Phase {
        if self.failure().is_some() {
            port::Phase::Failed
        } else if self.state.is_closed() {
            port::Phase::Ended
        } else {
            port::Phase::Live
        }
    }

    /// How much is known of a catalog, and the renditions that it has.
    pub(in super::super) fn port_reading(&self) -> (port::Reading, Vec<Arc<Rendition>>) {
        let state = self.state.read();
        let is_known = match state.sync {
            _ if state.is_closed() => true,
            Some(sync) => sync.interval.is_some(),
            None => false,
        };
        let reading = match state.sync {
            _ if is_known => port::Reading::Known,
            Some(_) => port::Reading::Listed,
            None => port::Reading::Unread,
        };
        (reading, state.listed().0.values().cloned().collect())
    }

    /// Whether the multivariant playlist waits, for these or for what the catalog includes.
    pub(in super::super) fn same_whole(&self, includes: port::Included, real: &Poll<()>) {
        let port = self.port_wanted().has_all(includes);
        let what = "whether it has all, with includes";
        same(what, &real.is_ready(), &port);
        let is_waiting = !self.state.read().waiting.is_empty();
        let kind = match port {
            _ if is_waiting && includes.all > 0 => "no interval yet, and includes",
            true => "yes",
            false => "no",
        };
        count(what, kind);
    }

    /// With the tracks that wait for the catalog's interval, of which moq-hls has no rendition yet.
    fn port_wanted(&self) -> port::Offers {
        let mut offers = self.port_offers(&self.snapshot());
        for (kind, _) in self.state.read().waiting.keys() {
            offers.add(port::Offer {
                kind: port_kind(*kind),
                is_enabled: true,
                binding: port::Binding::Open,
                standing: port::Standing {
                    phase: port::Phase::Live,
                    has_rows: false,
                    has_older: false,
                    has_init: false,
                },
            });
        }
        offers
    }

    fn port_offers(&self, all: &[Arc<Rendition>]) -> port::Offers {
        let catalog = self.port_catalog();
        let mut offers = port::Offers::new(catalog);
        for it in all {
            offers.add(it.port_offer(catalog));
        }
        offers
    }

    fn same_answer(
        &self,
        what: &'static str,
        all: &[Arc<Rendition>],
        real: bool,
        port: fn(port::Offers) -> bool,
    ) {
        same(what, &real, &port(self.port_offers(all)));
        count(what, if real { "yes" } else { "no" });
    }

    pub(super) fn same_ready(&self, real: &Poll<()>) {
        let all = self.snapshot();
        self.same_answer(
            "whether a manifest may be asked for",
            &all,
            real.is_ready(),
            port::Offers::is_ready,
        );
    }

    pub(super) fn same_settled(&self, real: &Poll<()>) {
        let all = self.snapshot();
        self.same_answer(
            "whether the multivariant playlist has all",
            &all,
            real.is_ready(),
            port::Offers::is_settled,
        );
    }

    pub(super) fn same_listable(&self, real: bool) {
        let what = "whether any may be listed";
        same(what, &real, &self.port_wanted().is_listable());
        count(what, if real { "yes" } else { "no" });
    }

    pub(super) fn same_video(&self, real: &Poll<()>) {
        let all = self.snapshot();
        self.same_answer(
            "whether a manifest has its video",
            &all,
            real.is_ready(),
            port::Offers::has_video,
        );
    }

    /// The request for a manifest keeps the renditions that there were.
    pub(in super::super) fn same_started(&self, all: &[Arc<Rendition>], real: &Poll<()>) {
        self.same_answer(
            "whether a manifest has a segment",
            all,
            real.is_ready(),
            port::Offers::is_started,
        );
    }

    /// What the manifest says of all of them, which it has just been asked for.
    pub(in super::super) fn same_presentation(&self, real: port::Presentation) {
        let catalog = self.port_catalog();
        let mut outline = port::Outline::new();
        let mut has_start = self.anchor().is_some();
        // Once the catalog failed, moq-hls looks at none of them.
        let mut all = self.snapshot();
        all.retain(|_| catalog != port::Phase::Failed);
        for it in all {
            has_start |= it.wall_clock(Timestamp::ZERO).is_some();
            let offer = it.port_offer(catalog);
            let representation = it.representation().ok().flatten();
            let mut timeline = Vec::new();
            let mut depth = 0;
            if let Some(it) = &representation {
                let span = |&(start, duration): &_| port::Span { start, duration };
                timeline.extend(it.segments.iter().map(span));
                depth = it.depth.as_nanos();
            }
            let port = outline.add(offer, it.init_pending(), &timeline, depth);
            let is_there = it.is_enabled() && representation.is_some();
            same("whether a manifest has a rendition", &is_there, &port);
        }
        let port = outline.end(catalog, self.window().as_nanos(), has_start);
        same("a presentation", &real, &port);
        count(
            "a presentation",
            match real {
                port::Presentation::Nothing => "nothing yet",
                port::Presentation::Refused => "refused",
                port::Presentation::Of {
                    is_finished: true, ..
                } => "finished",
                port::Presentation::Of { .. } => "live",
            },
        );
    }
}
