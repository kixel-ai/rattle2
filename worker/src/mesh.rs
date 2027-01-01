use crate::bell::Bell;
use crate::queue::{Receiver, Sender, queue};
use std::sync::Arc;
use std::time::Duration;
use worker::{Engine, Message};

/// What each worker keeps, and how much fits between two of them.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Config {
    /// How many of a track's newest groups a worker keeps.
    pub depth: u32,
    /// Bytes in a slab, which is also the most that a group can have.
    pub slab: u32,
    /// The most slabs a worker allocates.
    pub slabs: u32,
    /// How many messages fit in the queue from one worker to another, rounded up to a power of two and capped at 65,536.
    pub room: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            depth: 64,
            slab: 64 * 1024,
            slabs: 1024,
            room: 64,
        }
    }
}

/// A message, with the bytes of a group if it publishes one.
#[derive(Default)]
struct Parcel {
    message: Option<Message>,
    bytes: Vec<u8>,
}

/// Another worker, seen from this one.
struct Peer {
    number: u32,
    to: Sender<Parcel>,
    from: Receiver<Parcel>,
    bell: Arc<Bell>,
    /// Whether `to` was full before the engine had sent all.
    is_blocked: bool,
}

/// One worker: its engine, which nobody else can reach, and its ends of the queues.
pub struct Worker {
    /// Its tracks and readers. Call [`Worker::pump`] for the others to hear of a change.
    pub engine: Engine,
    peers: Vec<Peer>,
    bell: Arc<Bell>,
}

/// So many workers, with two queues between any two. Each goes to a thread of its own.
pub fn mesh(workers: u32, config: Config) -> Vec<Worker> {
    let mut all: Vec<Worker> = (0..workers)
        .map(|number| Worker {
            engine: Engine::new(number, workers, config.depth, config.slab, config.slabs),
            peers: Vec::new(),
            bell: Arc::default(),
        })
        .collect();
    let mut rest = all.as_mut_slice();
    let mut number: u32 = 0;
    while let Some((one, others)) = rest.split_first_mut() {
        for (other, theirs) in others.iter_mut().zip(number.saturating_add(1)..) {
            let (to, from) = queue(config.room);
            let (back, answers) = queue(config.room);
            one.peers.push(Peer {
                number: theirs,
                to,
                from: answers,
                bell: other.bell.clone(),
                is_blocked: false,
            });
            other.peers.push(Peer {
                number,
                to: back,
                from,
                bell: one.bell.clone(),
                is_blocked: false,
            });
        }
        number = number.saturating_add(1);
        rest = others;
    }
    all
}

impl Worker {
    /// Takes what the other workers sent, and sends what the engine has for them and what fits. Returns whether there was
    /// anything. It never waits.
    pub fn pump(&mut self) -> bool {
        let mut is_any = false;
        for peer in &mut self.peers {
            let mut is_taken = false;
            // No more than were there, or a fast sender would keep this worker here.
            for _ in 0..peer.from.len() {
                let engine = &mut self.engine;
                is_taken |= peer
                    .from
                    .pop_with(|it| {
                        if let Some(message) = it.message.take() {
                            engine.receive(peer.number, message, &it.bytes);
                        }
                    })
                    .is_some();
            }
            if is_taken {
                // It may wait for room.
                peer.bell.ring();
                is_any = true;
            }
        }
        for peer in &mut self.peers {
            let (mut is_sent, mut is_all) = (false, false);
            while peer.to.push_with(|it| {
                it.message = self.engine.send(peer.number, &mut it.bytes);
                is_all = it.message.is_none();
                !is_all
            }) {
                is_sent = true;
            }
            // Not whether it is full by now, or room made since then would go unnoticed.
            peer.is_blocked = !is_all;
            if is_sent {
                peer.bell.ring();
                is_any = true;
            }
        }
        is_any
    }

    /// Sleeps until another worker sent something or made room for more, or for `most`. Call it after a `pump` that had
    /// nothing to do, and once `engine.poll` has no reader.
    pub fn wait(&mut self, most: Duration) {
        let peers = &mut self.peers;
        self.bell.sleep(most, || {
            peers
                .iter_mut()
                .all(|it| it.from.is_empty() && !(it.is_blocked && it.to.has_room()))
        });
    }
}
