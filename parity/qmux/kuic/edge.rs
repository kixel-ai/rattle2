//! `kuic`'s own connection by the names that `rattle/qmux/src/edge.rt` has for the port.

use std::{
    collections::{HashMap, VecDeque},
    num::NonZeroU64,
    sync::{Arc, Mutex},
    task::{Poll, Wake as _, Waker},
    time::Duration,
};

use bytes::Bytes;

use crate::{
    Dir, Side, StreamId, TransportError, TransportErrorCode,
    connection::{
        self, datagram, mux,
        streams::{recv, send},
    },
    varint,
};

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
pub enum Version {
    QMux00,
    QMux01,
    QMux02,
}

#[derive(Copy, Clone)]
pub struct Config {
    pub version: Version,
    pub is_server: bool,
    pub max_streams: VarInt,
    pub receive_window: VarInt,
    pub stream_receive_window: VarInt,
    pub send_window: u64,
    pub ping_interval: Option<u64>,
    pub send_fairness: bool,
    pub idle_timeout: Option<u64>,
    pub max_record_size: VarInt,
    pub max_datagram_frame_size: Option<VarInt>,
    pub datagram_receive_buffer: usize,
    pub datagram_send_buffer: usize,
    pub handshake_timeout: Option<u64>,
    pub rtt_interval: Option<u64>,
    /// `patch.sh` has `kuic` draw 0.
    pub jitter: u64,
}

#[derive(Copy, Clone)]
pub struct Limits {
    pub max_streams: Option<VarInt>,
    pub receive_window: Option<VarInt>,
    pub stream_receive_window: Option<VarInt>,
    pub send_window: Option<u64>,
    pub ping_interval: Option<u64>,
}

impl Limits {
    fn inner(self) -> crate::Limits {
        let some = |number: Option<VarInt>| {
            number.map(|number| NonZeroU64::new(number.0).expect("a limit isn't 0"))
        };
        let mut limits = crate::Limits::default();
        limits.max_streams = some(self.max_streams);
        limits.receive_window = some(self.receive_window);
        limits.stream_receive_window = some(self.stream_receive_window);
        limits.send_window = self
            .send_window
            .map(|window| NonZeroU64::new(window).expect("a limit isn't 0"));
        limits.ping_interval = self.ping_interval.map(Duration::from_nanos);
        limits
    }
}

pub enum Cause {
    Transport {
        code: VarInt,
        frame: Option<VarInt>,
        reason: String,
    },
    ConnectionClosed {
        code: VarInt,
        frame: Option<VarInt>,
        reason: Vec<u8>,
    },
    ApplicationClosed {
        code: VarInt,
        reason: Vec<u8>,
    },
    LocallyClosed {
        code: VarInt,
        reason: Vec<u8>,
    },
    Reset,
    HandshakeTimeout,
    TimedOut,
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
    Stale,
    Transmit,
    Connected,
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
pub struct Stats {
    pub receive_window: u64,
    pub available: u64,
    pub peak: u64,
    pub held: u64,
    pub evicted: u64,
    pub held_by_readers: u64,
    pub held_by_evicted: u64,
    pub stalls: u64,
    pub stalled: u64,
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

pub struct Endpoint {
    conn: mux::Connection,
    woken: Woken,
    waiters: HashMap<Wake, kio::Waiter>,
    /// What readers have at hand, with a copy in one piece.
    leases: HashMap<u64, (recv::Lease, Vec<u8>)>,
    groups: HashMap<u64, send::Group>,
    opened: u64,
}

fn instant(now: u64) -> kio::clock::Instant {
    kio::clock::Instant::ZERO
        .checked_add(Duration::from_nanos(now))
        .unwrap()
}

fn nanos(duration: Duration) -> u64 {
    u64::try_from(duration.as_nanos()).unwrap()
}

fn dir(uni: bool) -> Dir {
    if uni { Dir::Uni } else { Dir::Bi }
}

fn ready<T>(poll: Poll<T>) -> Option<T> {
    match poll {
        Poll::Ready(it) => Some(it),
        Poll::Pending => None,
    }
}

impl Endpoint {
    pub fn new(config: Config, protocols: Option<Vec<String>>, now: u64) -> Option<Self> {
        let side = if config.is_server {
            Side::Server
        } else {
            Side::Client
        };
        let limits = Limits {
            max_streams: Some(config.max_streams),
            receive_window: Some(config.receive_window),
            stream_receive_window: Some(config.stream_receive_window),
            send_window: Some(config.send_window),
            ping_interval: config.ping_interval,
        };
        let config = mux::Config {
            version: match config.version {
                Version::QMux00 => mux::Version::QMux00,
                Version::QMux01 => mux::Version::QMux01,
                Version::QMux02 => mux::Version::QMux02,
            },
            limits: limits.inner(),
            send_fairness: config.send_fairness,
            idle_timeout: config.idle_timeout.map(Duration::from_nanos),
            max_record_size: config.max_record_size.inner(),
            max_datagram_frame_size: config.max_datagram_frame_size.map(VarInt::inner),
            datagram_receive_buffer_size: config.datagram_receive_buffer,
            datagram_send_buffer_size: config.datagram_send_buffer,
            handshake_timeout: config.handshake_timeout.map(Duration::from_nanos),
            rtt_interval: config.rtt_interval.map(Duration::from_nanos),
            protocols,
        };
        // `limits.validate` and its types refuse what the port does, and no script asks for that.
        Some(Self {
            conn: mux::Connection::new(config, side, instant(now)),
            woken: Woken::default(),
            waiters: HashMap::new(),
            leases: HashMap::new(),
            groups: HashMap::new(),
            opened: 0,
        })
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

    /// The task that drives kuic polls for a record after each that arrives. Ours is woken to do so.
    pub fn handle_record(&mut self, record: &[u8], now: u64) {
        let closed = self.conn.is_closed();
        self.conn
            .handle_record(Bytes::copy_from_slice(record), instant(now));
        if !closed {
            self.conn.wake_transmit();
        }
    }

    pub fn handle_violation(&mut self, code: VarInt, reason: &str) {
        assert_eq!(code.0, 0xa, "the only code that a script uses");
        self.conn.handle_violation(TransportError::new(
            TransportErrorCode::PROTOCOL_VIOLATION,
            reason.into(),
        ));
    }

    pub fn transport_closed(&mut self) {
        self.conn.transport_closed();
    }

    pub fn set_backpressured(&mut self, backpressured: bool) {
        self.conn.set_backpressured(backpressured);
    }

    pub fn transmit(&mut self, now: u64) -> Option<Vec<u8>> {
        let waiter = self.waiter(Wake::Transmit);
        ready(self.conn.poll_transmit(&waiter, instant(now))).map(Vec::from)
    }

    pub fn transmitted(&mut self) {
        self.conn.transmitted();
    }

    pub fn timeout(&self) -> Option<u64> {
        self.conn
            .poll_timeout()
            .map(|at| nanos(at.duration_since(kio::clock::Instant::ZERO)))
    }

    pub fn handle_timeout(&mut self, now: u64) {
        self.conn.handle_timeout(instant(now));
    }

    pub fn next_wake(&mut self) -> Option<Wake> {
        self.woken.lock().unwrap().pop_front()
    }

    pub fn connected(&mut self) -> Result<bool, Fail> {
        let waiter = self.waiter(Wake::Connected);
        match self.conn.poll_connected(&waiter) {
            Poll::Ready(Ok(())) => Ok(true),
            Poll::Ready(Err(_)) => Err(Fail::ConnectionLost),
            Poll::Pending => Ok(false),
        }
    }

    pub fn closed(&mut self) -> bool {
        let waiter = self.waiter(Wake::Closed);
        self.conn.poll_closed(&waiter).is_ready()
    }

    pub fn is_established(&self) -> bool {
        self.conn.is_established()
    }

    pub fn is_closed(&self) -> bool {
        self.conn.is_closed()
    }

    pub fn is_drained(&self) -> bool {
        self.conn.is_drained()
    }

    pub fn cause(&self) -> Option<Cause> {
        use connection::Error;
        let frame = |ty: Option<crate::frame::FrameType>| ty.map(|ty| VarInt(ty.number()));
        Some(match self.conn.error()?.clone() {
            Error::TransportError(error) => Cause::Transport {
                code: VarInt(u64::from(error.code)),
                frame: frame(error.frame),
                reason: error.reason,
            },
            Error::ConnectionClosed(close) => Cause::ConnectionClosed {
                code: VarInt(u64::from(close.error_code)),
                frame: frame(close.frame_type),
                reason: close.reason.into_bytes(),
            },
            Error::ApplicationClosed(close) => Cause::ApplicationClosed {
                code: outer(close.error_code),
                reason: close.reason.into_bytes(),
            },
            Error::LocallyClosed { code, reason } => Cause::LocallyClosed {
                code: outer(code),
                reason: reason.into_bytes(),
            },
            Error::Reset => Cause::Reset,
            Error::HandshakeTimeout => Cause::HandshakeTimeout,
            Error::TimedOut => Cause::TimedOut,
            error => unreachable!("QMux never ends with {error}"),
        })
    }

    pub fn close(&mut self, code: VarInt, reason: &[u8]) {
        let reason = String::from_utf8(reason.to_vec()).unwrap();
        self.conn.close(code.inner(), reason);
    }

    pub fn protocol(&self) -> Option<String> {
        self.conn.protocol().map(str::to_owned)
    }

    pub fn rtt(&self) -> Option<u64> {
        self.conn.rtt().map(nanos)
    }

    pub fn is_stale(&self) -> bool {
        self.conn.is_stale()
    }

    pub fn stale_changed(&mut self, stale: bool) -> bool {
        let waiter = self.waiter(Wake::Stale);
        self.conn.poll_stale(&waiter, stale).is_ready()
    }

    pub fn set_limits(&mut self, limits: Limits) -> bool {
        self.conn.set_limits(limits.inner()).is_ok()
    }

    pub fn resets_at(&self) -> bool {
        self.conn.reset_stream_at()
    }

    pub fn stats(&self) -> Stats {
        let credit = self.conn.credit_stats();
        let sent = self.conn.send_credit_stats();
        Stats {
            receive_window: self.conn.receive_window().get(),
            available: credit.available,
            peak: credit.peak_spent,
            held: credit.leased,
            evicted: credit.evicted,
            held_by_readers: nanos(credit.held.readers),
            held_by_evicted: nanos(credit.held.evicted),
            stalls: sent.stalls,
            stalled: nanos(sent.stalled),
        }
    }

    pub fn open(
        &mut self,
        uni: bool,
        group: Option<u64>,
        priority: i64,
    ) -> Result<Option<VarInt>, Fail> {
        let waiter = self.waiter(Wake::Open(uni));
        let group = group.map(|group| &self.groups[&group]);
        let options = send::Options { group, priority };
        match self.conn.streams().poll_open(&waiter, dir(uni), options) {
            Poll::Ready(Ok(id)) => Ok(Some(outer(id.into()))),
            Poll::Ready(Err(_)) => Err(Fail::ConnectionLost),
            Poll::Pending => Ok(None),
        }
    }

    pub fn accept(&mut self, uni: bool) -> Result<Option<VarInt>, Fail> {
        let waiter = self.waiter(Wake::Accept(uni));
        match self.conn.streams().poll_accept(&waiter, dir(uni)) {
            Poll::Ready(Ok(id)) => Ok(Some(outer(id.into()))),
            Poll::Ready(Err(_)) => Err(Fail::ConnectionLost),
            Poll::Pending => Ok(None),
        }
    }

    pub fn write(&mut self, id: VarInt, mut bytes: &[u8]) -> Result<Option<usize>, Fail> {
        let waiter = self.waiter(Wake::Write(id.0));
        Ok(ready(
            self.conn
                .send_stream(id.id())
                .poll_write(&waiter, &mut bytes),
        )
        .transpose()?)
    }

    pub fn finish(&mut self, id: VarInt) -> Result<(), Fail> {
        Ok(self.conn.send_stream(id.id()).finish()?)
    }

    pub fn reset(&mut self, id: VarInt, keep: u64, code: VarInt) -> Result<(), Fail> {
        let mut stream = self.conn.send_stream(id.id());
        let offset = stream.offset().rewind(keep);
        Ok(stream.reset_at(offset, code.inner())?)
    }

    pub fn ended(&mut self, id: VarInt) -> Result<Option<End>, Fail> {
        let waiter = self.waiter(Wake::End(id.0));
        let end = ready(self.conn.send_stream(id.id()).poll_end(&waiter)).transpose()?;
        Ok(end.map(|end| match end {
            send::End::Finished => End::Finished,
            send::End::Stopped(code) => End::Stopped(outer(code)),
            send::End::Reset(code) => End::Reset(outer(code)),
        }))
    }

    pub fn acked(&mut self, id: VarInt, offset: u64) -> Result<bool, Fail> {
        let waiter = self.waiter(Wake::Acked(id.0));
        let mut stream = self.conn.send_stream(id.id());
        let offset = stream.offset().rewind(offset);
        Ok(ready(stream.poll_acked(&waiter, offset))
            .transpose()?
            .is_some())
    }

    pub fn progress(&self, id: VarInt) -> Progress {
        let (offset, acked, sent) = self.conn.progress(id.id());
        Progress {
            offset,
            acked,
            sent,
        }
    }

    pub fn release(&mut self, id: VarInt) {
        self.conn.send_stream(id.id()).release();
    }

    pub fn set_priority(&mut self, id: VarInt, priority: i64) -> Result<(), Fail> {
        Ok(self.conn.send_stream(id.id()).set_priority(priority)?)
    }

    pub fn open_group(&mut self, priority: i64) -> u64 {
        self.opened += 1;
        let group = self.conn.send_groups().open(priority);
        self.groups.insert(self.opened, group);
        self.opened
    }

    pub fn close_group(&mut self, group: u64) {
        if let Some(group) = self.groups.remove(&group) {
            self.conn.send_groups().close(group);
        }
    }

    pub fn set_group_priority(&mut self, group: u64, priority: i64) {
        self.conn
            .send_groups()
            .set_priority(&self.groups[&group], priority);
    }

    pub fn set_group(&mut self, id: VarInt, group: Option<u64>) -> Result<(), Fail> {
        let group = group.map(|group| &self.groups[&group]);
        Ok(self.conn.send_stream(id.id()).set_group(group)?)
    }

    pub fn lease(&mut self, id: VarInt, want: u64) -> Result<Option<Lease>, Fail> {
        // `kuic` panics if the last one is still out.
        self.restore(id, 0, None);
        let waiter = self.waiter(Wake::Read(id.0));
        let want = usize::try_from(want).unwrap();
        let Some(lease) = ready(self.conn.recv_stream(id.id()).poll_lease(&waiter, want)) else {
            return Ok(None);
        };
        let lease = lease?;
        let bytes: Vec<u8> = lease.chunks().flatten().copied().collect();
        let result = Lease {
            len: bytes.len(),
            fin: lease.is_fin(),
        };
        self.leases.insert(id.0, (lease, bytes));
        Ok(Some(result))
    }

    pub fn leased(&self, id: VarInt) -> &[u8] {
        self.leases.get(&id.0).map_or(&[], |(_, bytes)| bytes)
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
            self.conn.recv_stream(id.id()).restore(lease);
        }
    }

    pub fn give_back(&mut self, id: VarInt, read: usize, window: Option<u64>) {
        if let Some(lease) = self.hand_back(id, read, window) {
            self.conn.recv_stream(id.id()).release(lease);
        }
    }

    pub fn stop(&mut self, id: VarInt, code: VarInt) -> Result<(), Fail> {
        self.conn.recv_stream(id.id()).stop(code.inner())?;
        // What it had at hand is gone.
        self.leases.remove(&id.0);
        Ok(())
    }

    pub fn received_reset(&mut self, id: VarInt) -> Result<Option<VarInt>, Fail> {
        let waiter = self.waiter(Wake::Read(id.0));
        let code =
            ready(self.conn.recv_stream(id.id()).poll_received_reset(&waiter)).transpose()?;
        Ok(code.map(outer))
    }

    pub fn set_stream_window(&mut self, id: VarInt, window: u64) -> u64 {
        self.conn.recv_stream(id.id()).set_window(window)
    }

    pub fn set_read_priority(&mut self, id: VarInt, priority: i64) {
        self.conn.recv_stream(id.id()).set_priority(priority);
    }

    pub fn max_datagram_size(&self) -> Option<usize> {
        self.conn.max_datagram_size()
    }

    pub fn send_datagram(
        &mut self,
        bytes: &[u8],
        group: Option<u64>,
        priority: i64,
    ) -> Result<(), Fail> {
        let group = group.map(|group| &self.groups[&group]);
        let options = send::Options { group, priority };
        self.conn
            .datagrams()
            .send(bytes, options)
            .map_err(|error| match error {
                datagram::Error::TooLarge => Fail::TooLarge,
                datagram::Error::Unsupported => Fail::Unsupported,
                datagram::Error::ConnectionLost => Fail::ConnectionLost,
            })
    }

    pub fn receive_datagram(&mut self) -> Result<Option<Vec<u8>>, Fail> {
        let waiter = self.waiter(Wake::Datagram);
        match self.conn.datagrams().poll_recv(&waiter) {
            Poll::Ready(Ok(bytes)) => Ok(Some(bytes.to_vec())),
            Poll::Ready(Err(_)) => Err(Fail::ConnectionLost),
            Poll::Pending => Ok(None),
        }
    }
}
