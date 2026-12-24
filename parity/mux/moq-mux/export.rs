//! Below `container/fmp4/export.rs`, so that it can drive one track of an `Export` without a subscription.

use std::collections::VecDeque;
use std::time::Duration;

use super::{
    Batch, Buffer, Clock, Fmp4Track, Phase, Rendition, declared, emit_fragment, should_flush,
};
use crate::container::fmp4::muxer::open::{audio, video};
use crate::writer::{Given, Kind, Piece, frame, number};

pub(crate) struct Export {
    track: Fmp4Track,
    depth: Option<u8>,
    cap: Option<Duration>,
    sequence: u32,
    all: Vec<Piece>,
}

impl Export {
    pub(crate) fn new(
        kind: Kind,
        has_cadence: bool,
        cap: Option<u64>,
        sequence: u32,
    ) -> Result<Export, u8> {
        moq_net::Timescale::new(kind.scale).map_err(|_| 9)?;
        let track = Fmp4Track {
            phase: Phase::Stopped,
            config: if kind.is_video {
                Rendition::Video(video(kind), None)
            } else {
                Rendition::Audio(audio(kind))
            },
            declaration: None,
            pending: VecDeque::new(),
            closing: false,
            clock: Clock::default(),
            declared_group: None,
            buffer: Buffer::Empty,
            is_video: kind.is_video,
            opus: !kind.is_video && kind.is_opus,
            default_frame: has_cadence.then(|| Duration::from_nanos(kind.cadence)),
            recent: [None; 2],
            latest: None,
            decode_end: None,
            held: 0,
            track_id: 1,
            timescale: kind.scale,
        };
        Ok(Export {
            track,
            depth: kind.depth,
            cap: cap.map(Duration::from_nanos),
            sequence,
            all: Vec::new(),
        })
    }

    fn emit(&mut self, batch: Batch, successor: Option<&super::Frame>) -> Result<(), u8> {
        let cut = emit_fragment(
            "track",
            &mut self.track,
            &mut self.sequence,
            batch,
            successor,
        );
        let fragment = cut.map_err(number)?.fragment;
        self.all.push(Piece {
            bytes: fragment.data.to_vec(),
            duration: fragment.duration.as_nanos(),
            is_independent: fragment.independent,
        });
        Ok(())
    }

    fn take(&mut self) -> Result<(), u8> {
        while let Some(frame) = self.track.pending.pop_front() {
            if self.cap == Some(Duration::ZERO) {
                if let Some(batch) = self.track.buffer.take() {
                    self.emit(batch, Some(&frame))?;
                }
                if self.track.is_video && frame.duration.is_none() {
                    self.track.buffer.push(frame);
                } else {
                    let batch = Batch {
                        independent: frame.keyframe,
                        frames: vec![frame],
                    };
                    self.emit(batch, None)?;
                }
                continue;
            }
            if should_flush(&self.track.buffer, &frame, self.cap) {
                let batch = self.track.buffer.take().expect("a run");
                self.emit(batch, Some(&frame))?;
            }
            self.track.buffer.push(frame);
        }
        Ok(())
    }

    /// The steps of `Export::poll_next_chunk` for one frame.
    pub(crate) fn push(&mut self, it: &Given) -> Result<(), u8> {
        let frame = frame(it)?;
        let track = &mut self.track;
        let scale = track.timescale;
        if track.is_video {
            let observed = track.observe("track", frame.timestamp, frame.keyframe);
            observed.map_err(number)?;
        }
        if track.is_video && frame.keyframe {
            let released = track.clock.release(true, scale, &mut track.pending);
            released.map_err(number)?;
            track.clock.start(self.depth.map(usize::from));
            if let (Some(clock), Some(end)) = (&mut track.clock.declared, track.decode_end) {
                let shift = track.clock.shift.unwrap_or_default();
                clock.floor(declared::Floor::At(i128::from(end) - shift));
            }
        }
        let pushed = track.clock.push(frame, scale, &mut track.pending);
        pushed.map_err(number)?;
        self.take()
    }

    pub(crate) fn finish(mut self) -> Result<Vec<Piece>, u8> {
        let track = &mut self.track;
        let released = track
            .clock
            .release(true, track.timescale, &mut track.pending);
        released.map_err(number)?;
        self.take()?;
        if let Some(batch) = self.track.buffer.take() {
            self.emit(batch, None)?;
        }
        Ok(self.all)
    }
}
