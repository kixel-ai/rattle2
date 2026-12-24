//! Runs a translated endpoint over any transport of moq-net's, as an application would: it moves bytes, and decides nothing.
//! Whoever has this names the endpoint in `port`.

use super::port::{Endpoint, Event, Stream};
use bytes::Bytes;
use kio::clock::{Instant, Sleep};
use moq_net::transport::Error as _;
use moq_net::transport::poll::{RecvStream as _, SendOptions, SendStream as _, Session as _};
use moq_net::transport::{memory, poll};
use std::collections::{HashMap, VecDeque};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::time::Duration;

type Sender = <memory::Session as poll::Session>::SendStream;
type Receiver = <memory::Session as poll::Session>::RecvStream;

/// How a subscription ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Complete,
    Unsubscribed,
    Refused(u32),
}

/// What an endpoint does with datagrams, if it does anything.
pub trait Feeds {
    /// Whether the driver asks the transport for datagrams, which costs a lock each time.
    const TAKES: bool = false;

    fn set_datagram_max(&mut self, _most: usize) {}

    fn recv_datagram(&mut self, _bytes: &[u8]) {}

    /// Sends all that it has if the event says that there may be some. Whether it says so.
    fn send_datagrams(&mut self, _event: &Event, _send: impl FnMut(Bytes)) -> bool {
        false
    }
}

/// The stream of what the peer opens.
const ACCEPT: u64 = u64::MAX;

#[derive(Default)]
struct Queue {
    woken: Vec<u64>,
    task: Option<Waker>,
}

/// Wakes the driver, and says for which stream.
struct Wakes {
    serial: u64,
    queue: Arc<Mutex<Queue>>,
}

impl Wake for Wakes {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        let mut queue = self.queue.lock().unwrap();
        queue.woken.push(self.serial);
        if let Some(task) = &queue.task {
            task.wake_by_ref();
        }
    }
}

struct Open {
    stream: Stream,
    send: Option<Sender>,
    recv: Option<Receiver>,
    /// Bytes that the endpoint didn't take yet.
    held: Bytes,
    is_writing: bool,
    waiter: kio::Waiter,
}

pub struct Driver {
    pub endpoint: Endpoint,
    session: memory::Session,
    streams: HashMap<u64, Open>,
    queue: Arc<Mutex<Queue>>,
    accept: kio::Waiter,
    /// A stream of each kind that the endpoint has no room for yet. It may have room for the other kind.
    waiting: [Option<(Option<Sender>, Receiver)>; 2],
    pub outcome: Option<Outcome>,
    /// What the endpoint said that isn't about a stream or a subscription.
    pub events: VecDeque<Event>,
    /// With which code the endpoint closed the connection.
    pub closed: Option<u32>,
    start: Instant,
    sleep: Option<(u64, Sleep)>,
}

/// Gives the endpoint all datagrams that came.
fn take_datagrams(session: &memory::Session, waiter: &kio::Waiter, endpoint: &mut Endpoint) {
    if !<Endpoint as Feeds>::TAKES {
        return;
    }
    while let Poll::Ready(Ok(bytes)) = session.poll_recv_datagram(waiter) {
        Feeds::recv_datagram(endpoint, &bytes);
    }
}

fn waiter(queue: &Arc<Mutex<Queue>>, serial: u64) -> kio::Waiter {
    let queue = queue.clone();
    kio::Waiter::new(Waker::from(Arc::new(Wakes { serial, queue })))
}

impl Driver {
    pub fn new(endpoint: Endpoint, session: memory::Session) -> Driver {
        let queue = Arc::new(Mutex::new(Queue {
            woken: vec![ACCEPT],
            task: None,
        }));
        let mut endpoint = endpoint;
        Feeds::set_datagram_max(&mut endpoint, session.max_datagram_size());
        Driver {
            endpoint,
            session,
            streams: HashMap::new(),
            accept: waiter(&queue, ACCEPT),
            waiting: [None, None],
            queue,
            outcome: None,
            events: VecDeque::new(),
            closed: None,
            start: kio::clock::now(),
            sleep: None,
        }
    }

    /// The endpoint's time.
    pub fn now(&self) -> u64 {
        let passed = kio::clock::now().saturating_duration_since(self.start);
        passed.as_millis() as u64
    }

    /// Does all that can be done now. Whatever comes later wakes the task, and so does the next instant at which something
    /// is due.
    pub fn poll(&mut self, cx: &mut Context<'_>) {
        self.queue.lock().unwrap().task = Some(cx.waker().clone());
        loop {
            let now = self.now();
            self.endpoint.advance(now);
            self.run();
            let due = self.endpoint.due();
            assert!(due > now, "due at {due}, and it is {now}");
            if due == u64::MAX || self.closed.is_some() {
                self.sleep = None;
                return;
            }
            if self.sleep.as_ref().is_none_or(|(at, _)| *at != due) {
                let at = self.start.saturating_add(Duration::from_millis(due));
                self.sleep = Some((due, kio::clock::sleep_until(at)));
            }
            let Some((_, sleep)) = &mut self.sleep else {
                return;
            };
            if Pin::new(sleep).poll(cx).is_pending() {
                return;
            }
        }
    }

    /// The same without time, for a caller that comes back by itself.
    pub fn run(&mut self) {
        loop {
            let woken = std::mem::take(&mut self.queue.lock().unwrap().woken);
            let mut is_idle = woken.is_empty();
            for serial in woken {
                if serial == ACCEPT {
                    self.accept();
                } else {
                    self.write(serial);
                    self.read(serial);
                }
            }
            take_datagrams(&self.session, &self.accept, &mut self.endpoint);
            loop {
                match self.endpoint.next() {
                    Event::Busy => {}
                    Event::Idle => break,
                    event => {
                        is_idle = false;
                        let session = &self.session;
                        let send = |bytes| {
                            // One that it has no room for is lost.
                            let _ = session.send_datagram(bytes, SendOptions::default());
                        };
                        if !self.endpoint.send_datagrams(&event, send) {
                            self.act(event);
                        }
                    }
                }
            }
            if self.waiting.iter().any(Option::is_some) {
                is_idle &= !self.accept();
            }
            if is_idle {
                return;
            }
        }
    }

    /// Accepts the peer's streams while the endpoint has room. The transport holds back the others. Whether there was any.
    fn accept(&mut self) -> bool {
        let mut any = false;
        for is_bidi in [false, true] {
            loop {
                let kind = usize::from(is_bidi);
                if self.waiting[kind].is_none() {
                    self.waiting[kind] = self.next_stream(is_bidi);
                }
                if self.waiting[kind].is_none() {
                    break;
                }
                let Some(stream) = self.endpoint.accept(is_bidi) else {
                    break;
                };
                if let Some((send, recv)) = self.waiting[kind].take() {
                    self.insert(stream, send, Some(recv));
                    self.read(stream.serial());
                }
                any = true;
            }
        }
        any
    }

    fn next_stream(&mut self, is_bidi: bool) -> Option<(Option<Sender>, Receiver)> {
        if is_bidi {
            let Poll::Ready(Ok((send, recv))) = self.session.poll_accept_bi(&self.accept) else {
                return None;
            };
            return Some((Some(send), recv));
        }
        let Poll::Ready(Ok(recv)) = self.session.poll_accept_uni(&self.accept) else {
            return None;
        };
        Some((None, recv))
    }

    fn insert(&mut self, stream: Stream, send: Option<Sender>, recv: Option<Receiver>) {
        let open = Open {
            stream,
            send,
            recv,
            held: Bytes::new(),
            is_writing: false,
            waiter: waiter(&self.queue, stream.serial()),
        };
        self.streams.insert(stream.serial(), open);
    }

    fn act(&mut self, event: Event) {
        match event {
            Event::Open {
                stream, is_bidi, ..
            } => {
                let (send, recv) = if is_bidi {
                    let opened = self
                        .session
                        .poll_open_bi(&self.accept, SendOptions::default());
                    let Poll::Ready(Ok((send, recv))) = opened else {
                        unreachable!("the test sets no limit")
                    };
                    (send, Some(recv))
                } else {
                    let opened = self
                        .session
                        .poll_open_uni(&self.accept, SendOptions::default());
                    let Poll::Ready(Ok(send)) = opened else {
                        unreachable!("the test sets no limit")
                    };
                    (send, None)
                };
                self.insert(stream, Some(send), recv);
                self.read(stream.serial());
            }
            Event::Write(stream) => {
                if let Some(it) = self.streams.get_mut(&stream.serial()) {
                    it.is_writing = true;
                    self.write(stream.serial());
                }
            }
            Event::Finish(stream) => {
                if let Some(it) = self.streams.get_mut(&stream.serial())
                    && let Some(mut send) = it.send.take()
                {
                    // It fails if the peer stopped it.
                    let _ = send.finish();
                    self.forget(stream.serial());
                }
            }
            Event::Reset(stream, code) => {
                if let Some(it) = self.streams.get_mut(&stream.serial())
                    && let Some(mut send) = it.send.take()
                {
                    send.reset(code);
                    self.forget(stream.serial());
                }
            }
            Event::Stop(stream, code) => {
                if let Some(it) = self.streams.get_mut(&stream.serial())
                    && let Some(mut recv) = it.recv.take()
                {
                    recv.stop(code);
                    self.forget(stream.serial());
                }
            }
            Event::Read(stream) => self.read(stream.serial()),
            Event::Complete(_) => self.outcome = Some(Outcome::Complete),
            Event::Unsubscribed(_) => self.outcome = Some(Outcome::Unsubscribed),
            Event::Refused(_, code) => self.outcome = Some(Outcome::Refused(code)),
            Event::Close(code) => {
                self.closed = Some(code);
                self.session.close(code, "");
            }
            // What only one of the sessions says. `run` handles the last two.
            event => self.events.push_back(event),
        }
    }

    /// Drops a stream with both halves ended.
    fn forget(&mut self, serial: u64) {
        if self
            .streams
            .get(&serial)
            .is_some_and(|it| it.send.is_none() && it.recv.is_none())
        {
            self.streams.remove(&serial);
        }
    }

    fn write(&mut self, serial: u64) {
        let Some(it) = self.streams.get_mut(&serial) else {
            return;
        };
        let Some(send) = &mut it.send else { return };
        while it.is_writing {
            let bytes = self.endpoint.bytes(it.stream);
            if bytes.is_empty() {
                it.is_writing = false;
                self.endpoint.wrote(it.stream, 0);
                break;
            }
            match send.poll_write(&it.waiter, bytes) {
                Poll::Ready(Ok(count)) => self.endpoint.wrote(it.stream, count),
                Poll::Ready(Err(_)) => break,
                Poll::Pending => return,
            }
        }
        if let Poll::Ready(Err(error)) = send.poll_closed(&it.waiter) {
            it.is_writing = false;
            self.endpoint
                .stopped(it.stream, error.stream_error().unwrap_or(0));
        }
    }

    fn read(&mut self, serial: u64) {
        let Some(it) = self.streams.get_mut(&serial) else {
            return;
        };
        let Some(recv) = &mut it.recv else { return };
        loop {
            if it.held.is_empty() {
                match recv.poll_read_chunk(&it.waiter, usize::MAX) {
                    Poll::Ready(Ok(Some(chunk))) => it.held = chunk,
                    Poll::Ready(Ok(None)) => {
                        it.recv = None;
                        // Those that it sent before may be of this stream.
                        take_datagrams(&self.session, &self.accept, &mut self.endpoint);
                        self.endpoint.fin(it.stream);
                        return self.forget(serial);
                    }
                    Poll::Ready(Err(error)) => {
                        it.recv = None;
                        self.endpoint
                            .reset(it.stream, error.stream_error().unwrap_or(0));
                        return self.forget(serial);
                    }
                    Poll::Pending => return,
                }
            }
            let taken = self.endpoint.recv(it.stream, &it.held);
            it.held = it.held.slice(taken..);
            if !it.held.is_empty() {
                // It says when it wants the rest.
                return;
            }
        }
    }
}
