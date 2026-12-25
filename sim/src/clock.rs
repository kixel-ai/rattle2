/// The clock of each node, which differ by at most `max_skew`. Time only passes by jumping to the next deadline, or by
/// [`Self::pass`]. A world whose nodes can [rebase](crate::Node::rebase) keeps the slowest clock at 0, so that timers which start
/// again and again come back to states that were there before.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RelativeClock {
    clocks: Vec<u64>,
    max_skew: u64,
}

impl RelativeClock {
    /// All clocks start at 0.
    pub fn new(nodes: usize, max_skew: u64) -> RelativeClock {
        RelativeClock {
            clocks: vec![0; nodes],
            max_skew,
        }
    }

    /// What this node's clock shows.
    pub fn now(&self, node: usize) -> u64 {
        self.clocks[node]
    }

    /// When the timer of a node fires, if it is the next one that can. The others then have to be at most `max_skew` behind, and
    /// none may miss its own deadline for that.
    pub fn next_fire(&self, node: usize, deadlines: &[Option<u64>]) -> Option<u64> {
        let at = deadlines[node]?.max(self.clocks[node]);
        let least = at.saturating_sub(self.max_skew);
        let is_next = (deadlines.iter().zip(&self.clocks).enumerate())
            .filter(|(other, _)| *other != node)
            .all(|(_, (deadline, now))| *now >= least || deadline.is_none_or(|it| it >= least));
        is_next.then_some(at)
    }

    /// This node's clock shows `at`, and no other is too far behind.
    pub fn reach(&mut self, node: usize, at: u64) {
        let least = at.saturating_sub(self.max_skew);
        for it in &mut self.clocks {
            *it = (*it).max(least);
        }
        self.clocks[node] = self.clocks[node].max(at);
    }

    /// How long nobody has a deadline. `None` if there is none.
    pub fn until_next(&self, deadlines: &[Option<u64>]) -> Option<u64> {
        let left = deadlines.iter().zip(&self.clocks);
        left.filter_map(|(deadline, now)| Some((*deadline)?.saturating_sub(*now)))
            .min()
    }

    /// Time passes for all.
    pub fn pass(&mut self, by: u64) {
        for it in &mut self.clocks {
            *it = it.checked_add(by).expect("time ends after 584 years");
        }
    }

    /// Takes from all what the slowest shows, and says how much.
    pub fn rebase(&mut self) -> u64 {
        let least = self.clocks.iter().copied().min().unwrap_or(0);
        for it in &mut self.clocks {
            *it -= least;
        }
        least
    }
}

#[cfg(test)]
mod test;
