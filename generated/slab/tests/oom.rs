//! That a store whose memory runs out at any time says so, keeps what its readers have, and goes on once there is some again. Its
//! `specs/Allows.antt` has Rattle check that it never aborts, and this has the allocator of Rust refuse it. It tries random calls and,
//! with `klaw`, all orders of a few.

use sim::{Budget, Env, FaultAlloc, Faults, Input, Node, Order, Packet, Random, Refused};
use sim::{Schedule, Seeded, Sent, World, held};
use slab::{SliceRef, StreamSlab};

#[global_allocator]
static HEAP: FaultAlloc = FaultAlloc;

const SIZE: u32 = 8;
const LIMIT: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Act {
    /// Publishes so many bytes, in one piece or as many as fit.
    Append(u8, bool),
    /// A reader gives its piece back.
    Release(usize),
    Trim,
}

/// It has no peer.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Never {}

impl Packet for Never {
    fn size(&self) -> usize {
        match *self {}
    }
}

/// A store with its readers.
struct Store {
    it: StreamSlab,
    pieces: Vec<(SliceRef, Vec<u8>)>,
    /// How many more pieces there will be.
    left: u32,
    next: u8,
    was_short: bool,
    /// It got no room, and tries again once that may be there.
    waits: bool,
    broken: Option<&'static str>,
}

const SHORT: &str = "it only refuses for want of memory or slabs";
const KEPT: &str = "a reader has what was published";
const FREED: &str = "it frees what nobody reads";

impl Store {
    fn new(left: u32) -> Store {
        Store {
            it: StreamSlab::new(SIZE, LIMIT),
            pieces: Vec::new(),
            left,
            next: 0,
            was_short: false,
            waits: false,
            broken: None,
        }
    }
}

impl Node for Store {
    type Action = Act;
    type Packet = Never;
    /// Whether it ever was without memory, and how many pieces have readers.
    type Seen = (bool, usize);

    fn actions(&self, out: &mut Vec<Act>) {
        if self.left > 0 && !self.waits {
            out.extend([Act::Append(5, true), Act::Append(5, false)]);
        }
        out.extend((0..self.pieces.len()).map(Act::Release));
        if self.left == 0 && self.pieces.is_empty() && self.it.allocated() > 0 {
            out.push(Act::Trim);
        }
    }

    fn sample(&self, random: &mut Random) -> Option<Act> {
        Some(match random.below(5) {
            0 => Act::Trim,
            1 | 2 if !self.pieces.is_empty() => {
                Act::Release(random.below(self.pieces.len() as u64) as usize)
            }
            _ => Act::Append(1 + random.below(SIZE.into()) as u8, random.one_in(2)),
        })
    }

    fn step(&mut self, input: Input<Act, Never>, env: &Env) -> Result<(), Refused> {
        let act = match input {
            Input::Act(act) => act,
            Input::Memory if self.waits => {
                self.waits = false;
                return Ok(());
            }
            _ => return Err(Refused),
        };
        match act {
            Act::Append(count, is_whole) => {
                self.left = self.left.checked_sub(1).ok_or(Refused)?;
                let bytes: Vec<u8> = (0..count).map(|it| self.next.wrapping_add(it)).collect();
                let it = &mut self.it;
                let piece = env.fallible(|| match is_whole {
                    true => it.append_whole(&bytes),
                    false => it.append(&bytes),
                });
                match piece {
                    Some(piece) => {
                        let kept = bytes[..piece.len() as usize].to_vec();
                        self.next = self.next.wrapping_add(count);
                        self.pieces.push((piece, kept));
                    }
                    None => {
                        // Each slab that is in use has one reader at least.
                        let is_full = self.pieces.len() >= LIMIT as usize;
                        self.was_short |= env.is_starved;
                        if !env.is_starved && !is_full {
                            self.broken = Some(SHORT);
                        }
                        // It comes again.
                        self.left += 1;
                        self.waits = true;
                    }
                }
            }
            Act::Release(nth) => {
                if nth >= self.pieces.len() {
                    return Err(Refused);
                }
                let (piece, _) = self.pieces.remove(nth);
                self.waits = false;
                let it = &mut self.it;
                env.fallible(|| it.release(piece));
            }
            Act::Trim => {
                let it = &mut self.it;
                env.fallible(|| it.trim());
                if self.pieces.is_empty() && self.it.allocated() != 0 {
                    self.broken = Some(FREED);
                }
            }
        }
        let mut pieces = self.pieces.iter();
        if !pieces.all(|(piece, kept)| self.it.get(piece) == Some(&kept[..])) {
            self.broken = Some(KEPT);
        }
        Ok(())
    }

    fn poll_out(&mut self) -> Option<Sent<Never>> {
        None
    }

    fn next_deadline(&self) -> Option<u64> {
        None
    }

    fn seen(&self) -> (bool, usize) {
        (self.was_short, self.pieces.len())
    }

    fn invariant(&self) -> Result<(), &'static str> {
        self.broken.map_or(Ok(()), Err)
    }

    fn quiet(&self) -> Result<(), &'static str> {
        match self.left == 0 && self.it.allocated() == 0 {
            true => Ok(()),
            false => Err("all is published, read and freed"),
        }
    }
}

const FAULTS: Faults = Faults {
    ooms: Budget::Unlimited,
    ..Faults::NONE
};

#[test]
fn it_goes_on_after_it_had_no_memory() {
    let schedule = Schedule {
        steps: 2000,
        settle: 20_000,
        trouble: 0,
        rare: 10,
        tick: 0,
        shrinks: 1000,
    };
    let make = |_| World::new(vec![Store::new(300)], Order::Any, FAULTS);
    let seeded = Seeded::new(schedule, make);
    let mut short = 0;
    // What the first run leaves is of the harness.
    let mut before = None;
    for seed in 0..if cfg!(miri) { 2 } else { 100 } {
        let world = seeded.run(seed).unwrap_or_else(|it| panic!("{it}"));
        short += u32::from(world.nodes()[0].was_short);
        drop(world);
        assert_eq!(*before.get_or_insert(held()), held(), "seed {seed} leaks");
    }
    assert!(short > 0);
}

#[cfg(all(target_pointer_width = "64", not(miri)))]
mod exhaustive {
    use super::*;
    use sim::{Recipe, Replayed, Told};

    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    struct Pieces(u32);

    impl Recipe for Pieces {
        type Node = Store;
        type Key = Vec<Told<Pieces>>;

        fn make(&self) -> Store {
            Store::new(self.0)
        }

        fn key(&self, told: &[Told<Pieces>]) -> Vec<Told<Pieces>> {
            told.to_vec()
        }
    }

    #[test]
    fn every_order_of_a_few_calls_goes_on() {
        let faults = Faults {
            ooms: Budget::Times(1),
            ..Faults::NONE
        };
        let world = World::new(vec![Replayed::new(Pieces(3))], Order::Any, faults);
        let checked = klaw::checker(world)
            .audit()
            .cover("it has none while a reader has a piece", |it, _| {
                it.is_starved(0) && it.nodes()[0].seen() == (true, 1)
            })
            .cover("all is freed after it had none", |it, quiet| {
                quiet && it.nodes()[0].seen() == (true, 0)
            })
            .check();
        checked.unwrap_or_else(|it| panic!("{it}"));
    }
}
