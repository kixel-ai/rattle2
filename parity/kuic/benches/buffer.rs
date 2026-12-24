//! What the translated buffers cost, beside `kuic`'s own, for `just rs-bench kuic_buffer`.
//!
//! Both copy a frame out of its datagram. `kuic` keeps what the application wrote without a copy, where the port copies it
//! into slabs. So a write is `Bytes` here, which `kuic` only counts one more owner of.

use std::fmt;
use std::hint::black_box;

use bytes::Bytes;
use parity_kuic::buffers;
use swole::bench;

const FRAME: usize = 1200;
/// How many frames or packets each benchmark has in flight, or handles one after another.
const FRAMES: usize = 64;

#[derive(Clone, Copy)]
enum By {
    Kuic,
    Port,
}

/// Which code, on what.
#[derive(Clone, Copy)]
struct Case<T> {
    by: By,
    what: T,
}

impl<T: fmt::Display> fmt::Display for Case<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let by = match self.by {
            By::Kuic => "kuic",
            By::Port => "port",
        };
        write!(f, "{}/{by}", self.what)
    }
}

fn cases<T: Copy>(all: &[T]) -> Vec<Case<T>> {
    all.iter()
        .flat_map(|&what| [By::Kuic, By::Port].map(|by| Case { by, what }))
        .collect()
}

enum Assembler {
    Kuic(buffers::Assembling),
    Port(rattle_kuic_buffer::Assembler),
}

/// A stream that is read, and what comes next.
struct Receiver {
    it: Assembler,
    datagram: Vec<u8>,
    offset: u64,
    out: Vec<u8>,
}

impl Receiver {
    fn new(by: By, window: u64) -> Self {
        let it = match by {
            By::Kuic => Assembler::Kuic(buffers::assembler()),
            By::Port => Assembler::Port(rattle_kuic_buffer::Assembler::new(window)),
        };
        Self {
            it,
            datagram: vec![7; FRAME],
            offset: 0,
            out: vec![0; 64 << 10],
        }
    }

    fn insert(&mut self, offset: u64, len: usize) {
        match &mut self.it {
            Assembler::Kuic(it) => it.insert(offset, &self.datagram[..len]),
            Assembler::Port(it) => assert!(it.insert(offset, &self.datagram[..len])),
        }
    }

    fn truncate(&mut self, end: u64) {
        match &mut self.it {
            Assembler::Kuic(it) => it.truncate(end),
            Assembler::Port(it) => it.truncate(end),
        }
    }

    /// Reads all that is there as `Bytes`, and looks at both ends of each.
    fn chunks(&mut self) -> usize {
        let mut count = 0;
        loop {
            let chunk = match &mut self.it {
                Assembler::Kuic(it) => it.read(usize::MAX),
                Assembler::Port(it) => it.read(usize::MAX),
            };
            let Some(chunk) = chunk else { return count };
            black_box((chunk.first(), chunk.last()));
            count += chunk.len();
        }
    }

    /// Reads all that is there into the application's buffer, as `AsyncRead` does.
    fn copy(&mut self) -> usize {
        let mut count = 0;
        loop {
            let read = match &mut self.it {
                Assembler::Kuic(it) => buffers::read_into(it, &mut self.out),
                Assembler::Port(it) => it.read_into(&mut self.out),
            };
            black_box(&self.out);
            count += read;
            if read < self.out.len() {
                return count;
            }
        }
    }
}

// ---- Frames in order, each read before the next one comes

const WINDOWS: [u64; 3] = [64 << 10, 4 << 20, 16 << 20];

fn receiver(case: Case<u64>) -> Receiver {
    let mut it = Receiver::new(case.by, case.what);
    // A stream that runs has its memory already.
    in_order_chunks(&mut it);
    it
}

#[bench(args = cases(&WINDOWS), setup = receiver)]
fn in_order_chunks(it: &mut Receiver) -> usize {
    let mut count = 0;
    for _ in 0..FRAMES {
        it.insert(it.offset, FRAME);
        it.offset += FRAME as u64;
        count += it.chunks();
    }
    assert_eq!(count, FRAMES * FRAME);
    count
}

#[bench(args = cases(&WINDOWS), setup = receiver)]
fn in_order_copy(it: &mut Receiver) -> usize {
    let mut count = 0;
    for _ in 0..FRAMES {
        it.insert(it.offset, FRAME);
        it.offset += FRAME as u64;
        count += it.copy();
    }
    assert_eq!(count, FRAMES * FRAME);
    count
}

// ---- Frames out of order, all read at the end

/// The first is lost and comes last, or they come in an order that is the same each time.
const ORDERS: [&str; 2] = ["lost", "shuffled"];

fn reordered(case: Case<&str>) -> (Receiver, Vec<usize>) {
    let order: Vec<usize> = match case.what {
        "lost" => (1..FRAMES).chain([0]).collect(),
        // 37 has no divisor of 64.
        _ => (0..FRAMES).map(|it| (it * 37 + 11) % FRAMES).collect(),
    };
    let mut it = (Receiver::new(case.by, 4 << 20), order);
    out_of_order(&mut it);
    it
}

#[bench(args = cases(&ORDERS), setup = reordered)]
fn out_of_order((it, order): &mut (Receiver, Vec<usize>)) -> usize {
    for index in order {
        it.insert(it.offset + (*index * FRAME) as u64, FRAME);
    }
    it.offset += (FRAMES * FRAME) as u64;
    let count = it.copy();
    assert_eq!(count, FRAMES * FRAME);
    count
}

// ---- As many gaps as bytes that came

/// How long each frame is. The gaps are as long.
const PIECES: [usize; 2] = [1, 600];
const GAPS: usize = 2100;

fn gaps(case: Case<usize>) -> (Receiver, usize) {
    let mut it = (Receiver::new(case.by, 4 << 20), case.what);
    many_gaps(&mut it);
    it
}

/// Every other frame, then those between them, and then all is read.
#[bench(args = cases(&PIECES), setup = gaps)]
fn many_gaps((it, len): &mut (Receiver, usize)) -> usize {
    for first in [1, 0] {
        for index in 0..GAPS {
            it.insert(it.offset + ((2 * index + first) * *len) as u64, *len);
        }
    }
    it.offset += (2 * GAPS * *len) as u64;
    let count = it.copy();
    assert_eq!(count, 2 * GAPS * *len);
    count
}

/// How many gaps are before the byte that is far ahead: once enough for the port to move all to one window.
const BEFORE: usize = 2049;
const WINDOW: u64 = 4 << 20;

fn far(case: Case<&str>) -> Receiver {
    let mut it = Receiver::new(case.by, WINDOW);
    for index in 0..BEFORE {
        it.insert(2 * index as u64 + 1, 1);
    }
    far_ahead(&mut it);
    it
}

/// One byte at the far end of the window behind many gaps, which `truncate` takes out again.
#[bench(args = cases(&["byte"]), setup = far)]
fn far_ahead(it: &mut Receiver) {
    it.insert(WINDOW - 1, 1);
    it.truncate(WINDOW / 2);
}

// ---- Writes, packets, and what the peer says of them

/// What the application writes at once.
const WRITES: [usize; 2] = [200, 16 << 10];

enum SendBuffer {
    Kuic(buffers::SendBuffer),
    Port(rattle_kuic_buffer::SendBuffer),
}

/// The same calls of both.
macro_rules! on {
    ($it:expr, $name:ident => $call:expr) => {
        match $it {
            SendBuffer::Kuic($name) => $call,
            SendBuffer::Port($name) => $call,
        }
    };
}

struct Sender {
    it: SendBuffer,
    write: Bytes,
    packet: Vec<u8>,
    sent: Vec<std::ops::Range<u64>>,
}

fn sender(case: Case<usize>) -> Sender {
    let it = match case.by {
        By::Kuic => SendBuffer::Kuic(buffers::send_buffer()),
        By::Port => SendBuffer::Port(rattle_kuic_buffer::SendBuffer::new()),
    };
    let mut it = Sender {
        it,
        write: Bytes::from(vec![7; case.what]),
        packet: vec![0; FRAME],
        sent: Vec::with_capacity(2 * FRAMES),
    };
    write_send_ack(&mut it);
    it
}

impl Sender {
    fn transmit(&mut self) {
        while on!(&self.it, it => it.has_unsent_data()) {
            let (range, _) = on!(&mut self.it, it => it.poll_transmit(FRAME));
            let mut at = 0;
            on!(&self.it, it => for bytes in it.get(range.clone()) {
                self.packet[at..at + bytes.len()].copy_from_slice(bytes);
                at += bytes.len();
            });
            black_box(&self.packet);
            self.sent.push(range);
        }
    }
}

/// Writes some packets' worth, and sends it. The peer has all but every tenth packet, which is sent once more.
#[bench(args = cases(&WRITES), setup = sender)]
fn write_send_ack(it: &mut Sender) -> u64 {
    for _ in 0..(FRAMES * FRAME).div_ceil(it.write.len()) {
        match &mut it.it {
            SendBuffer::Kuic(buffer) => buffer.write(it.write.clone()),
            SendBuffer::Port(buffer) => assert_eq!(buffer.write(&it.write), it.write.len()),
        }
    }
    it.transmit();
    let mut sent = std::mem::take(&mut it.sent);
    for (index, range) in sent.iter().enumerate() {
        if index % 10 != 3 {
            on!(&mut it.it, buffer => buffer.ack(range.clone()));
        }
    }
    for range in sent.iter().skip(3).step_by(10) {
        on!(&mut it.it, buffer => buffer.retransmit(range.clone()));
    }
    sent.clear();
    it.sent = sent;
    it.transmit();
    for range in it.sent.drain(..) {
        on!(&mut it.it, buffer => buffer.ack(range));
    }
    assert!(on!(&it.it, buffer => buffer.is_fully_acked()));
    on!(&it.it, buffer => buffer.acked())
}

fn main() {
    swole::main();
}
