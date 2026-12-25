/// How often a fault may still happen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Budget {
    /// This many times.
    Times(u32),
    /// As often as the adversary likes, which leaves the state as it is.
    Unlimited,
}

impl Budget {
    /// It never happens.
    pub const NONE: Budget = Budget::Times(0);

    /// Whether it may happen again.
    pub fn is_left(self) -> bool {
        self != Budget::NONE
    }

    pub(crate) fn spend(&mut self) {
        if let Budget::Times(left) = self {
            *left = left.checked_sub(1).expect("some are left");
        }
    }
}

/// What an adversary may do to a world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Faults {
    /// Packets that are lost.
    pub drops: Budget,
    /// Packets that arrive once more.
    pub duplicates: Budget,
    /// Packets that overtake others, with [`Order::Mostly`](crate::Order::Mostly).
    pub reorders: Budget,
    /// Links that are cut until they heal.
    pub cuts: Budget,
    /// Timers that fire while something is on its way or somebody has something to do.
    pub early: Budget,
    /// Nodes that run out of memory for a while.
    pub ooms: Budget,
    /// Nodes that are asked to go.
    pub drains: Budget,
    /// Processes that are killed.
    pub kills: Budget,
    /// From some time on, no packet above this size arrives, and nobody is told: an MTU black hole.
    pub black_hole: Option<usize>,
}

impl Faults {
    /// All goes well.
    pub const NONE: Faults = Faults {
        drops: Budget::NONE,
        duplicates: Budget::NONE,
        reorders: Budget::NONE,
        cuts: Budget::NONE,
        early: Budget::NONE,
        ooms: Budget::NONE,
        drains: Budget::NONE,
        kills: Budget::NONE,
        black_hole: None,
    };
}
