//! `load PORT VIEWERS BYTES`: moq's `chat` for `native_relay`. One publisher sends a group of one frame every 100 ms, and each
//! viewer has a connection of its own. It prints "ready" once each viewer has a group, and then, for each line on stdin, how
//! many groups have arrived by the time that every viewer has the newest one.

use std::io::{ErrorKind, Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::sync::mpsc::{self, TryRecvError};
use std::time::{Duration, Instant};
use std::{env, io, thread};

use parity_native::poll::{self, Poll};

const PATH: &[u8] = b"live/chat";
const IDENTITY: &[u8] = b"run";
const TRACK: &[u8] = b"chat";

/// Puts a length before a record.
fn record(body: &[u8]) -> Vec<u8> {
    [&(body.len() as u32).to_be_bytes()[..], body].concat()
}

/// A text of less than 128 bytes.
fn text(it: &[u8]) -> Vec<u8> {
    [&[it.len() as u8][..], it].concat()
}

fn announce() -> Vec<u8> {
    // The path with no base, the identity, which nobody minted, the epoch, and a claim that costs nothing.
    let start = [
        &[0, 0][..],
        &text(PATH),
        &text(IDENTITY),
        &[0, 1, 0, 0, 0, 128, 0],
    ]
    .concat();
    record(&[&[0, 3, 0][..], &text(&start)].concat())
}

fn subscribe(id: u8) -> Vec<u8> {
    let body = [
        &[id][..],
        &text(PATH),
        &text(IDENTITY),
        &[0, 0],
        &text(TRACK),
        &[1, 128, 0, 0, 0, 0],
    ]
    .concat();
    record(&[&[2, 2][..], &text(&body)].concat())
}

/// A stream whose records are read one at a time.
struct Stream {
    stream: TcpStream,
    input: Vec<u8>,
}

impl Stream {
    fn connect(port: u16, first: &[u8]) -> io::Result<Self> {
        let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port))?;
        stream.write_all(first)?;
        stream.set_nonblocking(true)?;
        Ok(Self {
            stream,
            input: Vec::new(),
        })
    }

    /// Calls `take` with each record that is there.
    fn read(&mut self, mut take: impl FnMut(&[u8])) {
        let mut buffer = [0; 16 * 1024];
        loop {
            match self.stream.read(&mut buffer) {
                Ok(0) => panic!("the relay closed a connection"),
                Ok(count) => self.input.extend_from_slice(&buffer[..count]),
                Err(error) if error.kind() == ErrorKind::WouldBlock => break,
                Err(error) => panic!("a connection failed: {error}"),
            }
        }
        let mut at = 0;
        while let Some((size, rest)) = self.input[at..].split_first_chunk() {
            let size = u32::from_be_bytes(*size) as usize;
            let Some(body) = rest.get(..size) else { break };
            take(body);
            at += 4 + size;
        }
        self.input.drain(..at);
    }
}

fn main() -> io::Result<()> {
    let words: Vec<usize> = env::args()
        .skip(1)
        .map(|it| it.parse().expect("a number"))
        .collect();
    let [port, viewers, bytes] = words[..] else {
        panic!("usage: load PORT VIEWERS BYTES")
    };
    let port = port as u16;
    let mut publisher = Stream::connect(port, &announce())?;
    // The home worker has to hear of it before it hears of any viewer.
    thread::sleep(Duration::from_millis(300));
    let mut poll = Poll::new()?;
    let mut streams = Vec::new();
    for viewer in 0..viewers {
        let stream = Stream::connect(port, &subscribe(1))?;
        poll.watch(&stream.stream, viewer as u64, poll::READS)?;
        streams.push(stream);
    }
    // The relay asks for the track by an ID of less than 128.
    let mut id = None;
    while id.is_none() {
        publisher.read(|record| id = Some(record[3]));
        thread::sleep(Duration::from_millis(1));
    }
    let id = id.expect("a track");

    let (lines, asked) = mpsc::channel();
    thread::spawn(move || {
        for line in io::stdin().lines() {
            if line.is_err() || lines.send(()).is_err() {
                return;
            }
        }
    });
    let frame: Vec<u8> = (0..bytes).map(|it| it as u8).collect();
    let mut newest = vec![0_u32; viewers];
    let (mut key, mut total, mut behind, mut is_ready) = (0_u32, 0_u64, viewers, false);
    let mut next = Instant::now();
    loop {
        if behind == 0 && !is_ready {
            println!("ready");
            is_ready = true;
        }
        if behind == 0 {
            match asked.try_recv() {
                Ok(()) => println!("{total}"),
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => return Ok(()),
            }
        }
        let now = Instant::now();
        if now >= next {
            // The key is in the two-byte form of a varint from the start, so that all groups are as long.
            key += 1;
            assert!(key < 0x3f80, "it ran for too long");
            let key = (0x8080 + key).to_be_bytes();
            let group = [&[0, 0, 4, id, key[2], key[3], 0][..], &frame].concat();
            publisher.stream.write_all(&record(&group))?;
            behind = viewers;
            next = now + Duration::from_millis(100);
        }
        let millis = next.saturating_duration_since(Instant::now()).as_millis() as i32 + 1;
        for (viewer, _) in poll.wait(millis)? {
            let viewer = viewer as usize;
            streams[viewer].read(|record| {
                // Its stream, its header, and the frame.
                if let [0, 0, 4, 1, high, low, 0, body @ ..] = record {
                    assert!(body == frame, "a frame changed");
                    let got = u16::from_be_bytes([*high, *low]) as u32 - 0x8080;
                    assert!(got > newest[viewer], "a group came late or twice");
                    newest[viewer] = got;
                    total += 1;
                    behind -= usize::from(got == key);
                } else {
                    assert!(record[0] == 3 && record.len() > 2, "a viewer was refused");
                }
            });
        }
    }
}
