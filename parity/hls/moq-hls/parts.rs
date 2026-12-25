//! Has a real index of the parts follow its rendition, with parts from a script. A child of moq-hls's
//! `export/rendition/parts.rs`, whose readers are private.
//!
//! No media ever comes, so each fetch waits for its track until a script gives it a part or ends it.

use std::sync::{Arc, OnceLock, Weak};
use std::time::Duration;

use hang::catalog::{Container, VideoCodec, VideoConfig};
use kio::Task;
use moq_mux::container::{Frame, fmp4};
use moq_net::Timestamp;

use super::super::{Fetch, FetchKey, Fetching, Rendition, segments};
use super::{Entry, Index, Watch};

/// Only moq-mux can make one, so the first is real and the others are copies with another length.
fn part(it: crate::export::api::Part) -> fmp4::Part {
    static FIRST: OnceLock<fmp4::Part> = OnceLock::new();
    let first = FIRST.get_or_init(|| {
        let mut config = VideoConfig::new(VideoCodec::VP8);
        config.container = Container::Legacy;
        config.coded_width = Some(16);
        config.coded_height = Some(16);
        let muxer = fmp4::Muxer::video(&config).expect("a plain config");
        let mut cut = muxer
            .parts(0, Duration::from_millis(500))
            .expect("a plain config");
        let start = Timestamp::from_millis(0).expect("zero");
        let mut frame = Frame::new(start, vec![0x10, 0, 0, 0x9d, 1, 0x2a, 16, 0, 16, 0]);
        frame.keyframe = true;
        let mut parts = cut.push(frame).expect("a keyframe");
        let end = Timestamp::from_millis(500).expect("half a second");
        parts.extend(cut.finish(Some(end)).expect("a keyframe"));
        parts.pop().expect("a part of one frame")
    });
    let mut part = first.clone();
    part.bytes = vec![0; usize::try_from(it.length).expect("a short one")].into();
    part.duration = Duration::from_nanos(u64::try_from(it.duration).expect("a short one"));
    part.independent = it.is_independent;
    part
}

pub(crate) struct Cuts {
    /// Weak, as moq-hls counts on from a rendition for as long as anything holds that.
    rendition: Weak<Rendition>,
    watch: Watch,
}

impl Cuts {
    pub(crate) fn new(rendition: &Arc<Rendition>) -> Self {
        Self {
            rendition: Arc::downgrade(rendition),
            watch: Watch::new(rendition),
        }
    }

    fn rendition(&self) -> Arc<Rendition> {
        self.rendition.upgrade().expect("the newest one")
    }

    pub(crate) fn follow(&mut self) {
        let _ = self.watch.poll(&kio::Waiter::noop());
    }

    /// As an idle rendition does it.
    pub(crate) fn clear(&mut self) {
        let rendition = self.rendition();
        *rendition.parts.write_any() = Arc::default();
        self.watch = Watch::new(&rendition);
    }

    /// Those that wait for parts, oldest first.
    pub(crate) fn cutting(&self) -> Vec<FetchKey> {
        let rendition = self.rendition();
        let index: Arc<Index> = rendition.parts.read().clone();
        if index.resets != rendition.live.resets() {
            return Vec::new();
        }
        let is_cutting = |it: &(&FetchKey, &Entry)| matches!(it.1, Entry::Cutting(_));
        let mut all: Vec<_> = index
            .cuts
            .iter()
            .filter(is_cutting)
            .map(|it| it.0.clone())
            .collect();
        all.sort_by_key(|it| it.2);
        all
    }

    /// Whether there is nothing left to cut.
    pub(crate) fn finished(&self) -> bool {
        let rendition = self.rendition();
        let index = rendition.parts.read();
        index.finished && index.resets == rendition.live.resets()
    }

    /// Gives a fetch some parts, and then ends it whole, unavailable or not at all.
    ///
    /// The index polls it after each, as the port gets one at a time. A reader that finds too many at once gives up without having
    /// seen the first, which then doesn't settle the part target.
    pub(crate) fn add(
        &mut self,
        which: usize,
        parts: Vec<crate::export::api::Part>,
        end: Option<bool>,
    ) {
        let cutting = self.cutting();
        let Some(at) = cutting.len().checked_sub(which + 1) else {
            return;
        };
        let key = &cutting[at];
        for it in parts {
            self.feed(key, |fetch| fetch.parts.push(part(it)));
        }
        if let Some(is_whole) = end {
            self.feed(key, |fetch| {
                fetch.state = if is_whole {
                    Fetching::Whole(Default::default())
                } else {
                    Fetching::Unavailable
                };
            });
        }
    }

    fn feed(&mut self, key: &FetchKey, change: impl FnOnce(&mut Fetch)) {
        // One that ended has no reader.
        if let Some(reader) = self.watch.readers.get(key) {
            change(&mut segments::open::cut(reader).cutter.lock().fetch);
            self.follow();
        }
    }
}

/// What an index has of one segment, for the lockstep.
#[cfg(test)]
pub(crate) struct Seen {
    pub(crate) key: FetchKey,
    pub(crate) parts: Vec<super::Part>,
    /// Whether these are all, or none can be had. `None` while more come.
    pub(crate) end: Option<bool>,
}

/// Oldest first.
#[cfg(test)]
pub(crate) fn seen(index: &Index) -> Vec<Seen> {
    let mut all: Vec<_> = index
        .cuts
        .iter()
        .map(|(key, entry)| Seen {
            key: key.clone(),
            parts: entry.parts().to_vec(),
            end: match entry {
                Entry::Cutting(_) => None,
                Entry::Whole(_) => Some(true),
                Entry::Unavailable => Some(false),
            },
        })
        .collect();
    all.sort_by_key(|it| it.key.2);
    all
}

/// Whether nothing changes in it again, and whether its reader came to the newest group.
#[cfg(test)]
pub(crate) fn phase(index: &Index) -> (bool, bool) {
    (index.finished, index.caught_up)
}
