//! The `snek upload` command.

use super::super::*;

pub(crate) fn run(crates: Vec<String>, check: bool) -> Result<ExitCode> {
    upload(&crates, check)
}
