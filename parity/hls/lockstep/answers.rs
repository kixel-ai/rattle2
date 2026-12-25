//! Answers a request with the port alone, as moq-hls's server would by now. What isn't the port's comes from moq-hls: the bytes of an
//! init segment, and what the catalog says of a rendition. A module of moq-hls's `export`.

use std::sync::Arc;

use bytes::Bytes;

use super::text::port_representation;
use super::{Broadcaster, Kind, Rendition};

/// What a request gets.
pub(crate) enum Answer {
    Text(Vec<u8>),
    Init(Bytes),
    /// The media of a segment, or this part of it.
    Media(Option<port::Range>),
    /// A status that says no.
    Refused(u16),
    /// A playlist whose segment, or part, is too far ahead.
    TooFar,
    /// The port no longer goes along with one of the playlists that it needs.
    Apart,
}

const MISSING: Answer = Answer::Refused(404);

/// An error of a rendition that is refused.
fn refusal(offer: port::Offer) -> Answer {
    Answer::Refused(match offer.binding {
        port::Binding::Denied => 403,
        port::Binding::Unnamed => 409,
        _ => 500,
    })
}

impl Broadcaster {
    /// `found` is what the path is of, which the catalog may no longer have, and the run that its playlist was in when the request came.
    pub(crate) fn port_answer(
        &self,
        path: &str,
        query: Option<&str>,
        range: Option<&str>,
        found: Option<(&Rendition, Option<port::Epoch>)>,
    ) -> Answer {
        let rendition = found.map(|it| it.0);
        let epoch = found.and_then(|it| it.1);
        let query = query.map(str::as_bytes);
        let Some(route) = port::route(path.as_bytes()) else {
            return MISSING;
        };
        if route.broadcast != [b"live"] {
            return MISSING;
        }
        let child = query.and_then(port::child_query);
        let child = child.as_deref();
        match &route.file {
            port::File::Master => self.port_master(child),
            port::File::Manifest => self.port_manifest(child),
            port::File::Media(place) => self.port_at(place, rendition, |it, offer| {
                self.port_media(it, offer, epoch, query, child)
            }),
            port::File::Init(place, hash) => {
                self.port_at(place, rendition, |it, _| match it.port_init(hash) {
                    None => Answer::Apart,
                    Some(None) => MISSING,
                    Some(Some(init)) => Answer::Init(init),
                })
            }
            port::File::Segment(_, name) if !port::has_our_rules(&name.tag) => MISSING,
            port::File::Segment(place, name) => self.port_at(place, rendition, |it, _| {
                let generation = name.generation.as_deref();
                match it.ask_port(|it| it.fetch(generation, &name.tag, name.by).is_some()) {
                    None => Answer::Apart,
                    Some(false) => MISSING,
                    Some(true) => {
                        Answer::Media(range.and_then(|it| port::Range::parse(it.as_bytes())))
                    }
                }
            }),
        }
    }

    fn port_offers(&self) -> Vec<(Arc<Rendition>, port::Offer)> {
        let catalog = self.renditions.port_catalog();
        let all = self.renditions.snapshot().into_iter();
        all.map(|it| (it.clone(), it.port_offer(catalog))).collect()
    }

    fn port_listed(&self) -> Vec<Arc<Rendition>> {
        let catalog = self.renditions.port_catalog();
        let all = self.port_offers().into_iter();
        let listed = all.filter(|(_, offer)| offer.is_listed(catalog));
        listed.map(|it| it.0).collect()
    }

    fn port_uri(&self, it: &Rendition, query: Option<&[u8]>) -> Vec<u8> {
        let kind = super::text::port_kind(it.kind);
        port::rendition_uri(self.token.as_bytes(), kind, it.name.as_bytes(), query)
    }

    fn port_master(&self, query: Option<&[u8]>) -> Answer {
        let (mut video, mut audio) = (Vec::new(), Vec::new());
        for it in self.port_listed() {
            let uri = self.port_uri(&it, query);
            match it.kind {
                Kind::Video => video.push(port::Video {
                    uri,
                    bandwidth: it.bandwidth(),
                    width: it.width,
                    height: it.height,
                    codec: it.codec.clone().into(),
                }),
                Kind::Audio => audio.push(port::Audio {
                    name: it.label().unwrap_or_else(|| it.name.clone()).into(),
                    uri,
                    bandwidth: it.bandwidth(),
                    codec: it.codec.clone().into(),
                    lang: it.lang().map(Into::into),
                }),
            }
        }
        if video.is_empty() && audio.is_empty() {
            return MISSING;
        }
        Answer::Text(port::multivariant(video, audio))
    }

    fn port_manifest(&self, query: Option<&[u8]>) -> Answer {
        let catalog = self.renditions.port_catalog();
        let mut outline = port::Outline::new();
        let (mut video, mut audio) = (Vec::new(), Vec::new());
        let mut start = None;
        for (it, offer) in self.port_offers() {
            start = start.or_else(|| it.wall_clock(moq_net::Timestamp::ZERO));
            let ask = |it: &port::Rendition| (it.timeline(), it.depth());
            let Some((timeline, depth)) = it.ask_port(ask) else {
                return Answer::Apart;
            };
            if !outline.add(offer, it.init_pending(), &timeline, depth) {
                continue;
            }
            let Ok(Some(real)) = it.representation() else {
                return MISSING;
            };
            let mut port = port_representation(&real);
            port.segments = timeline;
            match it.kind {
                Kind::Video => video.push(port),
                Kind::Audio => audio.push(port),
            }
        }
        let anchor = self.renditions.anchor();
        let has_start = start.or(anchor).is_some();
        match outline.end(catalog, self.renditions.window().as_nanos(), has_start) {
            port::Presentation::Nothing => MISSING,
            port::Presentation::Refused => Answer::Refused(500),
            port::Presentation::Of {
                window,
                is_finished,
            } => {
                let start = if is_finished { start } else { start.or(anchor) };
                let manifest = port::Manifest {
                    identity: self.token.as_bytes().to_vec(),
                    availability_start: start.map(super::text::nanos),
                    publish: super::text::nanos(self.clock.wall()),
                    window,
                    is_finished,
                    video,
                    audio,
                };
                Answer::Text(port::manifest(manifest, query))
            }
        }
    }

    fn port_at(
        &self,
        place: &port::Place,
        rendition: Option<&Rendition>,
        answer: impl FnOnce(&Rendition, port::Offer) -> Answer,
    ) -> Answer {
        if place.identity != self.token.as_bytes() || place.include.is_some() {
            return MISSING;
        }
        let is_it = |it: &&Rendition| {
            super::text::port_kind(it.kind) == place.kind && it.name.as_bytes() == place.name
        };
        let Some(it) = rendition.filter(is_it) else {
            return MISSING;
        };
        let offer = it.port_offer(self.renditions.port_catalog());
        match offer.binding {
            port::Binding::Denied | port::Binding::Unnamed => refusal(offer),
            _ => answer(it, offer),
        }
    }

    fn port_media(
        &self,
        rendition: &Rendition,
        offer: port::Offer,
        epoch: Option<port::Epoch>,
        query: Option<&[u8]>,
        child: Option<&[u8]>,
    ) -> Answer {
        let mut is_too_far = Some(false);
        if offer.standing.phase == port::Phase::Live {
            match query.map_or(port::Reload::Now, port::reload) {
                port::Reload::Now => {}
                port::Reload::Invalid => return Answer::Refused(400),
                port::Reload::For { segment, part } => {
                    is_too_far = epoch.and_then(|epoch| {
                        let request = port::request(segment, part, epoch);
                        rendition.ask_port(|it| it.reload(Some(request)) == port::Answer::TooFar)
                    });
                }
            }
        }
        match is_too_far {
            None => return Answer::Apart,
            Some(true) => return Answer::TooFar,
            Some(false) => {}
        }
        if offer.is_refused() {
            return refusal(offer);
        }
        let listed = self.port_listed();
        let mut targets = Vec::new();
        for it in listed.iter().map(|it| &**it).chain([rendition]) {
            let Some(target) = it.ask_port(port::Rendition::part_target_so_far) else {
                return Answer::Apart;
            };
            targets.push(target);
        }
        let low_latency = port::LowLatency {
            hold_back: port::hold_back(&targets),
            is_delta: query.is_some_and(port::takes_delta),
        };
        let clock = rendition.port_clock();
        let playlist = rendition.ask_port(|it| it.media_playlist(clock, child, Some(low_latency)));
        let mut playlist = match playlist {
            None => return Answer::Apart,
            Some(None) => return MISSING,
            Some(Some(playlist)) => playlist,
        };
        if !playlist.ends_with(b"#EXT-X-ENDLIST\n") {
            for it in listed {
                if std::ptr::eq(&*it, rendition) {
                    continue;
                }
                let Some(last) = it.ask_port(port::Rendition::last_part) else {
                    return Answer::Apart;
                };
                if let Some((segment, part)) = last {
                    let uri = self.port_uri(&it, child);
                    port::report(false, &uri, segment, part, &mut playlist);
                }
            }
        }
        Answer::Text(playlist)
    }
}
