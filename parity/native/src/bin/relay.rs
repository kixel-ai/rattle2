//! `rattle/native_relay` with its loop in Rust and its shard as `mir2rs` translates it. It makes the same system calls for the
//! same things, but doesn't give its rights up first, so that a comparison shows what the compilers do.

use std::collections::VecDeque;
use std::fs::File;
use std::io::{ErrorKind, IoSlice, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::os::fd::AsRawFd;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};
use std::{env, io, mem, thread};

use parity_native::poll::{self, Poll};
use shard::{Batch, Setup, Shard};

const LISTENER: u64 = 0;
const TIMER: u64 = 1;
const BELL: u64 = 2;
const DATAGRAMS: u64 = 3;
const STREAMS: u64 = 4;
const ASLEEP: u32 = 1 << 31;
const READ: usize = 128 * 1024;
const TURNS: usize = 16;

struct Parcel {
    batch: Batch,
    streams: Vec<(TcpStream, u32)>,
}

impl Parcel {
    fn new() -> Self {
        Self {
            batch: Batch::new(),
            streams: Vec::new(),
        }
    }

    fn is_empty(&self) -> bool {
        self.batch.is_empty() && self.streams.is_empty()
    }
}

struct Box {
    parcel: Parcel,
    is_full: bool,
    is_waited_for: bool,
}

struct Bell {
    word: AtomicU32,
    count: File,
}

struct Mail {
    boxes: Vec<Vec<Mutex<Box>>>,
    bells: Vec<Bell>,
}

impl Mail {
    fn send(&self, from: usize, to: usize, parcel: &mut Parcel) -> bool {
        let mut it = self.boxes[from][to].lock().unwrap();
        if it.is_full {
            it.is_waited_for = true;
            return false;
        }
        it.is_full = true;
        mem::swap(&mut it.parcel, parcel);
        drop(it);
        self.ring(from, to);
        true
    }

    fn take(&self, from: usize, to: usize, parcel: &mut Parcel) -> bool {
        let mut it = self.boxes[from][to].lock().unwrap();
        if !it.is_full {
            return false;
        }
        it.is_full = false;
        mem::swap(&mut it.parcel, parcel);
        let is_waited_for = mem::take(&mut it.is_waited_for);
        drop(it);
        if is_waited_for {
            self.ring(to, from);
        }
        true
    }

    fn ring(&self, from: usize, to: usize) {
        let bell = &self.bells[to];
        if bell.word.fetch_or(1 << from, Ordering::AcqRel) & ASLEEP != 0 {
            (&bell.count).write_all(&1_u64.to_ne_bytes()).ok();
        }
    }

    fn may_sleep(&self, worker: usize) -> bool {
        self.bells[worker]
            .word
            .compare_exchange(0, ASLEEP, Ordering::AcqRel, Ordering::Relaxed)
            .is_ok()
    }
}

struct Relay {
    worker: usize,
    workers: usize,
    shard: Shard,
    mail: Arc<Mail>,
    poll: Poll,
    timer: File,
    listener: Option<TcpListener>,
    socket: UdpSocket,
    streams: Vec<Option<TcpStream>>,
    again: VecDeque<(u32, bool)>,
    parcels: Vec<Parcel>,
    next: usize,
    start: Instant,
}

impl Relay {
    fn run(mut self) -> io::Result<()> {
        let mut buffer = vec![0; READ];
        loop {
            self.work();
            let may_sleep = self.again.is_empty() && self.mail.may_sleep(self.worker);
            let events = self.poll.wait(if may_sleep { -1 } else { 0 })?;
            self.collect();
            for _ in 0..self.again.len() {
                let Some((slot, ends)) = self.again.pop_front() else {
                    break;
                };
                self.read(slot, ends, &mut buffer);
            }
            for (token, flags) in events {
                self.event(token, flags, &mut buffer);
            }
        }
    }

    fn work(&mut self) {
        let mut out = Vec::new();
        loop {
            self.shard.turn();
            self.post();
            let mut is_busy = false;
            while let Some(slot) = self.shard.next_closing() {
                self.close(slot);
                is_busy = true;
            }
            while let Some(slot) = self.shard.next_writer() {
                self.write(slot);
                is_busy = true;
            }
            while let Some((address, port)) = self.shard.next_datagram(&mut out) {
                self.socket
                    .send_to(&out, (Ipv4Addr::from(address), port))
                    .ok();
                is_busy = true;
            }
            if !is_busy {
                return;
            }
        }
    }

    fn post(&mut self) {
        for to in 0..self.workers {
            if to == self.worker {
                continue;
            }
            let parcel = &mut self.parcels[to];
            loop {
                if parcel.batch.is_empty() {
                    self.shard.fill(to as u32, &mut parcel.batch);
                }
                if parcel.is_empty() || !self.mail.send(self.worker, to, parcel) {
                    break;
                }
            }
        }
    }

    fn collect(&mut self) {
        let rung = self.mail.bells[self.worker].word.swap(0, Ordering::AcqRel);
        for from in 0..self.workers {
            if rung & 1 << from == 0 {
                continue;
            }
            let mut parcel = Parcel::new();
            if self.mail.take(from, self.worker, &mut parcel) {
                self.shard.take(from as u32, &mut parcel.batch);
                for (stream, address) in parcel.streams {
                    self.open(stream, address);
                }
            }
        }
    }

    fn event(&mut self, token: u64, flags: i32, buffer: &mut [u8]) {
        match token {
            LISTENER => self.accept(),
            TIMER => {
                self.timer.read(&mut [0; 8]).ok();
                self.shard.tick(self.start.elapsed().as_nanos() as u64);
                self.accept();
            }
            BELL => {
                (&self.mail.bells[self.worker].count).read(&mut [0; 8]).ok();
            }
            DATAGRAMS => self.datagrams(buffer),
            token => {
                let slot = (token - STREAMS) as u32;
                if flags & libc::EPOLLOUT != 0 {
                    self.shard.unblock(slot);
                }
                let ends = flags & (libc::EPOLLERR | libc::EPOLLHUP | libc::EPOLLRDHUP) != 0;
                if ends || flags & libc::EPOLLIN != 0 {
                    self.read(slot, ends, buffer);
                }
            }
        }
    }

    fn accept(&mut self) {
        while let Some(listener) = &self.listener {
            let Ok((stream, SocketAddr::V4(address))) = listener.accept() else {
                return;
            };
            if stream.set_nonblocking(true).is_err() || stream.set_nodelay(true).is_err() {
                continue;
            }
            let (to, address) = (self.next, address.ip().to_bits());
            self.next = (to + 1) % self.workers;
            if to == self.worker {
                self.open(stream, address);
            } else {
                self.parcels[to].streams.push((stream, address));
            }
        }
    }

    fn open(&mut self, stream: TcpStream, address: u32) {
        let Some(slot) = self.shard.open(address) else {
            return;
        };
        if self.streams.len() <= slot as usize {
            self.streams.resize_with(slot as usize + 1, || None);
        }
        let is_watched = self
            .poll
            .watch(&stream, STREAMS + slot as u64, poll::STREAM)
            .is_ok();
        self.streams[slot as usize] = Some(stream);
        if !is_watched {
            self.close(slot);
        }
    }

    fn close(&mut self, slot: u32) {
        self.streams[slot as usize] = None;
        self.shard.close(slot);
    }

    fn read(&mut self, slot: u32, ends: bool, buffer: &mut [u8]) {
        for _ in 0..TURNS {
            let Some(Some(stream)) = self.streams.get_mut(slot as usize) else {
                return;
            };
            match stream.read(buffer) {
                Ok(0) => return self.close(slot),
                Ok(count) => {
                    if !self.shard.receive(slot, &buffer[..count]) {
                        return self.close(slot);
                    }
                    if count < buffer.len() && !ends {
                        return;
                    }
                }
                Err(error) => match error.kind() {
                    ErrorKind::WouldBlock => return,
                    ErrorKind::Interrupted => {}
                    _ => return self.close(slot),
                },
            }
        }
        self.again.push_back((slot, ends));
    }

    fn write(&mut self, slot: u32) {
        let Some(Some(stream)) = self.streams.get_mut(slot as usize) else {
            return;
        };
        let (front, body) = (self.shard.front(slot), self.shard.body(slot));
        if front.is_empty() && body.is_empty() {
            return;
        }
        match send(stream, front, body) {
            Ok(0) => self.close(slot),
            Ok(count) => self.shard.wrote(slot, count),
            Err(error) => match error.kind() {
                ErrorKind::WouldBlock => self.shard.block(slot),
                ErrorKind::Interrupted => self.shard.unblock(slot),
                _ => self.close(slot),
            },
        }
    }

    fn datagrams(&mut self, buffer: &mut [u8]) {
        for _ in 0..TURNS * 4 {
            let Ok((count, SocketAddr::V4(from))) = self.socket.recv_from(buffer) else {
                return;
            };
            self.shard
                .receive_datagram((from.ip().to_bits(), from.port()), &buffer[..count]);
        }
    }
}

/// Sends both with one `sendmsg`, as Rattle's `write_vectored` does. Rust's makes a `writev`.
fn send(stream: &TcpStream, front: &[u8], body: &[u8]) -> io::Result<usize> {
    let mut parts = [IoSlice::new(front), IoSlice::new(body)];
    // SAFETY: a message of zeros is one with no address, parts or control bytes.
    let mut message: libc::msghdr = unsafe { mem::zeroed() };
    // `IoSlice` has the layout of an `iovec`.
    message.msg_iov = parts.as_mut_ptr().cast();
    message.msg_iovlen = parts.len();
    // SAFETY: `message` and the parts that it points to live through the call, which only reads them.
    match unsafe { libc::sendmsg(stream.as_raw_fd(), &message, libc::MSG_NOSIGNAL) } {
        ..0 => Err(io::Error::last_os_error()),
        count => Ok(count.cast_unsigned()),
    }
}

/// A timer that fires ten times a second.
fn timer() -> io::Result<File> {
    // SAFETY: the call takes no pointer.
    let timer = poll::owned(unsafe {
        libc::timerfd_create(
            libc::CLOCK_MONOTONIC,
            libc::TFD_NONBLOCK | libc::TFD_CLOEXEC,
        )
    })?;
    let period = libc::timespec {
        tv_sec: 0,
        tv_nsec: 100_000_000,
    };
    let times = libc::itimerspec {
        it_interval: period,
        it_value: period,
    };
    // SAFETY: `times` lives through the call, which only reads it, and Linux takes a null pointer for the last one.
    match unsafe { libc::timerfd_settime(timer.as_raw_fd(), 0, &times, std::ptr::null_mut()) } {
        0 => Ok(timer.into()),
        _ => Err(io::Error::last_os_error()),
    }
}

fn main() -> io::Result<()> {
    let words: Vec<usize> = env::args()
        .skip(1)
        .map(|it| it.parse().expect("a number"))
        .collect();
    let [port, workers] = words[..] else {
        panic!("usage: relay PORT WORKERS")
    };
    assert!((1..=16).contains(&workers), "there can be 1 to 16 workers");
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port as u16))?;
    listener.set_nonblocking(true)?;
    println!(
        "native_relay: 127.0.0.1:{} with {workers} workers",
        listener.local_addr()?.port()
    );
    let node = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_nanos() as u64;
    let bell = || -> io::Result<Bell> {
        // SAFETY: the call takes no pointer.
        let count =
            poll::owned(unsafe { libc::eventfd(0, libc::EFD_NONBLOCK | libc::EFD_CLOEXEC) })?;
        Ok(Bell {
            word: AtomicU32::new(0),
            count: count.into(),
        })
    };
    let empty = |_| {
        Mutex::new(Box {
            parcel: Parcel::new(),
            is_full: false,
            is_waited_for: false,
        })
    };
    let mail = Arc::new(Mail {
        boxes: (0..workers)
            .map(|_| (0..workers).map(empty).collect())
            .collect(),
        bells: (0..workers).map(|_| bell()).collect::<io::Result<_>>()?,
    });
    let mut listener = Some(listener);
    let mut threads = Vec::new();
    for worker in 0..workers {
        let (poll, timer, listener) = (Poll::new()?, timer()?, listener.take());
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
        socket.set_nonblocking(true)?;
        if let Some(listener) = &listener {
            poll.watch(listener, LISTENER, poll::STREAM)?;
        }
        poll.watch(&timer, TIMER, poll::READS)?;
        poll.watch(&mail.bells[worker].count, BELL, poll::READS)?;
        poll.watch(&socket, DATAGRAMS, poll::READS)?;
        let setup = Setup {
            worker: worker as u32,
            workers: workers as u32,
            port: socket.local_addr()?.port(),
            node,
        };
        let mail = mail.clone();
        threads.push(thread::spawn(move || {
            let relay = Relay {
                worker,
                workers,
                shard: Shard::new(setup),
                mail,
                poll,
                timer,
                listener,
                socket,
                streams: Vec::new(),
                again: VecDeque::new(),
                parcels: (0..workers).map(|_| Parcel::new()).collect(),
                next: 0,
                start: Instant::now(),
            };
            relay.run().expect("epoll");
        }));
    }
    for thread in threads {
        thread.join().expect("a worker");
    }
    Ok(())
}
