//! Ways to hand audio from one thread to another, and to share a number or what a key determines, for `just
//! rs-bench lock_free`.

use lock_free::{Pads, Reader, Secret, Writer};
use rattle_worker::queue::{Receiver, Sender, queue};
use ringbuf::traits::{Consumer, Producer, Split};
use ringbuf::{HeapCons, HeapProd, HeapRb};
use std::collections::VecDeque;
use std::fmt;
use std::sync::{Arc, Mutex, OnceLock};

pub const BLOCK: usize = 128;
/// About 85 ms at 48 kHz.
pub const BLOCKS: usize = 32;

pub trait Push: Send {
    fn push(&mut self, samples: &[u32]) -> usize;
}

pub trait Read: Send {
    fn read(&mut self, out: &mut [u32]) -> usize;
}

#[derive(Clone, Copy, Debug)]
pub enum Design {
    /// `rattle/lock_free`: blocks that change hands.
    Rattle,
    /// moq-audio's.
    Ringbuf,
    /// `worker/src/queue.rs`, whose slots each have such a block. It is `unsafe` Rust.
    Slots,
    /// Blocks that change hands under a lock for each place, which nobody waits for.
    TryLock,
    /// What waits.
    Mutex,
}

impl fmt::Display for Design {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

pub const DESIGNS: [Design; 5] = [
    Design::Rattle,
    Design::Ringbuf,
    Design::Slots,
    Design::TryLock,
    Design::Mutex,
];

pub fn ring(design: Design) -> (Box<dyn Push>, Box<dyn Read>) {
    match design {
        Design::Rattle => {
            let (writer, reader) = lock_free::audio(BLOCKS).expect("not 0");
            (Box::new(writer), Box::new(reader))
        }
        Design::Ringbuf => {
            let (writer, reader) = HeapRb::new(BLOCKS * BLOCK).split();
            (Box::new(writer), Box::new(reader))
        }
        Design::Slots => {
            let (writer, blocks) = queue::<Box<Block>>(BLOCKS);
            let held = Box::default();
            (
                Box::new(writer),
                Box::new(Slots {
                    blocks,
                    held,
                    at: 0,
                }),
            )
        }
        Design::TryLock => {
            let places: Arc<[Mutex<Box<Block>>]> = (0..BLOCKS).map(|_| Mutex::default()).collect();
            let end = |places| TryLock {
                places,
                mine: Box::default(),
                next: 0,
                at: 0,
            };
            (Box::new(end(places.clone())), Box::new(end(places)))
        }
        Design::Mutex => {
            let room = BLOCKS * BLOCK;
            let queue = Arc::new(Mutex::new(VecDeque::with_capacity(room)));
            (Box::new(Locked(queue.clone())), Box::new(Locked(queue)))
        }
    }
}

impl Push for Writer {
    fn push(&mut self, samples: &[u32]) -> usize {
        Writer::push(self, samples)
    }
}

impl Read for Reader {
    fn read(&mut self, out: &mut [u32]) -> usize {
        Reader::read(self, out)
    }
}

impl Push for HeapProd<u32> {
    fn push(&mut self, samples: &[u32]) -> usize {
        self.push_slice(samples)
    }
}

impl Read for HeapCons<u32> {
    fn read(&mut self, out: &mut [u32]) -> usize {
        self.pop_slice(out)
    }
}

struct Block {
    len: usize,
    samples: [u32; BLOCK],
}

impl Default for Block {
    fn default() -> Block {
        Block {
            len: 0,
            samples: [0; BLOCK],
        }
    }
}

impl Block {
    fn fill(&mut self, samples: &[u32]) {
        self.len = samples.len();
        self.samples[..samples.len()].copy_from_slice(samples);
    }

    /// Copies what is left from `at` on, and says how many.
    fn copy(&self, at: usize, out: &mut [u32]) -> usize {
        let len = out.len().min(self.len - at);
        out[..len].copy_from_slice(&self.samples[at..at + len]);
        len
    }
}

impl Push for Sender<Box<Block>> {
    fn push(&mut self, samples: &[u32]) -> usize {
        let mut done = 0;
        for part in samples.chunks(BLOCK) {
            if !self.push_with(|it| {
                it.fill(part);
                true
            }) {
                break;
            }
            done += part.len();
        }
        done
    }
}

struct Slots {
    blocks: Receiver<Box<Block>>,
    held: Box<Block>,
    at: usize,
}

impl Read for Slots {
    fn read(&mut self, out: &mut [u32]) -> usize {
        let mut done = 0;
        while done < out.len() {
            if self.at == self.held.len {
                let held = &mut self.held;
                if self
                    .blocks
                    .pop_with(|it| std::mem::swap(it, held))
                    .is_none()
                {
                    break;
                }
                self.at = 0;
            }
            let len = self.held.copy(self.at, &mut out[done..]);
            self.at += len;
            done += len;
        }
        done
    }
}

struct TryLock {
    places: Arc<[Mutex<Box<Block>>]>,
    mine: Box<Block>,
    next: usize,
    at: usize,
}

impl Push for TryLock {
    fn push(&mut self, samples: &[u32]) -> usize {
        let mut done = 0;
        for part in samples.chunks(BLOCK) {
            let Ok(mut place) = self.places[self.next].try_lock() else {
                break;
            };
            if place.len > 0 {
                break;
            }
            self.mine.fill(part);
            std::mem::swap(&mut *place, &mut self.mine);
            self.next = (self.next + 1) % self.places.len();
            done += part.len();
        }
        done
    }
}

impl Read for TryLock {
    fn read(&mut self, out: &mut [u32]) -> usize {
        let mut done = 0;
        while done < out.len() {
            if self.at == self.mine.len {
                self.mine.len = 0;
                self.at = 0;
                let Ok(mut place) = self.places[self.next].try_lock() else {
                    break;
                };
                if place.len == 0 {
                    break;
                }
                std::mem::swap(&mut *place, &mut self.mine);
                self.next = (self.next + 1) % self.places.len();
            }
            let len = self.mine.copy(self.at, &mut out[done..]);
            self.at += len;
            done += len;
        }
        done
    }
}

struct Locked(Arc<Mutex<VecDeque<u32>>>);

impl Push for Locked {
    fn push(&mut self, samples: &[u32]) -> usize {
        let mut queue = self.0.lock().expect("no panic");
        let len = samples.len().min(BLOCKS * BLOCK - queue.len());
        queue.extend(&samples[..len]);
        len
    }
}

impl Read for Locked {
    fn read(&mut self, out: &mut [u32]) -> usize {
        let mut queue = self.0.lock().expect("no panic");
        let len = out.len().min(queue.len());
        for (to, it) in out.iter_mut().zip(queue.drain(..len)) {
            *to = it;
        }
        len
    }
}

// ---- What a key determines

/// What moq-auth does with a decoded key.
pub struct Once {
    pub secret: Vec<u8>,
    pub pads: OnceLock<Pads>,
}

/// What `Secret` would be with a lock.
pub struct UnderLock {
    pub secret: Vec<u8>,
    pub pads: Mutex<Option<Pads>>,
}

pub fn derive(secret: &[u8]) -> Pads {
    let mut padded = [0; 64];
    padded[..secret.len()].copy_from_slice(secret);
    Pads {
        inner: padded.map(|it| it ^ 0x36),
        outer: padded.map(|it| it ^ 0x5c),
    }
}

pub fn copy(it: &Pads) -> Pads {
    Pads {
        inner: it.inner,
        outer: it.outer,
    }
}

impl Once {
    pub fn pads(&self) -> Pads {
        copy(self.pads.get_or_init(|| derive(&self.secret)))
    }
}

impl UnderLock {
    pub fn pads(&self) -> Pads {
        let mut it = self.pads.lock().expect("no panic");
        copy(it.get_or_insert_with(|| derive(&self.secret)))
    }
}

pub fn secret(bytes: &[u8]) -> Secret {
    Secret::new(bytes.to_vec()).expect("short enough")
}
