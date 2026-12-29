//! The `snek status` command.

use super::super::*;

pub(crate) fn run(chosen: Chosen, target: Option<Target>) -> Result<ExitCode> {
    if !can_prove() {
        elsewhere::status(&chosen, target)?;
        return Ok(ExitCode::SUCCESS);
    }
    let host = Host::with(Repo::find()?, Policy::OnlyLook, false)?;
    let (lines, folders) = host.standings(&chosen.crates, target)?;
    let text = if chosen.json {
        json(&lines)?
    } else {
        report::ledger(&lines, &folders)
    };
    println!("{}", text.trim_end());
    Ok(ExitCode::SUCCESS)
}
