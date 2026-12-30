//! The `snek status` command.

use super::super::*;

pub(crate) fn run(chosen: Chosen, target: Option<Target>) -> Result<ExitCode> {
    if !can_prove() {
        elsewhere::status(&chosen, target)?;
        return Ok(ExitCode::SUCCESS);
    }
    let host = Host::with(
        Repo::find()?,
        Policy::OnlyLook,
        &chosen.selection,
        false,
        false,
    )?;
    let warning = chosen.selection.unverified(is_native());
    let (lines, folders) = host.standings(&chosen.crates, target)?;
    let text = if chosen.json {
        if let Some(warning) = warning {
            json(&serde_json::json!({"runner_warning": warning, "crates": lines}))?
        } else {
            json(&lines)?
        }
    } else {
        if let Some(warning) = warning {
            println!("{warning}");
        }
        report::ledger(&lines, &folders)
    };
    println!("{}", text.trim_end());
    Ok(ExitCode::SUCCESS)
}
