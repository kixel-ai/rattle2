use bytes::Bytes;
use flate2::{Compress, Compression, Decompress, FlushCompress, FlushDecompress, Status};
use moq_model::{Inflated, Step};

use crate::Error;

/// As in moq-net.
const LEVEL: u32 = 6;

/// What the encoder writes at once.
const CHUNK: usize = 8 * 1024;

/// What ends a sync flush. It isn't sent.
const SYNC_FLUSH_TAIL: [u8; 4] = [0x00, 0x00, 0xff, 0xff];

/// Compresses the frames of a group, each with what the ones before it had.
// The codec has a large header, which would be in every group.
pub struct Encoder(Box<Compress>);

impl Default for Encoder {
    fn default() -> Self {
        Self::new()
    }
}

impl Encoder {
    /// For a new group.
    pub fn new() -> Self {
        // Without zlib's header, as `deflate-raw` in browsers.
        Self(Box::new(Compress::new(Compression::new(LEVEL), false)))
    }

    /// Starts another group, in the same memory.
    pub fn reset(&mut self) {
        self.0.reset();
    }

    /// Compresses the next frame. An empty one stays empty.
    pub fn frame(&mut self, frame: &[u8]) -> Result<Bytes, Error> {
        if frame.is_empty() {
            return Ok(Bytes::new());
        }
        let mut out = Vec::new();
        let mut chunk = [0; CHUNK];
        let mut input = frame;
        loop {
            let before = (self.0.total_in(), self.0.total_out());
            self.0
                .compress(input, &mut chunk, FlushCompress::Sync)
                .map_err(|_| Error::Unfinished)?;
            let consumed = since(before.0, self.0.total_in());
            let produced = since(before.1, self.0.total_out());
            out.extend_from_slice(chunk.get(..produced).ok_or(Error::Unfinished)?);
            input = input.get(consumed..).ok_or(Error::Unfinished)?;
            // With room left over, all is flushed.
            if produced < chunk.len() {
                break;
            }
        }
        let frame = moq_model::strip(out).ok_or(Error::Unfinished)?;
        Ok(frame.into())
    }
}

/// Reads the frames of a group, in their order. After an error, the rest of the group is lost.
pub struct Decoder(Box<Decompress>);

impl Default for Decoder {
    fn default() -> Self {
        Self::new()
    }
}

impl Decoder {
    /// For a new group.
    pub fn new() -> Self {
        Self(Box::new(Decompress::new(false)))
    }

    /// Reads the next frame, which says that it has `size` bytes, as segments of 1 MiB, the last of which can be shorter.
    ///
    /// This takes no more memory than `size`, and not much more than what the frame gives.
    pub fn frame(&mut self, frame: &[u8], size: usize) -> Result<Vec<Bytes>, Error> {
        let mut out = Inflated::new(size);
        if !frame.is_empty() {
            self.feed(frame, &mut out)?;
            // It also flushes the last bytes out of the codec.
            self.feed(&SYNC_FLUSH_TAIL, &mut out)?;
        }
        let mut segments = out.finish().ok_or(Error::WrongSize)?;
        Ok(std::iter::from_fn(|| segments.next())
            .map(Bytes::from)
            .collect())
    }

    fn feed(&mut self, mut input: &[u8], out: &mut Inflated) -> Result<(), Error> {
        loop {
            // Whether there is more than the frame said.
            let mut probe = [0];
            let room = out.spare().unwrap_or(&mut probe);
            let before = (self.0.total_in(), self.0.total_out());
            let status = self
                .0
                .decompress(input, room, FlushDecompress::Sync)
                .map_err(|_| Error::Malformed)?;
            let consumed = since(before.0, self.0.total_in());
            let produced = since(before.1, self.0.total_out());
            let ended = status == Status::StreamEnd;
            match out.advance(input.len(), consumed, produced, ended) {
                Step::More => input = input.get(consumed..).ok_or(Error::Malformed)?,
                Step::Done => return Ok(()),
                Step::WrongSize => return Err(Error::WrongSize),
                Step::Malformed => return Err(Error::Malformed),
            }
        }
    }
}

/// How far a total came, which no call takes further than a `usize`. If one did, the checks refuse the highest one.
fn since(before: u64, after: u64) -> usize {
    after
        .saturating_sub(before)
        .try_into()
        .unwrap_or(usize::MAX)
}
