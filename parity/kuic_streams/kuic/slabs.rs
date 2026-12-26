//! What the port's slabs take for the bytes of a stream, so that `kuic` counts them too. It follows the offsets alone, and is
//! written apart from `rattle/slab_store`, whose own count it checks.

use std::collections::VecDeque;

const LARGEST: u64 = 4096;
const SMALLEST: u64 = 64;

/// A slab with bytes that the peer doesn't have.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Slab {
    size: u64,
    used: u64,
    /// The offset behind its last byte.
    end: u64,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Hash)]
pub(super) struct Slabs {
    held: VecDeque<Slab>,
    /// The one that was filled last, if none of its bytes is needed any more.
    empty: Option<u64>,
    /// Another that is kept for the next bytes.
    spare: Option<u64>,
    /// What those in `held` take together.
    total: u64,
}

impl Slabs {
    pub(super) fn write(&mut self, start: u64, end: u64) {
        // As large as the stream so far.
        let size = end.clamp(SMALLEST, LARGEST);
        let mut at = start;
        while at < end {
            let has_room = self.held.back().is_some_and(|last| last.used < last.size);
            if !has_room {
                let size = match self.empty.take() {
                    Some(empty) => empty,
                    None => {
                        // It is used again, or makes room for a larger one.
                        self.spare = None;
                        size
                    }
                };
                self.total += size;
                self.held.push_back(Slab {
                    size,
                    used: 0,
                    end: at,
                });
            }
            let last = self.held.back_mut().expect("one was added");
            let count = (last.size - last.used).min(end - at);
            last.used += count;
            at += count;
            last.end = at;
        }
    }

    /// The peer has all before `acked`.
    pub(super) fn ack(&mut self, acked: u64) {
        while let Some(first) = self.held.front()
            && first.end <= acked
        {
            let size = first.size;
            self.total -= size;
            self.held.pop_front();
            if self.empty.is_some() {
                continue;
            }
            if self.held.is_empty() {
                self.empty = Some(size);
                self.spare = None;
            } else {
                self.spare = Some(size);
            }
        }
    }

    /// The stream ends at `end` now, and nothing is written any more.
    pub(super) fn cut(&mut self, end: u64) {
        while let Some(last) = self.held.back_mut() {
            if last.end <= end {
                return;
            }
            if last.end - last.used < end {
                last.used -= last.end - end;
                last.end = end;
                return;
            }
            if self.empty.is_none() {
                self.empty = Some(last.size);
                self.spare = None;
            }
            self.total -= last.size;
            self.held.pop_back();
        }
    }

    pub(super) fn heap(&self) -> u64 {
        if self.held.is_empty() {
            return 0;
        }
        self.total + self.empty.unwrap_or(0) + self.spare.unwrap_or(0)
    }
}
