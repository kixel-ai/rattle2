//! `kuic`'s own streams by the names that `rattle/kuic_streams/src/edge.rt` has for the port.
//!
//! It is a part of `kuic`'s `connection`, whose code around the streams it repeats, as named below.

use std::{
    collections::{BTreeMap, VecDeque},
    num::NonZeroU64,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    task::{Poll, Waker},
    time::Duration,
};

use bytes::Bytes;
use rustc_hash::FxHashMap;

use super::{
    datagram::DatagramState,
    spaces::{Retransmits, ThinRetransmits},
    streams::{Streams, StreamsState, recv, send},
};
use crate::{
    Dir, Rate, Side, StreamId, TransportError, connection,
    frame::{self, Frame, OutgoingDatagram},
    transport_parameters::TransportParameters,
    varint,
};

const HEADER: usize = 3;
const MOST_STREAMS: u64 = 1 << 60;

thread_local! {
    /// Each answer of a script, while someone wants them.
    pub static LOG: std::cell::RefCell<Option<Vec<u64>>> = const { std::cell::RefCell::new(None) };
}

pub fn log(word: u64) {
    LOG.with_borrow_mut(|log| {
        if let Some(log) = log {
            log.push(word);
        }
    });
}

/// Whether the send window counts the port's slabs, without which the two write different amounts once it is full. A benchmark
/// that never fills it can do without, so that `kuic` isn't charged for the count.
pub static COUNTS_SLABS: AtomicBool = AtomicBool::new(true);

pub(super) fn counts_slabs() -> bool {
    COUNTS_SLABS.load(Ordering::Relaxed)
}

#[derive(Copy, Clone, Eq, PartialEq)]
pub struct VarInt(u64);

impl VarInt {
    pub fn new(number: u64) -> Option<Self> {
        (number < 1 << 62).then_some(Self(number))
    }

    pub fn from_u32(number: u32) -> Self {
        Self(number.into())
    }

    pub fn get(self) -> u64 {
        self.0
    }

    fn inner(self) -> varint::VarInt {
        varint::VarInt::from_u64(self.0).unwrap()
    }

    fn id(self) -> StreamId {
        StreamId::from(self.inner())
    }
}

fn outer(number: varint::VarInt) -> VarInt {
    VarInt(number.into_inner())
}

#[derive(Copy, Clone)]
pub struct Config {
    pub is_server: bool,
    pub max_bi: VarInt,
    pub max_uni: VarInt,
    pub receive_window: VarInt,
    pub stream_receive_window: VarInt,
    pub first_bi_window: VarInt,
    pub send_window: u64,
    pub receive_rate: Option<u64>,
    pub send_fairness: bool,
    pub resets_at: bool,
    pub datagram_receive_buffer: Option<usize>,
    pub datagram_send_buffer: usize,
    pub packet_size: usize,
}

#[derive(Copy, Clone)]
pub struct Limits {
    pub max_bi: Option<VarInt>,
    pub max_uni: Option<VarInt>,
    pub receive_window: Option<VarInt>,
    pub stream_receive_window: Option<u64>,
    pub send_window: Option<u64>,
    pub receive_rate: Option<u64>,
}

pub struct Refused {
    pub code: VarInt,
    pub frame: Option<VarInt>,
    pub reason: String,
}

impl From<TransportError> for Refused {
    fn from(error: TransportError) -> Self {
        Self {
            code: VarInt(u64::from(error.code)),
            frame: error.frame.map(|ty| VarInt(ty.number())),
            reason: error.reason,
        }
    }
}

#[derive(Copy, Clone)]
pub enum Fail {
    ConnectionLost,
    Closed,
    Stopped(VarInt),
    Reset(VarInt),
    Truncated(VarInt),
    Evicted,
    TooLarge,
    Unsupported,
    /// Its groups are handles, which closing one takes.
    #[allow(dead_code)]
    NoGroup,
}

impl From<send::Error> for Fail {
    fn from(error: send::Error) -> Self {
        match error {
            send::Error::Stopped(code) => Self::Stopped(outer(code)),
            send::Error::Closed => Self::Closed,
            send::Error::ConnectionLost => Self::ConnectionLost,
        }
    }
}

impl From<recv::Error> for Fail {
    fn from(error: recv::Error) -> Self {
        match error {
            recv::Error::Reset(code) => Self::Reset(outer(code)),
            recv::Error::Truncated(code) => Self::Truncated(outer(code)),
            recv::Error::Evicted => Self::Evicted,
            recv::Error::TooLarge => Self::TooLarge,
            recv::Error::Closed => Self::Closed,
            recv::Error::ConnectionLost => Self::ConnectionLost,
        }
    }
}

#[derive(Copy, Clone)]
pub enum End {
    Finished,
    Stopped(VarInt),
    Reset(VarInt),
}

#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub enum Wake {
    Read(u64),
    Write(u64),
    End(u64),
    Acked(u64),
    Accept(bool),
    Open(bool),
    Datagram,
    Transmit,
    Ended,
    Closed,
}

#[derive(Copy, Clone)]
pub struct Lease {
    pub len: usize,
    pub fin: bool,
}

#[derive(Copy, Clone)]
pub struct Progress {
    pub offset: u64,
    pub acked: u64,
    pub sent: u64,
}

#[derive(Copy, Clone)]
pub struct Report {
    pub id: u64,
    pub offset: u64,
    pub unsent: u64,
    pub unacked: u64,
}

pub struct Packet {
    pub number: u64,
    pub bytes: Vec<u8>,
}

#[derive(Copy, Clone)]
pub struct Stats {
    pub receive_window: u64,
    pub stream_receive_window: u64,
    pub available: u64,
    pub peak: u64,
    pub held: u64,
    pub evicted: u64,
    pub held_by_readers: u64,
    pub held_by_evicted: u64,
    pub stalls: u64,
    pub stalled: u64,
    pub datagrams: usize,
    pub is_window_full: bool,
    pub grant_deadline: Option<u64>,
    pub rate_deadline: Option<u64>,
}

struct Sent {
    frames: frame::StreamMetaVec,
    control: ThinRetransmits,
    is_copy: bool,
}

type Woken = Arc<Mutex<VecDeque<Wake>>>;

/// Notes who is woken.
struct Waiting {
    wake: Wake,
    woken: Woken,
}

impl std::task::Wake for Waiting {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.woken.lock().unwrap().push_back(self.wake);
    }
}

type Reports = Arc<Mutex<BTreeMap<u64, Report>>>;

pub struct Endpoint {
    config: Config,
    state: StreamsState,
    pending: Retransmits,
    arrived: DatagramState,
    peer_datagram: Option<u64>,
    sent: BTreeMap<u64, Sent>,
    next: u64,
    is_window_full: bool,
    woken: Woken,
    waiters: FxHashMap<Wake, kio::Waiter>,
    /// What readers have at hand, with a copy in one piece.
    /// Each with its bytes in one piece, if `kuic` has them in more.
    leases: FxHashMap<u64, (recv::Lease, Vec<u8>)>,
    groups: FxHashMap<u64, send::Group>,
    opened: u64,
    /// The latest of each stream.
    reports: Reports,
}

fn instant(now: u64) -> kio::clock::Instant {
    kio::clock::Instant::ZERO
        .checked_add(Duration::from_nanos(now))
        .unwrap()
}

fn nanos(duration: Duration) -> u64 {
    u64::try_from(duration.as_nanos()).unwrap()
}

fn time(at: Option<kio::clock::Instant>) -> Option<u64> {
    at.map(|at| nanos(at.duration_since(kio::clock::Instant::ZERO)))
}

fn dir(uni: bool) -> Dir {
    if uni { Dir::Uni } else { Dir::Bi }
}

fn rate(bytes: u64) -> Rate {
    NonZeroU64::new(bytes).map_or(Rate::Unlimited, Rate::BytesPerSecond)
}

fn ready<T>(poll: Poll<T>) -> Option<T> {
    match poll {
        Poll::Ready(it) => Some(it),
        Poll::Pending => None,
    }
}

fn ids(keep: &[VarInt]) -> rustc_hash::FxHashSet<StreamId> {
    keep.iter().map(|id| id.id()).collect()
}

impl Endpoint {
    pub fn new(config: Config) -> Option<Self> {
        if config.max_bi.0 > MOST_STREAMS || config.max_uni.0 > MOST_STREAMS {
            return None;
        }
        let side = if config.is_server {
            Side::Server
        } else {
            Side::Client
        };
        let mut state = StreamsState::new(
            side,
            config.max_uni.inner(),
            config.max_bi.inner(),
            config.send_window,
            config.receive_window.inner(),
            config.stream_receive_window.inner(),
        );
        state.set_initial_bidi_window(config.first_bi_window.inner());
        let mut pending = Retransmits::default();
        if let Some(bytes) = config.receive_rate {
            pending.max_data |= state.set_receive_rate(rate(bytes));
        }
        Some(Self {
            config,
            state,
            pending,
            arrived: DatagramState::default(),
            peer_datagram: None,
            sent: BTreeMap::new(),
            next: 0,
            is_window_full: false,
            woken: Woken::default(),
            waiters: Default::default(),
            leases: Default::default(),
            groups: Default::default(),
            opened: 0,
            reports: Reports::default(),
        })
    }

    /// As `TransportParameters::new` has them.
    pub fn start(&mut self, peer: Config) {
        self.peer_datagram = peer
            .datagram_receive_buffer
            .map(|most| most.min(u16::MAX.into()) as u64);
        self.state.set_params(&TransportParameters {
            initial_max_streams_bidi: peer.max_bi.inner(),
            initial_max_streams_uni: peer.max_uni.inner(),
            initial_max_data: peer.receive_window.inner(),
            initial_max_stream_data_bidi_local: peer.first_bi_window.inner(),
            initial_max_stream_data_bidi_remote: peer.first_bi_window.inner(),
            initial_max_stream_data_uni: peer.stream_receive_window.inner(),
            reset_stream_at: peer.resets_at,
            ..TransportParameters::default()
        });
    }

    pub fn can_send(&self, size: usize) -> bool {
        !self.pending.is_empty(&self.state)
            || self.state.can_send_frames(size)
            || self.state.owes_streams_blocked()
    }

    pub fn next_datagram(&mut self) -> Option<usize> {
        self.state.next_datagram()
    }

    /// As `Connection::transmit` and `populate_packet`.
    pub fn transmit(&mut self, size: usize, now: u64) -> Option<Packet> {
        let now = instant(now);
        let closed = self.is_lost();
        self.is_window_full = self.state.prepare_transmit(now, closed);
        self.state.observe_credit(now, closed);
        let mut bytes = self.header();
        let end = size.saturating_add(HEADER);
        let mut control = ThinRetransmits::default();
        self.state.write_control_frames(
            &mut bytes,
            &mut self.pending,
            &mut control,
            &mut Default::default(),
            end,
        );
        let mut frames = frame::StreamMetaVec::default();
        self.state.write_frames(
            &mut bytes,
            HEADER..end,
            self.config.send_fairness,
            &mut frames,
        );
        if bytes.len() == HEADER {
            let waiter = self.waiter(Wake::Transmit);
            self.state.waits.register_transmit(&waiter);
            return None;
        }
        Some(self.number(
            bytes,
            Sent {
                frames,
                control,
                is_copy: false,
            },
        ))
    }

    /// As `BandwidthProbe::write`.
    pub fn duplicate(&mut self, number: u64, size: usize) -> Option<Packet> {
        let mut bytes = self.header();
        let mut frames = frame::StreamMetaVec::default();
        let packet = self.sent.get(&number)?;
        if !packet
            .frames
            .iter()
            .any(|frame| self.state.can_duplicate(frame))
        {
            return None;
        }
        let end = size.saturating_add(HEADER);
        self.state
            .write_duplicates(&mut bytes, end, &packet.frames, &mut frames);
        if frames.is_empty() {
            return None;
        }
        Some(self.number(
            bytes,
            Sent {
                frames,
                control: ThinRetransmits::default(),
                is_copy: true,
            },
        ))
    }

    fn header(&self) -> Vec<u8> {
        vec![64, (self.next / 256) as u8, self.next as u8]
    }

    fn number(&mut self, bytes: Vec<u8>, sent: Sent) -> Packet {
        let number = self.next;
        self.next += 1;
        self.sent.insert(number, sent);
        Packet { number, bytes }
    }

    /// As `process_payload`.
    pub fn receive(&mut self, bytes: &[u8], now: u64) -> Result<(), Refused> {
        let now = instant(now);
        self.pending.max_data |= self.state.grant_receive_rate(now);
        let payload = Bytes::copy_from_slice(bytes.get(HEADER..).unwrap_or_default());
        let mut frames = frame::Iter::new(payload, false)?;
        while let Some((result, size)) = frames.next_with_size() {
            let frame = result.map_err(TransportError::from)?;
            self.frame(frame, size)?;
        }
        self.state.queue_max_stream_id(&mut self.pending);
        self.state.observe_credit(now, false);
        Ok(())
    }

    fn frame(&mut self, frame: Frame, size: usize) -> Result<(), TransportError> {
        match frame {
            Frame::Stream(frame) => {
                self.pending.max_data |= self.state.received(frame, &mut self.pending)?;
            }
            Frame::MaxData(max) => self.state.received_max_data(max),
            Frame::MaxStreamData { id, offset } => {
                self.state
                    .received_max_stream_data(id, offset, &mut self.pending)?;
            }
            Frame::MaxStreams { dir, count } => self.state.received_max_streams(dir, count)?,
            Frame::ResetStream(frame) => {
                if frame.reliable_size.is_some() && !self.config.resets_at {
                    let mut error =
                        TransportError::FRAME_ENCODING_ERROR("unsupported RESET_STREAM_AT");
                    error.frame = Some(frame::FrameType::RESET_STREAM_AT);
                    return Err(error);
                }
                self.pending.max_data |= self.state.received_reset(frame, &mut self.pending)?;
            }
            Frame::StopSending(frame::StopSending { id, error_code }) => {
                if let Some(reliable) =
                    self.state
                        .received_stop_sending(id, error_code, &mut self.pending)?
                {
                    self.pending.reset_stream.insert(id, reliable);
                }
            }
            Frame::StreamDataBlocked { id, .. } => {
                let side = if self.config.is_server {
                    Side::Server
                } else {
                    Side::Client
                };
                if id.initiator() == side && id.dir() == Dir::Uni {
                    return Err(TransportError::STREAM_STATE_ERROR(
                        "STREAM_DATA_BLOCKED on send-only stream",
                    ));
                }
            }
            Frame::StreamsBlocked { limit, .. } => {
                if limit > MOST_STREAMS {
                    return Err(TransportError::FRAME_ENCODING_ERROR(
                        "unrepresentable stream limit",
                    ));
                }
            }
            Frame::Datagram(datagram) => {
                let Some(window) = self.config.datagram_receive_buffer else {
                    return Err(TransportError::PROTOCOL_VIOLATION(
                        "unexpected DATAGRAM frame",
                    ));
                };
                if size > window.min(u16::MAX.into()) {
                    return Err(TransportError::PROTOCOL_VIOLATION("oversized datagram"));
                }
                if self.state.admit_datagram(datagram.data.len())
                    && self.arrived.received(&datagram.data, window)
                {
                    self.state.waits.wake_datagram();
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// As `on_packet_acked`.
    pub fn acked(&mut self, number: u64) {
        let Some(packet) = self.sent.remove(&number) else {
            return;
        };
        if let Some(control) = packet.control.get() {
            for (&id, &reliable) in &control.reset_stream {
                self.state.reset_acked(id, reliable, &mut self.pending);
            }
            for frame in &control.stop_sending {
                self.state.stop_sending_acked(frame.id);
            }
        }
        for frame in packet.frames {
            let id = frame.id;
            if let Some(reliable) = self.state.received_ack_of(frame, &mut self.pending) {
                self.pending.reset_stream.insert(id, reliable);
            }
        }
    }

    pub fn end_acks(&mut self) {
        self.state.end_ack_batch();
        self.state.queue_max_stream_id(&mut self.pending);
    }

    /// As `requeue_sent` and `detect_lost_packets`.
    pub fn lost(&mut self, number: u64) {
        let Some(packet) = self.sent.remove(&number) else {
            return;
        };
        if !packet.is_copy {
            for frame in packet.frames {
                self.state.retransmit(frame);
            }
        }
        self.pending.requeue(packet.control, &self.state);
    }

    /// As `maybe_queue_probe`.
    pub fn probe(&mut self, number: u64) -> bool {
        let Some(packet) = self.sent.get_mut(&number) else {
            return false;
        };
        let control = self
            .pending
            .requeue(std::mem::take(&mut packet.control), &self.state);
        let mut again = false;
        for frame in packet.frames.iter() {
            again |= self.state.retransmit(frame.clone());
        }
        control || again
    }

    pub fn handle_timeout(&mut self, now: u64) {
        let now = instant(now);
        let closed = self.is_lost();
        self.pending.max_data |= self.state.grant_receive_rate(now);
        self.state.settle_grants(now, closed);
        self.state.observe_credit(now, closed);
    }

    /// As `close_common` and `lose`.
    pub fn lose(&mut self, now: u64) {
        if !self.is_lost() {
            self.state.observations = None;
            self.state.waits.lose(connection::Error::TimedOut);
        }
        self.state.observe_credit(instant(now), true);
    }

    pub fn is_lost(&self) -> bool {
        self.state.waits.lost().is_some()
    }

    /// As `Datagrams::drop_oversized`.
    pub fn set_packet_size(&mut self, size: usize) -> bool {
        self.config.packet_size = size;
        match self.max_datagram_size() {
            Some(most) => self.state.drop_oversized_datagrams(most),
            None => false,
        }
    }

    /// The one who waits for this, whoever asks.
    fn waiter(&mut self, wake: Wake) -> kio::Waiter {
        let woken = &self.woken;
        self.waiters
            .entry(wake)
            .or_insert_with(|| {
                kio::Waiter::new(Waker::from(Arc::new(Waiting {
                    wake,
                    woken: woken.clone(),
                })))
            })
            .clone()
    }

    pub fn next_wake(&mut self) -> Option<Wake> {
        self.woken.lock().unwrap().pop_front()
    }

    /// As `Connection::set_limits`.
    pub fn set_limits(&mut self, limits: Limits) {
        if let Some(bytes) = limits.receive_rate {
            self.pending.max_data |= self.state.set_receive_rate(rate(bytes));
        }
        if let Some(window) = limits.receive_window {
            self.pending.max_data |= self.state.set_receive_window(window.inner());
        }
        if let Some(window) = limits.stream_receive_window {
            self.state.set_stream_receive_window(window);
        }
        if let Some(window) = limits.send_window {
            self.state.set_send_window(window);
        }
        for (dir, max) in [(Dir::Bi, limits.max_bi), (Dir::Uni, limits.max_uni)] {
            if let Some(max) = max {
                self.state
                    .set_max_concurrent(dir, VarInt(max.0.min(MOST_STREAMS)).inner());
                self.state.queue_max_stream_id(&mut self.pending);
            }
        }
        self.state.waits.wake_transmit();
    }

    pub fn resets_at(&self) -> bool {
        self.state.peer_reset_stream_at()
    }

    pub fn stats(&self) -> Stats {
        let credit = self.state.credit_stats();
        let sent = self.state.send_credit_stats();
        Stats {
            receive_window: self.state.receive_window(),
            stream_receive_window: self.state.peak_stream_receive_window(),
            available: credit.available,
            peak: credit.peak_spent,
            held: credit.leased,
            evicted: credit.evicted,
            held_by_readers: nanos(credit.held.readers),
            held_by_evicted: nanos(credit.held.evicted),
            stalls: sent.stalls,
            stalled: nanos(sent.stalled),
            datagrams: self.state.datagram_bytes(),
            is_window_full: self.is_window_full,
            grant_deadline: time(self.state.grant_deadline()),
            rate_deadline: time(self.state.receive_rate_deadline()),
        }
    }

    fn streams(&mut self) -> Streams<'_> {
        Streams {
            closed: self.is_lost(),
            state: &mut self.state,
            pending: &mut self.pending,
        }
    }

    fn send_stream(&mut self, id: VarInt) -> send::Stream<'_> {
        send::Stream {
            id: id.id(),
            closed: self.is_lost(),
            state: &mut self.state,
            pending: &mut self.pending,
        }
    }

    fn recv_stream(&mut self, id: VarInt) -> recv::Stream<'_> {
        recv::Stream {
            id: id.id(),
            state: &mut self.state,
            pending: &mut self.pending,
        }
    }

    /// As `quiesce_poll`, but in the order of the IDs.
    pub fn quiesce(&mut self, code: VarInt, keep: &[VarInt]) -> Result<bool, Fail> {
        if self.is_lost() {
            return Err(Fail::ConnectionLost);
        }
        let code = code.inner();
        self.state.begin_quiesce(code);
        let keep = ids(keep);
        let mut sending = self.state.sending(&keep);
        sending.sort();
        let mut unacked = false;
        for &id in &sending {
            unacked |= self.state.stop_for_writer(id, code);
        }
        let ended = self.waiter(Wake::Ended);
        if unacked {
            self.state.waits.register_ended(&ended);
            return Ok(false);
        }
        self.reset_quiesced(sending.iter().map(|&id| (id, code)).collect());
        if !self.ask_to_stop(code, &keep) && sending.is_empty() {
            return Ok(true);
        }
        self.state.waits.register_ended(&ended);
        for uni in [true, false] {
            let accept = self.waiter(Wake::Accept(uni));
            self.state.waits.register_accept(dir(uni), &accept);
        }
        Ok(false)
    }

    /// `kuic` asks in the order of a hash map.
    fn ask_to_stop(
        &mut self,
        code: varint::VarInt,
        keep: &rustc_hash::FxHashSet<StreamId>,
    ) -> bool {
        let before = self.pending.stop_sending.len();
        let open = self.state.quiesce(&mut self.pending, code, keep);
        self.pending.stop_sending[before..].sort_by_key(|frame| frame.id);
        open
    }

    /// As `quiesce_abandon`, but in the order of the IDs.
    pub fn abandon_quiesce(&mut self, code: VarInt, keep: &[VarInt]) {
        let code = code.inner();
        self.state.begin_quiesce(code);
        let mut quiesced = self.state.quiesced();
        quiesced.sort_by_key(|&(id, _)| id);
        self.reset_quiesced(quiesced);
        self.ask_to_stop(code, &ids(keep));
    }

    /// As `Connection::reset_quiesced`.
    fn reset_quiesced(&mut self, streams: Vec<(StreamId, varint::VarInt)>) {
        for (id, code) in streams {
            if !self.state.resettable(id) {
                continue;
            }
            let mut stream = self.send_stream(outer(id.into()));
            let written = stream.offset();
            stream
                .reset_at(written, code)
                .expect("a stream still sending resets");
        }
        self.state.release_quiesced_resets(&mut self.pending);
    }

    /// As `Connection::discard_unread`.
    pub fn discard_unread(&mut self) {
        if self.is_lost() {
            self.arrived = DatagramState::default();
            self.state.discard_unread(&mut self.pending);
        }
    }

    pub fn open(
        &mut self,
        uni: bool,
        group: Option<u64>,
        priority: i64,
    ) -> Result<Option<VarInt>, Fail> {
        let waiter = self.waiter(Wake::Open(uni));
        let groups = std::mem::take(&mut self.groups);
        let group = group.map(|group| &groups[&group]);
        let options = send::Options { group, priority };
        let opened = self.streams().poll_open(&waiter, dir(uni), options);
        self.groups = groups;
        match opened {
            Poll::Ready(Ok(id)) => Ok(Some(outer(id.into()))),
            Poll::Ready(Err(_)) => Err(Fail::ConnectionLost),
            Poll::Pending => Ok(None),
        }
    }

    pub fn accept(&mut self, uni: bool) -> Result<Option<VarInt>, Fail> {
        let waiter = self.waiter(Wake::Accept(uni));
        match self.streams().poll_accept(&waiter, dir(uni)) {
            Poll::Ready(Ok(id)) => Ok(Some(outer(id.into()))),
            Poll::Ready(Err(_)) => Err(Fail::ConnectionLost),
            Poll::Pending => Ok(None),
        }
    }

    pub fn write(&mut self, id: VarInt, mut bytes: &[u8]) -> Result<Option<usize>, Fail> {
        let waiter = self.waiter(Wake::Write(id.0));
        Ok(ready(self.send_stream(id).poll_write(&waiter, &mut bytes)).transpose()?)
    }

    pub fn finish(&mut self, id: VarInt) -> Result<(), Fail> {
        Ok(self.send_stream(id).finish()?)
    }

    pub fn reset(&mut self, id: VarInt, keep: u64, code: VarInt) -> Result<(), Fail> {
        let mut stream = self.send_stream(id);
        let offset = stream.offset().rewind(keep);
        Ok(stream.reset_at(offset, code.inner())?)
    }

    pub fn ended(&mut self, id: VarInt) -> Result<Option<End>, Fail> {
        let waiter = self.waiter(Wake::End(id.0));
        let end = ready(self.send_stream(id).poll_end(&waiter)).transpose()?;
        Ok(end.map(|end| match end {
            send::End::Finished => End::Finished,
            send::End::Stopped(code) => End::Stopped(outer(code)),
            send::End::Reset(code) => End::Reset(outer(code)),
        }))
    }

    pub fn has_acked(&mut self, id: VarInt, offset: u64) -> Result<bool, Fail> {
        let waiter = self.waiter(Wake::Acked(id.0));
        let mut stream = self.send_stream(id);
        let offset = stream.offset().rewind(offset);
        Ok(ready(stream.poll_acked(&waiter, offset))
            .transpose()?
            .is_some())
    }

    pub fn progress(&self, id: VarInt) -> Progress {
        let (offset, acked, sent) = self.state.progress(id.id());
        Progress {
            offset,
            acked,
            sent,
        }
    }

    pub fn observe_acks(&mut self, id: VarInt, offset: u64) -> Report {
        let reports = self.reports.clone();
        let id = VarInt(id.0);
        let mut stream = self.send_stream(id);
        let before = stream.offset().rewind(offset);
        stream.observe_acks(
            before,
            Box::new(move |unsent, unacked| {
                let report = Report {
                    id: id.0,
                    offset,
                    unsent,
                    unacked,
                };
                reports.lock().unwrap().insert(id.0, report);
            }),
        );
        // It tells how things stand at once.
        self.reports.lock().unwrap().remove(&id.0).unwrap()
    }

    pub fn next_report(&mut self) -> Option<Report> {
        Some(self.reports.lock().unwrap().pop_first()?.1)
    }

    pub fn release(&mut self, id: VarInt) {
        self.send_stream(id).release();
    }

    pub fn set_priority(&mut self, id: VarInt, priority: i64) -> Result<(), Fail> {
        Ok(self.send_stream(id).set_priority(priority)?)
    }

    pub fn open_group(&mut self, priority: i64) -> u64 {
        self.opened += 1;
        let group = send::Groups {
            state: &mut self.state,
        }
        .open(priority);
        self.groups.insert(self.opened, group);
        self.opened
    }

    pub fn close_group(&mut self, group: u64) {
        if let Some(group) = self.groups.remove(&group) {
            send::Groups {
                state: &mut self.state,
            }
            .close(group);
        }
    }

    pub fn set_group_priority(&mut self, group: u64, priority: i64) {
        send::Groups {
            state: &mut self.state,
        }
        .set_priority(&self.groups[&group], priority);
    }

    pub fn set_group(&mut self, id: VarInt, group: Option<u64>) -> Result<(), Fail> {
        let groups = std::mem::take(&mut self.groups);
        let group = group.map(|group| &groups[&group]);
        let result = self.send_stream(id).set_group(group);
        self.groups = groups;
        Ok(result?)
    }

    pub fn lease(&mut self, id: VarInt, want: u64) -> Result<Option<Lease>, Fail> {
        // `kuic` panics if the last one is still out.
        self.restore(id, 0, None);
        let waiter = self.waiter(Wake::Read(id.0));
        let want = usize::try_from(want).unwrap();
        let Some(lease) = ready(self.recv_stream(id).poll_lease(&waiter, want)) else {
            return Ok(None);
        };
        let lease = lease?;
        let result = Lease {
            len: lease.chunks().map(<[u8]>::len).sum(),
            fin: lease.is_fin(),
        };
        let mut bytes = Vec::new();
        if lease.chunks().nth(1).is_some() {
            lease.chunks().for_each(|it| bytes.extend_from_slice(it));
        }
        self.leases.insert(id.0, (lease, bytes));
        Ok(Some(result))
    }

    pub fn leased(&self, id: VarInt) -> &[u8] {
        match self.leases.get(&id.0) {
            Some((lease, bytes)) if bytes.is_empty() => lease.chunks().next().unwrap_or_default(),
            Some((_, bytes)) => bytes,
            None => &[],
        }
    }

    fn hand_back(&mut self, id: VarInt, read: usize, window: Option<u64>) -> Option<recv::Lease> {
        let (mut lease, _) = self.leases.remove(&id.0)?;
        bytes::Buf::advance(&mut lease, read);
        if let Some(window) = window {
            lease.set_window(window);
        }
        Some(lease)
    }

    pub fn restore(&mut self, id: VarInt, read: usize, window: Option<u64>) {
        if let Some(lease) = self.hand_back(id, read, window) {
            self.recv_stream(id).restore(lease);
        }
    }

    pub fn give_back(&mut self, id: VarInt, read: usize, window: Option<u64>) {
        if let Some(lease) = self.hand_back(id, read, window) {
            self.recv_stream(id).release(lease);
        }
    }

    pub fn stop(&mut self, id: VarInt, code: VarInt) -> Result<(), Fail> {
        self.recv_stream(id).stop(code.inner())?;
        // What it had at hand is gone.
        self.leases.remove(&id.0);
        Ok(())
    }

    pub fn received_reset(&mut self, id: VarInt) -> Result<Option<VarInt>, Fail> {
        let waiter = self.waiter(Wake::Read(id.0));
        let code = ready(self.recv_stream(id).poll_received_reset(&waiter)).transpose()?;
        Ok(code.map(outer))
    }

    pub fn set_stream_window(&mut self, id: VarInt, window: u64) -> u64 {
        self.recv_stream(id).set_window(window)
    }

    pub fn set_read_priority(&mut self, id: VarInt, priority: i64) {
        self.recv_stream(id).set_priority(priority);
    }

    pub fn max_datagram_size(&self) -> Option<usize> {
        self.config.datagram_receive_buffer?;
        let path = frame::Datagram::max_payload(self.config.packet_size as u64)?;
        let peer = frame::Datagram::max_payload(self.peer_datagram?)?;
        Some(path.min(peer) as usize)
    }

    /// As `Datagrams::send`.
    pub fn send_datagram(
        &mut self,
        bytes: &[u8],
        group: Option<u64>,
        priority: i64,
    ) -> Result<(), Fail> {
        if self.is_lost() {
            return Err(Fail::ConnectionLost);
        }
        let max = self.max_datagram_size().ok_or(Fail::Unsupported)?;
        let budget = self.config.datagram_send_buffer;
        if bytes.len() > max || OutgoingDatagram::frame_size(bytes.len()) > budget {
            return Err(Fail::TooLarge);
        }
        let group = group.map(|group| &self.groups[&group]);
        let options = send::Options { group, priority };
        self.state
            .queue_datagram(OutgoingDatagram::new(bytes), options, budget);
        Ok(())
    }

    /// As `Datagrams::poll_recv`.
    pub fn receive_datagram(&mut self) -> Result<Option<Vec<u8>>, Fail> {
        if let Some(bytes) = self.arrived.recv() {
            return Ok(Some(bytes.to_vec()));
        }
        if self.is_lost() {
            return Err(Fail::ConnectionLost);
        }
        let waiter = self.waiter(Wake::Datagram);
        self.state.waits.register_datagram(&waiter);
        Ok(None)
    }
}
