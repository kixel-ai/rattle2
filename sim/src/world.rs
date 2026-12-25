use crate::{
    Budget, CrashRestart, Env, Faults, Input, Life, Node, Order, Packet, PacketFabric, Random,
    Refused, RelativeClock, Sent,
};

/// What can happen in a world. Nodes and packets have numbers, so that a part of a trace still means something without the rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Event<A> {
    /// A node does something by itself.
    Act(usize, A),
    /// A packet arrives, the `nth` of those that are on that way.
    Deliver { from: usize, to: usize, nth: usize },
    /// It is lost.
    Drop { from: usize, to: usize, nth: usize },
    /// It will arrive once more.
    Duplicate { from: usize, to: usize, nth: usize },
    /// The clock of a node jumps to its deadline, unless it is there, and the timer fires.
    FireTimer(usize),
    /// Time passes for all, but no deadline. To come to one while something goes on takes [`Faults::early`]. Only [`Seeded`](crate::Seeded) does it.
    Pass(u64),
    /// A link is cut.
    Cut(usize, usize),
    /// It holds again.
    Heal(usize, usize),
    /// No packet above the size in [`Faults::black_hole`] arrives any more.
    MtuBlackHole,
    /// A node has no memory from now on.
    InjectOom(usize),
    /// It has some again.
    ClearOom(usize),
    /// A node is asked to go.
    Drain(usize),
    /// A process is killed.
    KillProcess(usize),
    /// A killed process gets its successor.
    Spawn(usize),
}

/// Some nodes with all that is between them. Both engines go through its states by [`Self::step`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct World<N: Node> {
    pub(crate) nodes: Vec<N>,
    pub(crate) fabric: PacketFabric<N::Packet>,
    clock: RelativeClock,
    processes: CrashRestart,
    is_starved: Vec<bool>,
    /// Those that may be cut, each with the lower node first.
    links: Vec<(usize, usize)>,
    /// What the adversary has left.
    faults: Faults,
}

impl<N: Node> World<N> {
    /// Each node has a link to each other.
    pub fn new(nodes: Vec<N>, order: Order, faults: Faults) -> World<N> {
        let count = nodes.len();
        let links = (0..count).flat_map(|a| (a + 1..count).map(move |b| (a, b)));
        let links = links.collect();
        assert!(
            order != Order::Reliable
                || [faults.drops, faults.duplicates] == [Budget::NONE; 2]
                    && faults.black_hole.is_none(),
            "a reliable link loses and repeats nothing"
        );
        let mut world = World {
            nodes,
            fabric: PacketFabric::new(order),
            clock: RelativeClock::new(count, 0),
            processes: CrashRestart::new(count),
            is_starved: vec![false; count],
            links,
            faults,
        };
        for node in 0..count {
            world.carry(node);
        }
        world
    }

    /// Clocks may differ by this much.
    pub fn with_skew(mut self, max_skew: u64) -> World<N> {
        self.clock = RelativeClock::new(self.nodes.len(), max_skew);
        self
    }

    /// Only these links are there. Nothing may be sent between others.
    pub fn with_links(mut self, links: &[(usize, usize)]) -> World<N> {
        self.links = links.iter().map(|(a, b)| (*a.min(b), *a.max(b))).collect();
        self
    }

    /// The nodes.
    pub fn nodes(&self) -> &[N] {
        &self.nodes
    }

    /// What is on its way.
    pub fn fabric(&self) -> &PacketFabric<N::Packet> {
        &self.fabric
    }

    /// All clocks.
    pub fn clock(&self) -> &RelativeClock {
        &self.clock
    }

    /// Which processes run.
    pub fn processes(&self) -> &CrashRestart {
        &self.processes
    }

    /// How often each fault may still happen.
    pub fn faults(&self) -> &Faults {
        &self.faults
    }

    /// Whether a node has no memory.
    pub fn is_starved(&self, node: usize) -> bool {
        self.is_starved[node]
    }

    fn deadlines(&self) -> Vec<Option<u64>> {
        let all = self.nodes.iter().enumerate();
        // Nobody waits for the timer of a process that is gone.
        all.map(|(it, node)| {
            if self.processes.is_up(it) {
                node.next_deadline()
            } else {
                None
            }
        })
        .collect()
    }

    fn owes(&self, node: usize) -> bool {
        let mut all = Vec::new();
        if self.processes.is_up(node) {
            self.nodes[node].actions(&mut all);
        }
        all.iter().any(|it| self.nodes[node].is_owed(it))
    }

    /// Whether nothing is on its way and nobody has something to do, so that only time goes on.
    pub fn is_still(&self) -> bool {
        self.fabric.is_empty() && !(0..self.nodes.len()).any(|it| self.owes(it))
    }

    /// When a node's timer fires, and whether that is early.
    pub(crate) fn fires(&self, node: usize) -> Option<(u64, bool)> {
        let at = self.clock.next_fire(node, &self.deadlines())?;
        let is_due = at <= self.clock.now(node);
        Some((at, !is_due && !self.is_still()))
    }

    /// How long nobody has a deadline.
    pub(crate) fn until_next(&self) -> Option<u64> {
        self.clock.until_next(&self.deadlines())
    }

    /// Whether an event is one that happens at some time while it can, and no fault or choice.
    pub fn is_owed(&self, event: &Event<N::Action>) -> bool {
        match event {
            Event::Act(node, action) => self.nodes[*node].is_owed(action),
            Event::FireTimer(node) => self.fires(*node).is_some_and(|(_, is_early)| !is_early),
            Event::Deliver { nth, .. } => !self.overtakes(*nth),
            Event::Heal(..) | Event::ClearOom(_) | Event::Spawn(_) => true,
            _ => false,
        }
    }

    fn overtakes(&self, nth: usize) -> bool {
        self.fabric.order() != Order::Any && nth > 0
    }

    /// Whether anything that is [owed](Self::is_owed) can happen.
    pub fn goes_on(&self) -> bool {
        let nodes = 0..self.nodes.len();
        !self.is_still()
            || nodes.clone().any(|it| {
                self.is_starved[it] || !self.processes.is_up(it) && self.has_successor(it)
            })
            // Another may fire before it.
            || nodes.zip(self.deadlines()).any(|(it, deadline)| {
                deadline.is_some() && self.nodes[it].is_timer_owed()
            })
            || (self.links.iter()).any(|(a, b)| !self.fabric.is_up(*a, *b))
    }

    fn has_successor(&self, node: usize) -> bool {
        self.nodes[node].successor().is_some()
    }

    /// What is wrong if nothing goes on now.
    pub fn quiet(&self) -> Result<(), &'static str> {
        let all = self.nodes.iter().enumerate();
        all.filter(|(it, _)| self.processes.is_up(*it))
            .try_for_each(|(_, it)| it.quiet())
    }

    /// Whether nothing goes on and nothing is left undone.
    pub fn is_settled(&self) -> bool {
        !self.goes_on() && self.quiet().is_ok()
    }

    /// The first rule that is broken in this state.
    pub fn rules(&self) -> Result<(), &'static str> {
        for node in &self.nodes {
            node.invariant()?;
        }
        let seen: Vec<_> = self.nodes.iter().map(Node::seen).collect();
        N::together(&seen)
    }

    /// All that may happen but [`Event::Pass`], with some that [`Self::step`] refuses.
    pub fn events(&self, out: &mut Vec<Event<N::Action>>) {
        for (index, node) in self.nodes.iter().enumerate() {
            if self.processes.is_up(index) {
                let mut actions = Vec::new();
                node.actions(&mut actions);
                out.extend(actions.into_iter().map(|it| Event::Act(index, it)));
            }
        }
        for (from, to, count) in self.fabric.ways() {
            for nth in 0..count {
                out.push(Event::Deliver { from, to, nth });
                out.push(Event::Drop { from, to, nth });
                out.push(Event::Duplicate { from, to, nth });
            }
        }
        out.extend((0..self.nodes.len()).map(Event::FireTimer));
        self.others(out);
    }

    /// What no node or packet does.
    pub(crate) fn others(&self, out: &mut Vec<Event<N::Action>>) {
        for (a, b) in &self.links {
            out.extend([Event::Cut(*a, *b), Event::Heal(*a, *b)]);
        }
        out.push(Event::MtuBlackHole);
        for node in 0..self.nodes.len() {
            out.extend([
                Event::InjectOom(node),
                Event::ClearOom(node),
                Event::Drain(node),
                Event::KillProcess(node),
                Event::Spawn(node),
            ]);
        }
    }

    /// Has something happen, or refuses it and changes nothing.
    pub fn step(&mut self, event: Event<N::Action>) -> Result<(), Refused> {
        let need = |is: bool| is.then_some(()).ok_or(Refused);
        match event {
            Event::Act(node, action) => self.tell(node, Input::Act(action))?,
            Event::Deliver { from, to, nth } => {
                let overtakes = self.overtakes(nth);
                need(!overtakes || self.is_mostly() && self.faults.reorders.is_left())?;
                let packet = self.fabric.take(from, to, nth).ok_or(Refused)?;
                if overtakes {
                    self.faults.reorders.spend();
                }
                // Whatever a node doesn't take is gone.
                let _ = self.tell(to, Input::Packet { from, packet });
            }
            Event::Drop { from, to, nth } => {
                need(self.faults.drops.is_left())?;
                self.fabric.take(from, to, nth).ok_or(Refused)?;
                self.faults.drops.spend();
            }
            Event::Duplicate { from, to, nth } => {
                need(self.faults.duplicates.is_left())?;
                need(self.fabric.duplicate(from, to, nth))?;
                self.faults.duplicates.spend();
            }
            Event::FireTimer(node) => {
                let (at, is_early) = self.fires(node).ok_or(Refused)?;
                need(!is_early || self.faults.early.is_left())?;
                let before = self.clock.clone();
                self.clock.reach(node, at);
                if self.tell(node, Input::Timer).is_err() {
                    self.clock = before;
                    return Err(Refused);
                }
                if is_early {
                    self.faults.early.spend();
                }
                self.rebase();
            }
            Event::Pass(by) => {
                let next = self.until_next();
                need(by > 0 && next.is_none_or(|it| by <= it))?;
                let is_early = next == Some(by) && !self.is_still();
                need(!is_early || self.faults.early.is_left())?;
                if is_early {
                    self.faults.early.spend();
                }
                self.clock.pass(by);
                self.rebase();
            }
            Event::Cut(a, b) => {
                need(self.faults.cuts.is_left() && self.fabric.is_up(a, b))?;
                self.faults.cuts.spend();
                self.fabric.cut(a, b);
                self.told_of_link(a, b, Input::Disconnected);
            }
            Event::Heal(a, b) => {
                need(!self.fabric.is_up(a, b))?;
                self.fabric.heal(a, b);
                self.told_of_link(a, b, Input::Connected);
            }
            Event::MtuBlackHole => {
                let limit = self.faults.black_hole.take().ok_or(Refused)?;
                self.fabric.black_hole(limit);
            }
            Event::InjectOom(node) => {
                need(self.faults.ooms.is_left() && !self.is_starved[node])?;
                need(self.processes.is_up(node))?;
                self.faults.ooms.spend();
                self.is_starved[node] = true;
            }
            Event::ClearOom(node) => {
                need(self.is_starved[node])?;
                self.is_starved[node] = false;
                let _ = self.tell(node, Input::Memory);
            }
            Event::Drain(node) => {
                need(self.faults.drains.is_left())?;
                need(self.processes.life(node) == Life::Up)?;
                self.tell(node, Input::Drain)?;
                self.faults.drains.spend();
                self.processes.drain(node);
            }
            Event::KillProcess(node) => {
                need(self.faults.kills.is_left() && self.processes.is_up(node))?;
                self.faults.kills.spend();
                self.processes.kill(node);
                self.is_starved[node] = false;
                self.fabric.lose_to(node);
                if self.fabric.order() == Order::Reliable {
                    // Datagrams outlive who sent them, and a connection doesn't.
                    (0..self.nodes.len()).for_each(|it| self.fabric.lose(it, node));
                }
                for other in self.peers(node) {
                    self.told_of_peer(other, node, Input::Disconnected);
                }
            }
            Event::Spawn(node) => {
                need(!self.processes.is_up(node))?;
                self.nodes[node] = self.nodes[node].successor().ok_or(Refused)?;
                self.processes.spawn(node);
                self.carry(node);
                for other in self.peers(node) {
                    self.told_of_link(node, other, Input::Connected);
                }
            }
        }
        Ok(())
    }

    fn is_mostly(&self) -> bool {
        self.fabric.order() == Order::Mostly
    }

    fn peers(&self, node: usize) -> Vec<usize> {
        let all = self.links.iter();
        all.filter(|(a, b)| self.fabric.is_up(*a, *b))
            .filter_map(|(a, b)| match node {
                _ if *a == node => Some(*b),
                _ if *b == node => Some(*a),
                _ => None,
            })
            .collect()
    }

    fn told_of_link(
        &mut self,
        a: usize,
        b: usize,
        input: fn(usize) -> Input<N::Action, N::Packet>,
    ) {
        if self.processes.is_up(a) && self.processes.is_up(b) {
            self.told_of_peer(a, b, input);
            self.told_of_peer(b, a, input);
        }
    }

    /// Only a connection tells of its end.
    fn told_of_peer(
        &mut self,
        node: usize,
        peer: usize,
        input: fn(usize) -> Input<N::Action, N::Packet>,
    ) {
        if self.fabric.order() == Order::Reliable {
            // A node that doesn't care refuses it.
            let _ = self.tell(node, input(peer));
        }
    }

    fn rebase(&mut self) {
        if N::REBASES {
            let by = self.clock.rebase();
            if by > 0 {
                self.nodes.iter_mut().for_each(|it| it.rebase(by));
            }
        }
    }

    fn tell(&mut self, node: usize, input: Input<N::Action, N::Packet>) -> Result<(), Refused> {
        if !self.processes.is_up(node) {
            return Err(Refused);
        }
        let env = Env {
            now: self.clock.now(node),
            is_starved: self.is_starved[node],
        };
        self.nodes[node].step(input, &env)?;
        self.carry(node);
        Ok(())
    }

    /// Takes what a node has ready to send.
    fn carry(&mut self, from: usize) {
        while let Some(Sent { to, packet }) = self.nodes[from].poll_out() {
            let link = (from.min(to), from.max(to));
            assert!(
                self.links.contains(&link),
                "{from} has no link to {to}, and sent {packet:?}"
            );
            if self.processes.is_up(to) {
                let size = packet.size();
                self.fabric.send(from, to, packet, size);
            }
        }
    }

    /// Something for a random schedule, which may be refused.
    pub(crate) fn sample(&self, node: usize, random: &mut Random) -> Option<Event<N::Action>> {
        if !self.processes.is_up(node) {
            return None;
        }
        Some(Event::Act(node, self.nodes[node].sample(random)?))
    }
}
