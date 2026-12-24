//! Moves a real rendition as its watcher does, but from a script. A child of moq-hls's `export/rendition.rs`, whose watcher is
//! private.

use std::sync::{Arc, Weak};
use std::time::Duration;

use hang::catalog::{Clock, Container, VideoCodec, VideoConfig};
use moq_net::Timestamp;

use super::super::driver::Spawner;
use super::super::renditions;
use super::super::segments::open::Reader;
use super::{At, Follow, Init, Rendition, grid};
use crate::open::{put, put_all, put_option};

pub(crate) struct Export {
    rendition: Arc<Rendition>,
    weak: Weak<Rendition>,
    follow: Follow,
    cursor: Option<Reader>,
    /// Closing any of them would end the rendition.
    _open: (
        moq_net::origin::Producer,
        moq_net::broadcast::Producer,
        super::super::Driver,
    ),
}

impl Export {
    pub(crate) fn new(
        interval: u64,
        depth: u64,
        max_age: Option<u64>,
        clock: Option<(u64, u32)>,
    ) -> Self {
        let (origin, _) = moq_net::origin::Producer::new(moq_net::origin::Config::default());
        let broadcast = moq_net::broadcast::Info::new().produce();
        let source = moq_mux::Source::new(origin.consume(), broadcast.consume());
        let (spawner, driver) = Spawner::new();
        let producer = renditions::Producer::new(Duration::from_nanos(depth), spawner, false);
        let clock = clock.map(|(wall, scale)| {
            let wall =
                Timestamp::from_scale(wall, scale.into()).expect("the script gives one that fits");
            Clock::new(wall).expect("the script gives one that JSON keeps")
        });
        let mut config = VideoConfig::new(VideoCodec::VP8);
        config.container = Container::Legacy;
        let interval = Duration::from_nanos(interval);
        let mut rendition = Rendition::video(
            "video".into(),
            &config,
            &source,
            interval,
            clock,
            producer.fanout(),
        )
        .expect("a plain config");
        // The names that `api.rt` gives the port too.
        rendition.tag = "r8-01234567".into();
        rendition.run_mut().init = Some(Arc::new(Init {
            bytes: Default::default(),
            hash: "0123abcd".into(),
        }));
        *rendition.max_age.lock().expect("one thread") = max_age.map(Duration::from_nanos);
        let rendition = Arc::new(rendition);
        Self {
            weak: Arc::downgrade(&rendition),
            follow: Follow::new(&rendition),
            rendition,
            cursor: None,
            _open: (origin, broadcast, driver),
        }
    }

    fn list(&mut self, slots: Vec<grid::Slot>, read: Option<super::Read>) {
        let done = self.follow.list(&self.weak, slots, read, None, false);
        assert!(done.is_none(), "only a retired rendition stops here");
    }

    /// As `Follow::first` does it.
    pub(crate) fn group(&mut self, start: u64, pts: Timestamp, media: Timestamp, reach: Timestamp) {
        let mut slots = self.follow.grid.group(start, pts, media);
        slots.extend(self.follow.grid.reach(reach));
        self.list(slots, Some((start, Some(At { place: pts, media }))));
    }

    pub(crate) fn reach(&mut self, at: Timestamp) {
        let slots = self.follow.grid.reach(at);
        self.list(slots, None);
    }

    pub(crate) fn end(&mut self, at: Timestamp) {
        let slots = self.follow.grid.end(at);
        self.list(slots, None);
    }

    pub(crate) fn stop(&mut self, at: Timestamp) {
        let slots = self.follow.grid.stop(at);
        self.list(slots, None);
    }

    pub(crate) fn break_continuity(&mut self) {
        let done = self.follow.break_continuity(&self.weak);
        assert!(done.is_none(), "only a retired rendition stops here");
    }

    pub(crate) fn finish(&mut self, reach: Option<Timestamp>, end: Option<Timestamp>) {
        assert!(self.follow.finish(&self.weak, reach, end).is_ready());
        self.rendition.live.end();
    }

    pub(crate) fn playlist(&self, query: Option<&[u8]>, out: &mut Vec<u8>) {
        let query = query.map(|it| std::str::from_utf8(it).expect("the script gives UTF-8"));
        if let Some(text) = self
            .rendition
            .media_playlist(query)
            .expect("it didn't fail")
        {
            put_all(text.as_bytes(), out);
        }
        out.push(0);
    }

    pub(crate) fn timeline(&self, out: &mut Vec<u8>) {
        let it = self
            .rendition
            .representation()
            .expect("it didn't fail")
            .expect("it has an init segment");
        for (start, duration) in it.segments {
            put(start.into(), out);
            put(duration.into(), out);
        }
        put(it.depth.as_nanos(), out);
        out.push(it.ended.into());
    }

    pub(crate) fn segment(&self, segment: u64, out: &mut Vec<u8>) {
        if let Some(row) = self.rendition.live.row(&self.rendition.tag, segment) {
            row.groups
                .prefix(usize::MAX)
                .iter()
                .for_each(|&it| put(it.into(), out));
            put_option(row.content.map(|it| it.as_nanos()), out);
        }
        out.push(0);
    }

    pub(crate) fn segment_at(&self, millis: u64, out: &mut Vec<u8>) {
        put_option(
            self.rendition
                .live
                .segment_number_at(&self.rendition.tag, millis)
                .map(Into::into),
            out,
        );
    }

    pub(crate) fn open(&mut self) {
        self.cursor = Some(Reader::open(&self.rendition.live));
    }

    pub(crate) fn read(&mut self, is_served: bool, out: &mut Vec<u8>) {
        if let Some(cursor) = &mut self.cursor {
            cursor.read(&self.rendition.live, is_served, out);
        }
    }
}
