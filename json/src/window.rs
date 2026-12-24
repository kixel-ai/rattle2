//! A window of values: the writer puts entries at its end and takes them from its front, and a reader may join at any group.
//!
//! Each group starts with a header, which says what the window is, and goes on with pushes and pops. A reader is only told what
//! is new to it, so it has each entry once.
//!
//! ```
//! use rattle_json::window::{Decoder, Encoder};
//!
//! let (mut writer, mut reader) = (Encoder::new(Default::default()), Decoder::new(1 << 20, 1000));
//! let mut window = std::collections::VecDeque::new();
//! for entry in ["a", "b", "c"] {
//!     let frame = writer.push(entry)?;
//!     let change = if frame.is_header() { reader.header(frame.text())? } else { reader.op(frame.text())? };
//!     for (_, value) in change.pushed {
//!         window.push_back(value.decode::<String>()?);
//!     }
//!     frame.commit();
//! }
//! let frame = writer.pop(2)?.expect("some are left");
//! assert_eq!(frame.text(), br#"{"pop":2}"#);
//! assert_eq!(reader.op(frame.text())?.popped, 0..2);
//! frame.commit();
//! window.drain(..2);
//! assert_eq!(window, ["c"]);
//! # Ok::<_, rattle_json::Error>(())
//! ```
//!
//! Rattle proved the MIR of the core: whichever groups a reader loses, and wherever it joins, it ends with the writer's entries
//! after the last frame that it took, in order. The entries that it lost are those that it is told to skip. As for
//! [snapshots](crate), the text is only tested.
//!
//! An index is at most 2^53 - 1, so that JavaScript has it too, and an entry has at most 125 arrays and objects inside each
//! other.

use std::fmt;
use std::num::NonZeroUsize;
use std::ops::Range;

use moq_json::{Fresh, Offered, Staged};
use serde::ser::SerializeSeq;
use serde::{Serialize, Serializer};

use crate::block::Block;
use crate::encoder::MAX_BLOCK;
use crate::{Error, Value, text, write};

/// How an [`Encoder`] groups its frames.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Config {
    /// Whether to send pushes and pops. Without them, each edit is a header in a group of its own.
    pub ops: bool,
    /// The most entries in a header, or all. A reader who joins at one with fewer is told to skip the others.
    pub checkpoint_records: Option<NonZeroUsize>,
    /// The most bytes of text in a group. It is 32 MiB, and no more than that.
    pub max_group_bytes: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            ops: true,
            checkpoint_records: None,
            max_group_bytes: u64::MAX,
        }
    }
}

/// Turns the edits of a window into the frames that bring its readers to them.
pub struct Encoder {
    core: moq_json::WindowWriter,
    block: Block,
    keys: String,
    text: Vec<u8>,
}

/// A frame to send, and then to [commit](Self::commit).
///
/// If it is dropped instead, it counts as lost. The window is as before, and the next frame is a header.
#[must_use = "a frame that isn't committed counts as lost"]
pub struct Frame<'a> {
    encoder: &'a mut Encoder,
    is_header: bool,
}

#[derive(Serialize)]
struct Header<'a> {
    offset: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    start: Option<u64>,
    records: Records<'a>,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum Op<'a> {
    Push(Value<'a>),
    Pop(u64),
}

/// The entries of a header, and the one that is pushed.
struct Records<'a>(moq_json::Elements<'a>, Option<Value<'a>>);

impl Serialize for Records<'_> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        let mut to = to.serialize_seq(None)?;
        for it in values(self.0).chain(self.1) {
            to.serialize_element(&it)?;
        }
        to.end()
    }
}

fn values(mut elements: moq_json::Elements<'_>) -> impl Iterator<Item = Value<'_>> {
    std::iter::from_fn(move || {
        let (value, rest) = moq_json::next_element(elements)?;
        elements = rest;
        Some(Value(value))
    })
}

impl Encoder {
    pub fn new(config: Config) -> Self {
        let most = config.checkpoint_records.map(|it| it.get() as u64);
        Self {
            core: moq_json::WindowWriter::new(config.max_group_bytes, config.ops, most),
            block: Block::default(),
            keys: String::new(),
            text: Vec::new(),
        }
    }

    /// Gives the frame that puts an entry at the end. One that is refused changes nothing.
    pub fn push<T: Serialize + ?Sized>(&mut self, entry: &T) -> Result<Frame<'_>, Error> {
        let Self {
            core, block, keys, ..
        } = self;
        let block = block.value(MAX_BLOCK, |block, place| {
            write::value(block, place, keys, entry)
        })?;
        let staged = core.push(block)?;
        self.stage(staged)
    }

    /// Gives the frame that takes this many entries from the front, or all if there are fewer. There is none for none.
    pub fn pop(&mut self, count: u64) -> Result<Option<Frame<'_>>, Error> {
        match self.core.pop(count) {
            Some(staged) => self.stage(staged).map(Some),
            None => Ok(None),
        }
    }

    /// Gives a header of the window as it is, for a reader who wants a new group.
    pub fn restate(&mut self) -> Result<Frame<'_>, Error> {
        self.core.restate();
        self.stage(Staged::Restate)
    }

    /// Writes the text of the staged frame, or of a header if its group has no room for an edit.
    fn stage(&mut self, mut staged: Staged) -> Result<Frame<'_>, Error> {
        loop {
            self.text.clear();
            match self.core.frame() {
                Some(moq_json::Frame::Group(offset, start, records, last)) => {
                    let header = Header {
                        offset,
                        start: (start != offset).then_some(start),
                        records: Records(records, last.map(Value)),
                    };
                    serde_json::to_writer(&mut self.text, &header)?;
                }
                Some(moq_json::Frame::Push(it)) => {
                    serde_json::to_writer(&mut self.text, &Op::Push(Value(it)))?;
                }
                Some(moq_json::Frame::Pop(count)) => {
                    serde_json::to_writer(&mut self.text, &Op::Pop(count))?;
                }
                None => return Err(unstaged()),
            }
            match self.core.offer(self.text.len() as u64) {
                Offered::Send => {
                    return Ok(Frame {
                        encoder: self,
                        is_header: matches!(staged, Staged::Restate),
                    });
                }
                Offered::Instead => staged = Staged::Restate,
                Offered::TooLarge => return Err(Error::TooLarge),
                Offered::Nothing => return Err(unstaged()),
            }
        }
    }

    /// Has the next frame be a header, for when its group ends.
    pub fn reset(&mut self) {
        self.core.reset();
    }

    /// The index of the window's first entry, and that of the next one.
    pub fn range(&self) -> Range<u64> {
        self.core.front()..self.core.end()
    }

    /// The entries that a header would have now, with their indexes.
    pub fn window(&self) -> Entries<'_> {
        let entries = self.core.window();
        let count = values(entries).fold(0, |count: u64, _| count.saturating_add(1));
        Entries {
            index: self.core.end().saturating_sub(count),
            left: Left::Many(entries),
        }
    }
}

/// Only a mistake in this crate asks for a frame when none is staged.
fn unstaged() -> Error {
    Error::Json("no frame is staged".to_owned())
}

impl Frame<'_> {
    /// Whether it is a header, which starts a group. Otherwise it goes after the last frame.
    pub fn is_header(&self) -> bool {
        self.is_header
    }

    /// Its JSON.
    pub fn text(&self) -> &[u8] {
        &self.encoder.text
    }

    /// Says that it was sent, which edits the window.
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

/// Says what each frame changes. It keeps no entries, only which there are.
pub struct Decoder {
    core: moq_json::WindowReader,
    block: Block,
    max_block: usize,
}

/// What a frame changes, in this order.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Change<'a> {
    /// These left the window, and the reader had each or was told to skip it.
    pub popped: Range<u64>,
    /// These were in the window, and the reader will never get them.
    pub skipped: Range<u64>,
    /// These are new, at the end of the window.
    pub pushed: Entries<'a>,
}

/// Entries with their indexes, in order.
#[derive(Clone, Copy)]
pub struct Entries<'a> {
    index: u64,
    left: Left<'a>,
}

#[derive(Clone, Copy)]
enum Left<'a> {
    None,
    One(moq_json::Value<'a>),
    Many(moq_json::Elements<'a>),
}

impl<'a> Iterator for Entries<'a> {
    type Item = (u64, Value<'a>);

    fn next(&mut self) -> Option<Self::Item> {
        let (value, left) = match self.left {
            Left::None => return None,
            Left::One(it) => (it, Left::None),
            Left::Many(it) => {
                let (value, rest) = moq_json::next_element(it)?;
                (value, Left::Many(rest))
            }
        };
        let index = self.index;
        self.index = index.saturating_add(1);
        self.left = left;
        Some((index, Value(value)))
    }
}

impl fmt::Debug for Entries<'_> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_map().entries(*self).finish()
    }
}

impl<'a> From<moq_json::Change<'a>> for Change<'a> {
    fn from(it: moq_json::Change<'a>) -> Self {
        Self {
            popped: it.popped_from..it.popped_to,
            skipped: it.skipped_from..it.skipped_to,
            pushed: Entries {
                index: it.index,
                left: match it.fresh {
                    Fresh::One(it) => Left::One(it),
                    Fresh::Many(it) => Left::Many(it),
                },
            },
        }
    }
}

impl Decoder {
    /// No frame has more than `max_block` bytes as this holds it, [as for snapshots](crate::Decoder::new), and no window more
    /// than `max_entries`, those that were skipped among them.
    pub fn new(max_block: usize, max_entries: u64) -> Self {
        Self {
            core: moq_json::WindowReader::new(max_block, max_entries),
            block: Block::default(),
            max_block,
        }
    }

    /// Takes the first frame of a group. After an error, all is as before, and [`op`](Self::op) refuses the rest of the group.
    pub fn header(&mut self, text: &[u8]) -> Result<Change<'_>, Error> {
        let Self {
            core,
            block,
            max_block,
        } = self;
        match block.value(*max_block, |block, place| text::read(block, place, text)) {
            Ok(block) => Ok(core.header(block)?.into()),
            Err(error) => {
                core.close();
                Err(error)
            }
        }
    }

    /// Takes a later frame of a group, which pushes one entry or pops some. After an error, all is as before, and the rest of
    /// the group is refused, since each of its frames goes by those before it.
    pub fn op(&mut self, text: &[u8]) -> Result<Change<'_>, Error> {
        let Self {
            core,
            block,
            max_block,
        } = self;
        match block.value(*max_block, |block, place| text::read(block, place, text)) {
            Ok(block) => Ok(core.op(block)?.into()),
            Err(error) => {
                core.close();
                Err(error)
            }
        }
    }

    /// The index of the window's first entry, and that of the next one.
    pub fn range(&self) -> Range<u64> {
        self.core.front()..self.core.end()
    }
}
