use bytes::Bytes;

use crate::Error;

/// Compresses the frames of a group, each with what the ones before it had.
pub struct Encoder(::flate::Encoder);

impl Default for Encoder {
    fn default() -> Self {
        Self::new()
    }
}

impl Encoder {
    /// For a new group.
    pub fn new() -> Self {
        Self(::flate::Encoder::new())
    }

    /// Starts another group, in the same memory.
    pub fn reset(&mut self) {
        self.0.reset();
    }

    /// Compresses the next frame, as `deflate-raw` in browsers. An empty one stays empty.
    pub fn frame(&mut self, frame: &[u8]) -> Result<Bytes, Error> {
        Ok(self.0.frame(frame).into())
    }
}

/// Reads the frames of a group, in their order. After an error, the rest of the group is lost.
///
/// A frame has to end where a block does, as every encoder's flush makes it. One that stops inside a block is
/// [`Error::Malformed`], also if it gave all that it said. DEFLATE has no checksum though, so a frame that was changed on
/// the way can also read as another one of the same size.
pub struct Decoder(::flate::Decoder);

impl Default for Decoder {
    fn default() -> Self {
        Self::new()
    }
}

impl Decoder {
    /// For a new group.
    pub fn new() -> Self {
        Self(::flate::Decoder::new())
    }

    /// Starts another group, in the same memory, also after an error.
    pub fn reset(&mut self) {
        self.0.reset();
    }

    /// Reads the next frame, which says that it has `size` bytes, as segments of 1 MiB, the last of which can be shorter.
    ///
    /// Whatever `size` is, this allocates for a copy of `frame`, for at most three times what it gives, and less than
    /// 192 KiB besides.
    pub fn frame(&mut self, frame: &[u8], size: usize) -> Result<Vec<Bytes>, Error> {
        let mut segments = self.0.frame(frame, size).map_err(|it| match it {
            ::flate::Refused::WrongSize => Error::WrongSize,
            ::flate::Refused::Malformed => Error::Malformed,
        })?;
        Ok(std::iter::from_fn(|| segments.next())
            .map(Bytes::from)
            .collect())
    }
}
