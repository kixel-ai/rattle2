use std::fmt;

/// Why a frame or a map couldn't be made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The frame isn't as long as it said.
    WrongSize,
    /// The frame isn't DEFLATE, stops inside a block, or ends the stream, which a group never does.
    Malformed,
    /// The codec couldn't finish the frame.
    Unfinished,
    /// The system has no random numbers.
    NoRandom,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::WrongSize => "the frame isn't as long as it said",
            Self::Malformed => "the frame isn't whole DEFLATE blocks, or it ends the stream",
            Self::Unfinished => "the codec couldn't finish the frame",
            Self::NoRandom => "the system has no random numbers",
        })
    }
}

impl std::error::Error for Error {}
