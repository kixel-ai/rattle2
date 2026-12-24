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
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::Json(it) => return write!(out, "json: {it}"),
            Self::DuplicateKey => "an object has a key twice",
            Self::TooDeep => "the value is nested too deeply",
            Self::TooLarge => "the value is too large",
            Self::MissingSnapshot => "a delta came before any snapshot",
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

impl From<moq_json::Error> for Error {
    fn from(error: moq_json::Error) -> Self {
        match error {
            moq_json::Error::Refused(it) => match it {
                // Only a mistake in this crate makes such a block.
                moq_json::Refusal::Malformed => Self::Json("the block is malformed".to_owned()),
                moq_json::Refusal::DuplicateKey => Self::DuplicateKey,
                moq_json::Refusal::TooDeep => Self::TooDeep,
            },
            moq_json::Error::TooLarge => Self::TooLarge,
            moq_json::Error::MissingSnapshot => Self::MissingSnapshot,
        }
    }
}
