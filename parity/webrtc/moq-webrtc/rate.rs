//! What `cases.rt` calls of the credit for payload.

use std::io;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use kio::clock::{Deadlines, Entered, Manual};
use moq_net::bandwidth::Cap;
use str0m::format::Codec;

use super::*;
use crate::ice::{Link, Pin};

fn at(nanos: u64) -> Instant {
    Instant::ZERO.saturating_add(Duration::from_nanos(nanos))
}

fn cap(it: Option<(u64, u64)>) -> Option<Cap> {
    it.map(|(bps, burst)| Cap::new(Rate::from_bps(bps)).with_burst(Duration::from_nanos(burst)))
}

pub(crate) fn steer(bps: u64) -> u64 {
    super::super::steer(Cap::new(Rate::from_bps(bps))).as_bps()
}

pub(crate) fn payload_size(payload: &[u8], padded: bool, resend: bool) -> Option<u64> {
    super::payload_size(payload, padded, resend).ok()
}

pub(crate) struct History {
    meter: Meter,
    inner: super::super::History,
    rtc: Rtc,
    /// Opus, VP8 and its repairs.
    types: [str0m::media::Pt; 3],
}

impl History {
    pub(crate) fn new(limit: Option<(u64, u64)>, now: u64) -> Self {
        let mut rtc = crate::session::rtc_with_codecs(&[Codec::Vp8, Codec::Opus]);
        let mid = "video".into();
        rtc.direct_api()
            .declare_media(mid, str0m::media::MediaKind::Video);
        for ssrc in [1_u32, 11] {
            rtc.direct_api()
                .expect_stream_rx(ssrc.into(), Some((ssrc + 1).into()), mid, None);
        }
        let of = |codec| {
            let mut params = rtc.codec_config().params().iter();
            params.find(|it| it.spec().codec == codec).expect("a codec")
        };
        let vp8 = of(Codec::Vp8);
        let types = [
            of(Codec::Opus).pt(),
            vp8.pt(),
            vp8.resend().expect("repairs"),
        ];
        Self {
            meter: Meter::new(cap(limit), at(now)),
            inner: Default::default(),
            rtc,
            types,
        }
    }

    pub(crate) fn set(&mut self, limit: Option<(u64, u64)>, now: u64) {
        self.meter.set(cap(limit), at(now));
    }

    pub(crate) fn charge(
        &mut self,
        kind: u8,
        ssrc: u32,
        seq: u16,
        timestamp: u32,
        data: &[u8],
        now: u64,
    ) -> bool {
        let header = str0m::rtp::RtpHeader {
            payload_type: self.types[usize::from(kind)],
            ssrc: ssrc.into(),
            sequence_number: seq,
            timestamp,
            ..Default::default()
        };
        self.inner
            .charge(&mut self.meter, &mut self.rtc, &header, data, at(now))
            .is_ok()
    }
}

/// A socket that does as it is told, and keeps what it was given.
#[derive(Default)]
struct Told {
    how: Mutex<u8>,
    got: Mutex<Option<Vec<u8>>>,
}

fn told(how: u8) -> Poll<io::Result<()>> {
    match how {
        0..=5 => Poll::Ready(Ok(())),
        6 => Poll::Ready(Err(io::ErrorKind::Other.into())),
        _ => Poll::Pending,
    }
}

impl crate::ice::Transmit for Told {
    fn poll_send(
        &self,
        _: &kio::Waiter,
        transmit: &kuic_sock::udp::Transmit<'_>,
    ) -> Poll<io::Result<()>> {
        *self.got.lock().unwrap() = Some(transmit.contents.to_vec());
        told(*self.how.lock().unwrap())
    }

    fn pin(&self, _: SocketAddr) -> Pin {
        Box::new(())
    }
}

pub(crate) struct Egress {
    inner: super::Egress,
    limit: Limit,
    told: Arc<Told>,
    sender: Sender,
    clock: Deadlines,
    _entered: Entered,
}

impl Egress {
    pub(crate) fn new(limit: Option<(u64, u64)>, now: u64) -> Self {
        let limit = Limit::new(cap(limit));
        let told = Arc::new(Told::default());
        let clock = Deadlines::with_wall(at(now), Manual::WALL_START);
        Self {
            inner: super::Egress::new(limit.clone(), at(now)),
            limit,
            sender: Sender::new(Link::Shared(told.clone()), None),
            told,
            _entered: clock.enter(),
            clock,
        }
    }

    /// The port gets a limit with its time, so this one takes it at once.
    pub(crate) fn set_cap(&mut self, limit: Option<(u64, u64)>, now: u64) {
        self.limit.set(cap(limit));
        self.inner.update_limit(at(now));
    }

    pub(crate) fn admit(&mut self, line: u8, start: bool, bytes: u64, now: u64) -> bool {
        let mid = Mid::from(&*line.to_string());
        self.inner.admit(mid, start, bytes as usize, at(now))
    }

    pub(crate) fn offer_audio(&mut self, bytes: u64, expires: u64, now: u64) -> bool {
        // `session.rs` only takes a frame while the lane is idle.
        if !self.inner.audio_idle() {
            return false;
        }
        let request = WriteRequest {
            mid: "audio".into(),
            group: Group::Audio {
                expires: at(expires),
            },
            pt: 111.into(),
            time: str0m::media::MediaTime::from_millis(0),
            payload: vec![1; bytes as usize].into(),
            charge: (Bill::default(), bytes),
        };
        self.inner.offer_audio(request, at(now));
        true
    }

    pub(crate) fn take_ready_audio(&mut self, now: u64) -> bool {
        self.inner.take_ready_audio(at(now)).is_some()
    }

    /// As `transmit` does with what str0m gives.
    pub(crate) fn push(&mut self, is_audio: bool, tag: u8, bytes: u64) -> bool {
        let queue = if is_audio {
            let AudioLane::Queued { packets, .. } = &mut self.inner.audio else {
                return false;
            };
            packets
        } else {
            &mut self.inner.video
        };
        queue.push_back(Packet {
            data: vec![tag],
            dst: ([1, 1, 1, 1], 1).into(),
            ip: None,
            bytes,
            charge: None,
        });
        true
    }

    pub(crate) fn packetized(&mut self, is_audio: bool, bill: u64) {
        let group = if is_audio {
            Group::Audio { expires: at(0) }
        } else {
            Group::Video { start: true }
        };
        self.inner.packetized(group, Some((Bill::default(), bill)));
    }

    pub(crate) fn repair(&mut self, bytes: u64, now: u64, how: u8) -> bool {
        let how = if how < 2 { 0 } else { how + 4 };
        self.inner.repair(bytes, at(now), || told(how))
    }

    fn head(&self) -> Option<&Packet> {
        match &self.inner.audio {
            AudioLane::Idle => self.inner.video.front(),
            AudioLane::Waiting(_) => None,
            AudioLane::Queued { packets, .. } => packets.front(),
        }
    }

    fn front(&self) -> u64 {
        self.head().map_or(0, |it| u64::from(it.data[0]) + 1)
    }

    pub(crate) fn flush(&mut self, now: u64, how: u8) -> (u64, u64) {
        // It would wait for a new limit.
        if !self.inner.pending() {
            return (0, 0);
        }
        self.clock.advance(at(now));
        *self.told.how.lock().unwrap() = how;
        let bill = self.head().and_then(|it| it.charge.as_ref().map(|it| it.1));
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        let done = {
            let flush = std::pin::pin!(self.inner.flush(&self.sender));
            flush.poll(&mut cx).is_ready()
        };
        let Some(sent) = self.told.got.lock().unwrap().take() else {
            return (0, 0);
        };
        assert_eq!(done, how != 7);
        let sent = u64::from(sent[0]) + 1;
        (
            sent,
            if how < 6 {
                bill.map_or(0, |it| it + 1)
            } else {
                0
            },
        )
    }

    pub(crate) fn state(&self) -> (bool, bool, u64) {
        (!self.inner.audio_idle(), self.inner.pending(), self.front())
    }
}
