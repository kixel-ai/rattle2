//! Why a value or a frame is refused.

use std::fmt;

/// Why a value or a frame is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The text isn't JSON, or a value has no JSON or isn't of the type that was asked for.
    Json(String),
    /// An object has a key twice.
    DuplicateKey,
    /// More than 127 arrays and objects are inside each other.
    TooDeep,
    /// The value or the frame is larger than the limit.
    TooLarge,
    /// A delta came before any snapshot.
    MissingSnapshot,
    /// It is JSON, but not a frame of a window.
    NotAFrame,
    /// An index of a window would be more than 2^53 - 1.
    TooFar,
    /// A window's header is older than what was read.
    Backwards,
    /// More entries are popped than the window has.
    TooFew,
    /// A push or a pop came before any header, or after a frame of its group that was refused.
    MissingHeader,
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::Json(it) => return write!(out, "json: {it}"),
            Self::DuplicateKey => "an object has a key twice",
            Self::TooDeep => "the value is nested too deeply",
            Self::TooLarge => "the value is too large",
            Self::MissingSnapshot => "a delta came before any snapshot",
            Self::NotAFrame => "the value isn't a frame of a window",
            Self::TooFar => "an index is more than 2^53 - 1",
            Self::Backwards => "the header is older than what was read",
            Self::TooFew => "more entries are popped than there are",
            Self::MissingHeader => "a push or a pop came without its header",
        })
    }
}

impl std::error::Error for Error {}

impl serde::ser::Error for Error {
    fn custom<T: fmt::Display>(message: T) -> Self {
        Self::Json(message.to_string())
    }
}

impl serde::de::Error for Error {
    fn custom<T: fmt::Display>(message: T) -> Self {
        Self::Json(message.to_string())
    }
}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error.to_string())
    }
}

impl From<moq_json::Refusal> for Error {
    fn from(it: moq_json::Refusal) -> Self {
        match it {
            // Only a mistake in this crate makes such a block.
            moq_json::Refusal::Malformed => Self::Json("the block is malformed".to_owned()),
            moq_json::Refusal::DuplicateKey => Self::DuplicateKey,
            moq_json::Refusal::TooDeep => Self::TooDeep,
        }
    }
}

impl From<moq_json::Error> for Error {
    fn from(error: moq_json::Error) -> Self {
        match error {
            moq_json::Error::Refused(it) => it.into(),
            moq_json::Error::TooLarge => Self::TooLarge,
            moq_json::Error::MissingSnapshot => Self::MissingSnapshot,
        }
    }
}

impl From<moq_json::WindowError> for Error {
    fn from(error: moq_json::WindowError) -> Self {
        match error {
            moq_json::WindowError::Refused(it) => it.into(),
            moq_json::WindowError::NotAFrame => Self::NotAFrame,
            moq_json::WindowError::TooLarge => Self::TooLarge,
            moq_json::WindowError::TooFar => Self::TooFar,
            moq_json::WindowError::Backwards => Self::Backwards,
            moq_json::WindowError::TooFew => Self::TooFew,
            moq_json::WindowError::MissingHeader => Self::MissingHeader,
        }
    }
}
