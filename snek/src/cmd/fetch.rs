//! The `snek fetch` command.

use super::super::*;

pub(crate) fn run(crates: Vec<String>) -> Result<ExitCode> {
    fetch(&crates).map(|()| ExitCode::SUCCESS)
}
