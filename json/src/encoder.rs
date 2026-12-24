//! Which frames to send.

use moq_json::{Kind, Offer};
use serde::Serialize;

use crate::block::Block;
use crate::{Error, Value, write};

/// The largest block that the core takes.
pub(crate) const MAX_BLOCK: usize = 1 << 30;

/// How an [`Encoder`] groups its frames.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Config {
    /// Whether to send merge patches. Without them, each value is a snapshot in a group of its own.
    pub deltas: bool,
    /// The most bytes of text in a group. It is 32 MiB, and no more than that.
    pub max_group_bytes: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            deltas: true,
            max_group_bytes: u64::MAX,
        }
    }
}

/// Turns the values of a track into the frames that bring its readers to them.
pub struct Encoder {
    core: moq_json::Encoder,
    block: Block,
    keys: String,
    text: Vec<u8>,
}

/// A frame to send, and then to [commit](Self::commit).
///
/// If it is dropped instead, it counts as lost, so the next frame is a snapshot.
#[must_use = "a frame that isn't committed counts as lost"]
pub struct Frame<'a> {
    encoder: &'a mut Encoder,
    is_snapshot: bool,
}

impl Encoder {
    pub fn new(config: Config) -> Self {
        Self {
            core: moq_json::Encoder::new(config.max_group_bytes, config.deltas),
            block: Block::default(),
            keys: String::new(),
            text: Vec::new(),
        }
    }

    /// Gives the frame for the next value, or nothing if it is the last one. A value that is refused changes nothing.
    pub fn update<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<Option<Frame<'_>>, Error> {
        let Self {
            core, block, keys, ..
        } = self;
        let block = block.value(MAX_BLOCK, |block, place| {
            write::value(block, place, keys, value)
        })?;
        match core.update(block)? {
            Some(kind) => self.stage(kind),
            None => Ok(None),
        }
    }

    /// Gives the last value again, as a snapshot for a reader who wants a new group. There is none before the first value.
    pub fn restate(&mut self) -> Result<Option<Frame<'_>>, Error> {
        if !self.core.restate() {
            return Ok(None);
        }
        self.stage(Kind::Snapshot)
    }

    /// Writes the text of the staged frame, or of a snapshot if its group has no room for a delta.
    fn stage(&mut self, mut kind: Kind) -> Result<Option<Frame<'_>>, Error> {
        loop {
            let Some(frame) = self.core.frame() else {
                return Ok(None);
            };
            self.text.clear();
            serde_json::to_writer(&mut self.text, &Value(frame))?;
            match self.core.offer(self.text.len() as u64) {
                Offer::Send => {
                    return Ok(Some(Frame {
                        encoder: self,
                        is_snapshot: matches!(kind, Kind::Snapshot),
                    }));
                }
                Offer::Instead => kind = Kind::Snapshot,
                Offer::TooLarge => return Err(Error::TooLarge),
                Offer::Nothing => return Ok(None),
            }
        }
    }

    /// Has the next frame be a snapshot, for when its group ends.
    pub fn reset(&mut self) {
        self.core.reset();
    }

    /// The last value that was committed.
    pub fn value(&self) -> Option<Value<'_>> {
        self.core.value().map(Value)
    }
}

impl Frame<'_> {
    /// Whether it is a whole value, which starts a group. Otherwise it is a merge patch, for the group of the last frame.
    pub fn is_snapshot(&self) -> bool {
        self.is_snapshot
    }

    /// Its JSON.
    pub fn text(&self) -> &[u8] {
        &self.encoder.text
    }

    /// Says that it was sent.
    pub fn commit(self) {
        // Then there is nothing for `drop` to reset.
        self.encoder.core.commit();
    }
}

impl Drop for Frame<'_> {
    fn drop(&mut self) {
        if self.encoder.core.frame().is_some() {
            self.encoder.core.reset();
        }
    }
}
