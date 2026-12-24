//! A stream of values: a log in one group, where each frame is the JSON of one entry.
//!
//! ```
//! use rattle_json::stream::{Decoder, Encoder};
//!
//! let (mut writer, mut reader) = (Encoder::new(), Decoder::new(1 << 20));
//! for (index, entry) in ["a", "b"].into_iter().enumerate() {
//!     let read = reader.decode(writer.encode(entry)?)?;
//!     assert_eq!((read.index, read.value.decode()?), (index as u64, entry));
//! }
//! # Ok::<_, rattle_json::Error>(())
//! ```
//!
//! Rattle proved the MIR of the reader's core, which has each entry once and in order, by the number of its frame. The text is
//! only tested.

use serde::Serialize;

use crate::block::Block;
use crate::encoder::MAX_BLOCK;
use crate::{Error, Value, text, write};

/// The most bytes of text in an entry, as moq-net takes no larger frame.
const MAX_TEXT: usize = 32 << 20;

/// Turns the entries of a stream into frames.
#[derive(Default)]
pub struct Encoder {
    block: Block,
    keys: String,
    text: Vec<u8>,
}

impl Encoder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Gives the text of the frame for the next entry, at most 32 MiB. Each stands alone, so one that is lost leaves a gap.
    pub fn encode<T: Serialize + ?Sized>(&mut self, entry: &T) -> Result<&[u8], Error> {
        let Self { block, keys, text } = self;
        let block = block.value(MAX_BLOCK, |block, place| {
            write::value(block, place, keys, entry)
        })?;
        let value = moq_json::read(block)?;
        text.clear();
        serde_json::to_writer(&mut *text, &Value(value))?;
        if text.len() > MAX_TEXT {
            return Err(Error::TooLarge);
        }
        Ok(text)
    }
}

/// Reads the entries of one group.
pub struct Decoder {
    core: moq_json::StreamReader,
    block: Block,
    max_block: usize,
}

/// An entry, and the number of its frame in the group, from 0 on.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Entry<'a> {
    pub index: u64,
    pub value: Value<'a>,
}

impl Decoder {
    /// No entry has more than `max_block` bytes as this holds it, [as for snapshots](crate::Decoder::new).
    pub fn new(max_block: usize) -> Self {
        Self {
            core: moq_json::StreamReader::new(max_block),
            block: Block::default(),
            max_block,
        }
    }

    /// Takes the next frame. One that is refused has a number too, so the next entry shows the gap.
    pub fn decode(&mut self, text: &[u8]) -> Result<Entry<'_>, Error> {
        let Self {
            core,
            block,
            max_block,
        } = self;
        match block.value(*max_block, |block, place| text::read(block, place, text)) {
            Ok(block) => {
                let moq_json::Entry { index, value } = core.read(block)?;
                Ok(Entry {
                    index,
                    value: Value(value),
                })
            }
            Err(error) => {
                core.miss();
                Err(error)
            }
        }
    }
}
