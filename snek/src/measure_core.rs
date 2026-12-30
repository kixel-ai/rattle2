//! Shared plan execution used by line marking and optional benchmarks.

use crate::{Host, drive};
use anyhow::{Result, bail};
use snek::plan::{Plan, StepId};
use snek::session::{Outputs, Policy, Session, State};
use std::collections::BTreeMap;

/// Runs all steps and gives each step's outputs.
pub fn go(
    host: &Host,
    plan: &Plan,
    jobs: usize,
    folders: &BTreeMap<String, String>,
    notes: bool,
) -> Result<BTreeMap<StepId, Outputs>> {
    let mut session = Session::weighted(
        plan,
        host.toolchain.clone(),
        Policy::Reuse,
        jobs,
        drive::weight,
    );
    if notes {
        for (id, step) in plan.steps() {
            if step.command.iter().any(|word| word == "--notes") {
                session.rerun(id);
            }
        }
    }
    let printed = host.drive_here(&mut session, folders)?;
    if notes {
        for (id, step) in plan.steps() {
            if step.command.iter().any(|word| word == "--notes")
                && let Some(text) = printed
                    .texts
                    .get(&id)
                    .filter(|text| !text.trim().is_empty())
            {
                eprintln!("{}:\n{}", step.name(), text.trim_end());
            }
        }
    }
    let mut made = BTreeMap::new();
    for (id, step) in plan.steps() {
        match session.state(id) {
            State::Reused(it) | State::Passed(it) => {
                made.insert(id, it.clone());
            }
            State::Refused => {
                let text = printed
                    .texts
                    .get(&id)
                    .map(String::as_str)
                    .unwrap_or_default();
                bail!("{} failed:\n{}", step.name(), text.trim_end());
            }
            State::Broken(why) => bail!("{} didn't run: {why}", step.name()),
            _ => {}
        }
    }
    Ok(made)
}
