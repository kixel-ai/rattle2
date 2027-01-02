//! The `snek fetch` command.

use super::super::*;

pub(crate) fn run(crates: Vec<String>, sources: bool) -> Result<ExitCode> {
    if sources {
        external::resolve(Repo::find()?.manifest()?, &caches()?.join("snek"), &[])?;
    }
    fetch(&crates)?;
    Ok(ExitCode::SUCCESS)
}
