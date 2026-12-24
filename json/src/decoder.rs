//! What a reader makes of the frames.

use crate::block::Block;
use crate::{Error, Value, text};

/// Has the value of a track after each of its frames.
pub struct Decoder {
    core: moq_json::Decoder,
    block: Block,
    max_block: usize,
}

impl Decoder {
    /// The value has at most `max_block` bytes as this holds it, which bounds all of its memory. That is 8 for each value in it,
    /// 8 more for a number, and the keys and strings, so at most 8 for each byte of the value's text and 8 more. In
    /// moq-json, `max_size` counts the text.
    pub fn new(max_block: usize) -> Self {
        Self {
            core: moq_json::Decoder::new(max_block),
            block: Block::default(),
            max_block,
        }
    }

    /// Takes the first frame of a group, which is a whole value.
    pub fn snapshot(&mut self, text: &[u8]) -> Result<(), Error> {
        match self.block.value(self.max_block, |block, place| {
            text::read(block, place, text)
        }) {
            Ok(block) => Ok(self.core.snapshot(block)?),
            Err(error) => {
                self.core.reset();
                Err(error)
            }
        }
    }

    /// Takes a later frame of a group, which is a merge patch. After an error, there is no value until the next snapshot.
    pub fn delta(&mut self, text: &[u8]) -> Result<(), Error> {
        if self.core.value().is_none() {
            return Err(Error::MissingSnapshot);
        }
        // One that removes all of a large value and adds another is larger than each.
        match self
            .block
            .value(self.max_block.saturating_mul(2), |block, place| {
                text::read(block, place, text)
            }) {
            Ok(block) => Ok(self.core.delta(block)?),
            Err(error) => {
                self.core.reset();
                Err(error)
            }
        }
    }

    /// The value, or nothing before the first snapshot and after an error.
    pub fn value(&self) -> Option<Value<'_>> {
        self.core.value().map(Value)
    }
}
