use crate::Random;
use std::fmt::Debug;
use std::hash::Hash;

/// The node or the network can't do that now. Nothing changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused;

/// What nodes send each other. The bytes of a large one are best in an `Arc`, as each state of a search has all that is on its way.
/// A time in it has to be relative, as [`Node::rebase`] doesn't reach it.
pub trait Packet: Clone + Debug + Ord + Hash {
    /// Its bytes on the path, for an MTU black hole.
    fn size(&self) -> usize;
}

/// A packet, and to whom it goes.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Sent<P> {
    /// The number of the node in its world.
    pub to: usize,
    /// What it gets.
    pub packet: P,
}

/// What a node is told.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Input<A, P> {
    /// It or its application does what [`Node::actions`] offered.
    Act(A),
    /// Something arrived.
    Packet {
        /// Who sent it.
        from: usize,
        /// What it is.
        packet: P,
    },
    /// Its [deadline](Node::next_deadline) came.
    Timer,
    /// It has memory again. One that tries again by itself refuses it.
    Memory,
    /// It should go, as before a restart. One that can't be asked refuses it.
    Drain,
    /// A [reliable](crate::Order::Reliable) link holds again. All do at the start, of which nobody is told.
    Connected(usize),
    /// A reliable link was cut, or its other end was killed. What was on its way is lost.
    Disconnected(usize),
}

/// What holds during a call.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Env {
    /// What the node's clock shows.
    pub now: u64,
    /// Whether the node has no memory.
    pub is_starved: bool,
}

impl Env {
    /// Does something that may take memory and never aborts without. There is none if the node is starved, which needs
    /// [`FaultAlloc`](crate::FaultAlloc).
    pub fn fallible<T>(&self, act: impl FnOnce() -> T) -> T {
        if self.is_starved {
            crate::starved(act).0
        } else {
            act()
        }
    }
}

/// An endpoint with its application, or one of more parts. It has to be a function of its inputs: no clock, thread or random number
/// of its own.
pub trait Node: Sized {
    /// What it or its application can do by itself, such as to write, to read or to send the next packet.
    type Action: Clone + Debug + Eq + Hash;
    /// What it sends.
    type Packet: Packet;
    /// What the rules between nodes, and a test, want to know of it.
    type Seen: Clone + Debug + Eq + Hash;

    /// Whether [`Self::rebase`] does something, so that a search with timers which start again and again ends.
    const REBASES: bool = false;

    /// All that it can do now. Whatever changes nothing has to be left out or refused, or nothing would ever come to rest.
    fn actions(&self, out: &mut Vec<Self::Action>);

    /// One of those for a random schedule, which may be of more kinds, such as of any size.
    fn sample(&self, random: &mut Random) -> Option<Self::Action> {
        let mut all = Vec::new();
        self.actions(&mut all);
        random.pick(&all).cloned()
    }

    /// Whether it does that at some time if it can. Otherwise it is only a choice, such as to give up.
    fn is_owed(&self, _action: &Self::Action) -> bool {
        true
    }

    /// Goes on. If it refuses, it has to be as before.
    fn step(&mut self, input: Input<Self::Action, Self::Packet>, env: &Env) -> Result<(), Refused>;

    /// The next packet that is ready. The world asks until there is none, after each step.
    fn poll_out(&mut self) -> Option<Sent<Self::Packet>>;

    /// When it wants [`Input::Timer`], by its own clock.
    fn next_deadline(&self) -> Option<u64>;

    /// Whether something is undone until its timer fires. It isn't if the timer only starts again and again, as one that keeps a
    /// connection alive.
    fn is_timer_owed(&self) -> bool {
        true
    }

    /// Takes this from all times that it holds. One that is past may stop at 0, as while the node was down.
    fn rebase(&mut self, _by: u64) {}

    /// What takes its place once it was killed, with what it left on disk. Without any it stays down.
    fn successor(&self) -> Option<Self> {
        None
    }

    /// What others may know of it.
    fn seen(&self) -> Self::Seen;

    /// The rules that it keeps in each state, naming the first that is broken.
    fn invariant(&self) -> Result<(), &'static str>;

    /// The rules between all nodes of a world in each state.
    fn together(_all: &[Self::Seen]) -> Result<(), &'static str> {
        Ok(())
    }

    /// What it may not leave undone once nothing goes on by itself.
    fn quiet(&self) -> Result<(), &'static str>;
}
