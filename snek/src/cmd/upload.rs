//! The `snek upload` command.

use super::super::*;

pub(crate) fn run(crates: Vec<String>, check: bool, backfill: bool) -> Result<ExitCode> {
    upload(&crates, check, backfill)
}
