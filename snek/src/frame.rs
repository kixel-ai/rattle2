//! What a step's sandbox sends back through its one pipe: how the command ended, then each output after its size.
//!
//! The sandbox runs code that we don't trust, so only the outputs that we asked for are taken, in their order and once each.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

#[cfg(test)]
mod test;

/// Reads the headers of that stream.
#[derive(Debug)]
pub struct Frames {
    status: Option<u8>,
    /// Those that are still to come, the next one last.
    outputs: Vec<String>,
    /// What comes even if the command failed.
    kept: Option<String>,
}

/// What comes after a header.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Next {
    /// Another header.
    Header,
    /// So many bytes of this file, and then a header.
    File {
        /// Its path in the sandbox.
        path: String,
        /// How many bytes.
        size: u64,
    },
    /// Nothing, and the command ended with this status.
    End(u8),
}

/// A header that has no place in the stream.
#[derive(Debug, PartialEq, Eq)]
pub struct BadHeader(pub String);

impl fmt::Display for BadHeader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the sandbox sent `{}` out of place", self.0)
    }
}

impl core::error::Error for BadHeader {}

impl Frames {
    /// Expects these outputs if the command passes, and the kept one in any case.
    pub fn new(outputs: &[String], kept: Option<&str>) -> Self {
        Frames {
            status: None,
            outputs: outputs.iter().rev().cloned().collect(),
            kept: kept.map(ToOwned::to_owned),
        }
    }

    /// Takes a header, without its line's end.
    pub fn header(&mut self, line: &str) -> Result<Next, BadHeader> {
        self.next(line).ok_or_else(|| BadHeader(line.to_owned()))
    }

    fn next(&mut self, line: &str) -> Option<Next> {
        let Some(status) = self.status else {
            let status = line.strip_prefix("status ")?.parse().ok()?;
            self.status = Some(status);
            if status != 0 {
                self.outputs.clear();
            }
            return Some(Next::Header);
        };
        let due = self.kept.as_ref().or(self.outputs.last());
        if line == "end" {
            return due.is_none().then_some(Next::End(status));
        }
        let (size, path) = line.split_once(' ')?;
        if due.map(String::as_str) != Some(path) {
            return None;
        }
        let path = self.kept.take().or_else(|| self.outputs.pop())?;
        Some(Next::File {
            path,
            size: size.parse().ok()?,
        })
    }
}
