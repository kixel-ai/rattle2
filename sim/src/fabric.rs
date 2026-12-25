use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// In which order the packets of a link arrive, and what may become of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Order {
    /// In any, as over UDP. The state has only how many of each packet are on their way, so that it is the same whenever they were
    /// sent.
    Any,
    /// As they were sent, but for those that overtake others, which [`Faults::reorders`](crate::Faults::reorders) counts.
    Mostly,
    /// As they were sent, and nothing is lost or repeated while the link holds, as over a connection. Whoever loses one loses all
    /// that is on its way, and both ends are told.
    Reliable,
}

/// What is on its way one way.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Way<P: Ord> {
    Bag(BTreeMap<P, u8>),
    Queue(VecDeque<P>),
}

impl<P: Ord> Way<P> {
    /// How many there are to choose from.
    fn choices(&self) -> usize {
        match self {
            Way::Bag(all) => all.len(),
            Way::Queue(all) => all.len(),
        }
    }
}

/// What is on its way between nodes, and which links hold.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PacketFabric<P: Ord> {
    order: Order,
    /// By who sent it and to whom. None is empty.
    ways: BTreeMap<(usize, usize), Way<P>>,
    /// The links that don't hold, each with the lower node first.
    cut: BTreeSet<(usize, usize)>,
    /// The largest packet that arrives.
    limit: Option<usize>,
}

fn link(a: usize, b: usize) -> (usize, usize) {
    (a.min(b), a.max(b))
}

impl<P: Ord + Clone> PacketFabric<P> {
    /// With nothing on its way.
    pub fn new(order: Order) -> PacketFabric<P> {
        PacketFabric {
            order,
            ways: BTreeMap::new(),
            cut: BTreeSet::new(),
            limit: None,
        }
    }

    /// In which order packets arrive.
    pub fn order(&self) -> Order {
        self.order
    }

    /// Whether the link between two nodes holds.
    pub fn is_up(&self, a: usize, b: usize) -> bool {
        !self.cut.contains(&link(a, b))
    }

    /// The largest packet that still arrives, if there is an MTU black hole.
    pub fn limit(&self) -> Option<usize> {
        self.limit
    }

    /// Loses each packet above this size from now on. A reliable link has no packets to lose.
    pub fn black_hole(&mut self, limit: usize) {
        assert!(self.order != Order::Reliable, "a reliable link loses none");
        self.limit = Some(limit);
    }

    /// Sends a packet of `size` bytes, and says whether it is on its way. It is lost if the link is cut or it is too large.
    pub fn send(&mut self, from: usize, to: usize, packet: P, size: usize) -> bool {
        if !self.is_up(from, to) || self.limit.is_some_and(|it| size > it) {
            return false;
        }
        let order = self.order;
        let way = self.ways.entry((from, to)).or_insert_with(|| match order {
            Order::Any => Way::Bag(BTreeMap::new()),
            Order::Mostly | Order::Reliable => Way::Queue(VecDeque::new()),
        });
        match way {
            Way::Bag(all) => add(all, packet),
            Way::Queue(all) => all.push_back(packet),
        }
        true
    }

    /// Each way that has something, with how many packets there are to choose from. Equal ones are one choice.
    pub fn ways(&self) -> impl Iterator<Item = (usize, usize, usize)> + '_ {
        let all = self.ways.iter();
        all.map(|((from, to), way)| (*from, *to, way.choices()))
    }

    /// Whether nothing is on its way.
    pub fn is_empty(&self) -> bool {
        self.ways.is_empty()
    }

    /// One that is on its way.
    pub fn get(&self, from: usize, to: usize, nth: usize) -> Option<&P> {
        match self.ways.get(&(from, to))? {
            Way::Bag(all) => all.keys().nth(nth),
            Way::Queue(all) => all.get(nth),
        }
    }

    /// Takes one off its way.
    pub fn take(&mut self, from: usize, to: usize, nth: usize) -> Option<P> {
        let Entry::Occupied(mut entry) = self.ways.entry((from, to)) else {
            return None;
        };
        let packet = match entry.get_mut() {
            Way::Bag(all) => {
                let packet = all.keys().nth(nth)?.clone();
                let copies = all.get_mut(&packet).expect("it is there");
                *copies -= 1;
                if *copies == 0 {
                    all.remove(&packet);
                }
                packet
            }
            Way::Queue(all) => all.remove(nth)?,
        };
        if entry.get().choices() == 0 {
            entry.remove();
        }
        Some(packet)
    }

    /// Has one arrive once more. Says whether it is there.
    pub fn duplicate(&mut self, from: usize, to: usize, nth: usize) -> bool {
        let Some(packet) = self.get(from, to, nth).cloned() else {
            return false;
        };
        match self.ways.get_mut(&(from, to)).expect("it has one") {
            Way::Bag(all) => add(all, packet),
            Way::Queue(all) => all.push_back(packet),
        }
        true
    }

    /// Cuts a link, and loses all that is on its way there.
    pub fn cut(&mut self, a: usize, b: usize) {
        self.cut.insert(link(a, b));
        self.lose(a, b);
    }

    /// The link holds again.
    pub fn heal(&mut self, a: usize, b: usize) {
        self.cut.remove(&link(a, b));
    }

    /// Loses all that is on its way between two nodes.
    pub fn lose(&mut self, a: usize, b: usize) {
        self.ways.remove(&(a, b));
        self.ways.remove(&(b, a));
    }

    /// Loses all that is on its way to a node.
    pub fn lose_to(&mut self, node: usize) {
        self.ways.retain(|(_, to), _| *to != node);
    }
}

fn add<P: Ord>(all: &mut BTreeMap<P, u8>, packet: P) {
    let copies = all.entry(packet).or_insert(0);
    *copies = copies
        .checked_add(1)
        .expect("at most 255 equal packets are on their way");
}

#[cfg(test)]
mod test;
