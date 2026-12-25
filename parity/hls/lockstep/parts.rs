//! The parts of low-latency HLS in the port of a playlist. Whenever moq-hls's index of them went on, the port follows and gets the
//! parts that are new. Then both have to cut the same segments, write the same playlists with parts and answer each reload alike. A
//! child of moq-hls's `export/rendition.rs`.

use std::collections::BTreeMap;
use std::sync::MutexGuard;
use std::task::Poll;

use super::super::Sources;
use super::super::log::{same, same_text};
use super::super::playlist::LowLatency;
use super::open::{Served, part_groups};
use super::parts::open::{phase, seen};
use super::twin::{Chain, lock};
use super::{Config, FetchKey, Follow, Rendition};

/// What a playlist may have of parts, so that we see that the streams reach each.
const MARKS: [&str; 5] = [
    "EXT-X-PART:",
    "PRELOAD-HINT",
    "EXT-X-SKIP",
    "BYTERANGE",
    "INDEPENDENT",
];

/// What the port of a playlist was told of its parts.
#[derive(Default)]
pub(super) struct Parts {
    /// How many parts it got of each that it is still cutting.
    given: BTreeMap<u64, usize>,
    /// What moq-hls's index had last, and in which run of the timeline.
    keys: Vec<FetchKey>,
    run: (u64, u64),
    /// The port's name for each run of the timeline: of which rendition, and how often that had lost its rows.
    runs: BTreeMap<(u64, u64), port::Epoch>,
    /// Whether it had a part target.
    pub(super) has_target: bool,
}

/// Which parts of a segment a URL has, as moq-hls's side of the scripts says it.
pub(super) fn served(it: port::Served) -> Served {
    match it {
        port::Served::Whole => Served::Whole,
        port::Served::SoFar => Served::SoFar,
        port::Served::ButLast => Served::ButLast,
    }
}

impl Follow {
    /// Groups may be missing, or that is settled. The segment that isn't complete isn't listed until then.
    pub(super) fn beside_doubt(&self, rendition: &std::sync::Weak<Rendition>) {
        let Some(rendition) = rendition.upgrade() else {
            return;
        };
        let Some(place) = rendition.twin.place.get() else {
            return;
        };
        let mut chain = lock(&place.chain);
        if chain.apart.is_none() && !chain.is_over && place.turn() == chain.reading {
            chain.port.doubt(self.pending_gap.is_some());
        }
    }
}

impl Rendition {
    /// The frame rate that the catalog says, as `Rendition::video` and `Rendition::audio` have it.
    pub(super) fn port_rate(&self) -> Option<f64> {
        match &self.config {
            Config::Video(_) => self.metadata.read().expect("metadata lock").framerate,
            Config::Audio(config) => match &config.codec {
                hang::catalog::AudioCodec::AAC(codec) => {
                    let frame = if codec.profile >= 5 { 2048 } else { 1024 };
                    Some(f64::from(config.sample_rate) / f64::from(frame))
                }
                _ => None,
            },
        }
    }

    /// The port as something reads this playlist, unless that is another's by now, is refused or no longer goes along.
    pub(super) fn port_to_read(&self) -> Option<MutexGuard<'_, Chain>> {
        if self.media.refusal().is_some() || self.media.is_minted() || self.is_cleared() {
            return None;
        }
        // As `poll_retired` says, it ends with the next poll. The port already did.
        let is_ending = {
            let claim = self.claim();
            claim.retired && !claim.pending && self.live.lists()
        };
        if is_ending {
            return None;
        }
        self.port_sibling();
        let resets = self.live.resets();
        let mut chain = self.port_with_inits(None)?;
        chain.retire();
        let (turn, epoch) = (chain.newest, chain.port.epoch());
        // The first name that it had. If it changed, a request would wait for another run.
        chain.beside.runs.entry((turn, resets)).or_insert(epoch);
        Some(chain)
    }

    /// Nobody reads it, so it lets go of its parts.
    pub(super) fn port_clear(&self) {
        if let Some(mut chain) = self.port_as_newest() {
            chain.port.clear_parts();
            chain.beside.given.clear();
            chain.beside.keys.clear();
        }
    }

    /// The index just went on.
    pub(super) fn port_parts(&self) {
        let has_target = self.part_target.get().is_some();
        if let Some(place) = self.twin.place.get() {
            let mut chain = lock(&place.chain);
            if place.turn() == chain.newest {
                chain.beside.has_target = has_target;
            } else if has_target && !chain.beside.has_target {
                // Its reader goes on for a while. The port only cuts what the newest playlist lists.
                chain.leave_behind("a track that was replaced set the part target");
            }
        }
        let index = self.parts.read().clone();
        if index.resets != self.live.resets() {
            return;
        }
        let (is_finished, is_caught_up) = phase(&index);
        let all = seen(&index);
        // What each segment has now: its groups, and whether these are all.
        let mut owners = vec![(self.twin.place.get().map(|it| it.turn()), self.live.clone())];
        owners.extend(
            self.lineage()
                .iter()
                .map(|it| (it.twin.place.get().map(|it| it.turn()), it.live.clone())),
        );
        let groups: Vec<_> = all
            .iter()
            .map(|it| {
                let (_, tag, segment, _) = &it.key;
                let row = owners
                    .iter()
                    .find_map(|(turn, live)| Some((*turn, live.row(tag, *segment)?.groups, true)));
                let open = || Some((owners[0].0, self.live.open(tag, *segment)?.groups, false));
                let (turn, groups, is_whole) = row.or_else(open)?;
                Some((turn?, groups.prefix(usize::MAX).to_vec(), is_whole))
            })
            .collect();
        let Some(mut guard) = self.port_to_read() else {
            return;
        };
        let it = &mut *guard;
        let run = (it.newest, index.resets);
        if it.beside.run != run {
            it.beside.run = run;
            it.beside.keys.clear();
        }
        it.port.follow_parts(is_caught_up);
        let given = std::mem::take(&mut it.beside.given);
        for (id, segment) in it.port.cutting() {
            let Some(at) = all.iter().position(|it| it.key.2 == segment) else {
                same("a segment that is cut", &None, &Some(segment));
                continue;
            };
            let port = port::cut_groups(&it.port, id);
            let real = groups[at].as_ref();
            let real = real.map(|(turn, groups, is_whole)| (*turn, &**groups, *is_whole));
            same("the groups of a segment that is cut", &real, &port);
            let had = given.get(&id).copied();
            let is_known = it.beside.keys.contains(&all[at].key);
            same(
                "whether a segment was cut before",
                &is_known,
                &had.is_some(),
            );
            let had = had.unwrap_or(0);
            let parts = all[at].parts.get(had..).unwrap_or_default();
            for part in parts {
                let duration = part.duration.as_nanos();
                it.port.part(id, duration, part.length, part.independent);
            }
            match all[at].end {
                None => {
                    it.beside.given.insert(id, had + parts.len());
                }
                Some(true) => it.port.finish_parts(id),
                Some(false) => it.port.lose_parts(id),
            }
        }
        let port: Vec<_> = it.port.cutting().iter().map(|it| it.1).collect();
        let real = all.iter().filter(|it| it.end.is_none());
        same("what is cut", &real.map(|it| it.key.2).collect(), &port);
        same(
            "the end of all parts",
            &is_finished,
            &it.port.has_last_parts(),
        );
        for end in all.iter().map(|it| it.end) {
            it.marks.insert(match end {
                None => "a segment whose parts are cut",
                Some(true) => "a segment with all parts",
                Some(false) => "a segment whose parts are gone",
            });
        }
        if it.reading != it.newest {
            it.marks.insert("parts before its track is read");
        }
        it.beside.keys = all.into_iter().map(|it| it.key).collect();
        it.agreed += 1;
        drop(guard);
        self.same_edge();
    }

    /// Both find the same for the URL of each part, by the tag that a segment has or had, and nothing for others.
    fn same_part_groups(&self) {
        let mut asked = Vec::new();
        let mut all = self.lineage();
        all.retain(|it| it.live.lists() || !it.live.window().segments.is_empty());
        for it in all.iter().map(|it| &**it).chain([self]) {
            for row in it.live.window().segments {
                asked.extend(row.original.map(|tag| (tag, row.segment)));
                asked.push((row.tag, row.segment));
            }
            let next = asked.last().map_or(0, |(_, segment)| segment + 1);
            asked.extend([(it.tag.clone(), next), (it.tag.clone(), next + 1)]);
        }
        let real: Vec<_> = asked
            .iter()
            .map(|(tag, segment)| {
                let turn = |it: &Rendition| it.twin.place.get().map(|it| it.turn());
                let (turn, groups, served) = part_groups(self, tag, *segment, turn)?;
                Some((turn?, groups, served))
            })
            .collect();
        let Some(mut guard) = self.port_to_read() else {
            return;
        };
        let it = &mut *guard;
        for ((tag, segment), real) in asked.iter().zip(&real) {
            let port = port::part_groups(&it.port, tag.as_bytes(), *segment);
            let port = port.map(|(turn, groups, it)| (turn, groups.to_vec(), served(it)));
            same("the groups for the URL of a part", real, &port);
            it.marks.insert(match real {
                Some((_, _, Served::Whole)) => "parts of a segment that is listed",
                Some((_, _, Served::SoFar)) => "parts of the segment that isn't complete",
                Some((_, _, Served::ButLast)) => "parts by the URL before a cut",
                None => "no parts",
            });
        }
        it.agreed += 1;
    }

    /// Both say the same of the newest part.
    fn same_edge(&self) {
        let last = self
            .last_part()
            .map(|(segment, part)| (segment, part as u64));
        let target = self.known_playlist_target().map(|it| it.as_nanos());
        let Some(chain) = self.port_to_read() else {
            return;
        };
        same("the last part", &last, &chain.port.last_part());
        let port = chain.port.part_target_so_far();
        same("a part target", &target, &Some(port));
    }

    /// Something reads this playlist with parts.
    pub(super) fn same_low_latency(
        &self,
        query: Option<&str>,
        low_latency: LowLatency,
        real: &crate::Result<Option<(String, Sources)>>,
    ) {
        self.same_edge();
        self.same_part_groups();
        let Some(mut guard) = self.port_to_read() else {
            return;
        };
        let it = &mut *guard;
        let low_latency = port::LowLatency {
            hold_back: low_latency.hold_back.as_nanos(),
            is_delta: low_latency.skip,
        };
        let query = query.map(str::as_bytes);
        let port = it
            .port
            .media_playlist(self.port_clock(), query, Some(low_latency));
        let real = real.as_ref().ok().and_then(|it| it.as_ref());
        let real = real.map_or("", |it| &it.0);
        same_text("a playlist with parts", real, &port.unwrap_or_default());
        it.marks
            .extend(MARKS.iter().filter(|it| real.contains(*it)));
        it.agreed += 1;
    }

    /// A request for this playlist waits, or doesn't.
    pub(super) fn same_reload(&self, reload: Option<(u64, Option<usize>, u64)>, real: &Poll<bool>) {
        let Some(mut guard) = self.port_to_read() else {
            return;
        };
        let it = &mut *guard;
        let request = reload.and_then(|(segment, part, resets)| {
            // As if it asked for nothing, if the port never had it.
            let epoch = it.beside.runs.get(&(it.newest, resets))?;
            Some(port::request(segment, part.map(|it| it as u64), *epoch))
        });
        let port = match it.port.reload(request) {
            port::Answer::Wait => Poll::Pending,
            port::Answer::Ready => Poll::Ready(true),
            port::Answer::TooFar => Poll::Ready(false),
        };
        same("an answer to a reload", real, &port);
        it.marks.insert(match port {
            Poll::Pending => "a reload that waits",
            Poll::Ready(true) => "a reload that is answered",
            Poll::Ready(false) => "a reload that is too far ahead",
        });
        it.agreed += 1;
    }
}
