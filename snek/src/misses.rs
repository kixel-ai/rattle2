//! What to say when `--only` names no function: those that someone may have meant.

use crate::report::Outcome;
use crate::{Chain, Host, drive};
use anyhow::{Context, Result};
use snek::manifest::module_name;
use snek::names::{self, Near};
use snek::plan::{Kind, Mode, Plan};
use snek::session::{Policy, Session};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;

/// The prefix that Rattle found no function for, if this is that error.
fn missed(message: &str) -> Option<&str> {
    message
        .strip_prefix("no function's name starts with `")?
        .strip_suffix('`')
}

/// Adds to each such error what the crate has instead. Without its names, the error stays as it is.
pub fn explain(host: &Host, chains: &[Chain], outcome: &mut Outcome) {
    for chain in chains {
        let Some(folder) = chain.folders.last() else {
            continue;
        };
        let name = folder.to_str().map(module_name);
        let step = name.as_deref().map(|it| format!("{it}.trial"));
        let failures = outcome
            .failures
            .iter_mut()
            .filter(|it| Some(&it.step) == step.as_ref());
        for problem in failures.flat_map(|it| &mut it.report.problems) {
            let Some(prefix) = missed(&problem.message) else {
                continue;
            };
            let lines = suggest(host, chain, prefix);
            problem.details.extend(
                lines.unwrap_or_else(|error| vec![format!("can't list its functions: {error:#}")]),
            );
        }
    }
}

fn suggest(host: &Host, chain: &Chain, prefix: &str) -> Result<Vec<String>> {
    let near = names::near(&functions(host, chain)?, prefix);
    let mut lines = Vec::new();
    // A program that wraps a library for others uses it and is below it, and has the library's name for `snek`.
    let folder = chain.folders.last().and_then(|it| host.crates().ours(it));
    if let Some((library, _)) = folder.and_then(|it| it.rsplit_once('/'))
        && chain
            .folders
            .iter()
            .any(|it| host.crates().ours(it) == Some(library))
    {
        let found = functions(host, &host.chain(library)?)?;
        let is_there = found.iter().any(|it| it.starts_with(prefix));
        let wrapper = host.repo.path(folder.unwrap_or_default());
        let library = host.repo.path(library);
        lines.push(if is_there {
            format!(
                "this is {wrapper}, which wraps {library}, and that has it: snek check {library} --only {prefix}"
            )
        } else {
            format!(
                "this is {wrapper}, which wraps {library}: `snek check {library}` tries that one"
            )
        });
        if is_there {
            return Ok(lines);
        }
        let there = names::near(&found, prefix);
        // All modules of the one say nothing beside a likely name in the other.
        if there.is_close || !near.is_close {
            lines.extend(shown(&library, &there));
        }
        if there.is_close && !near.is_close {
            return Ok(lines);
        }
    }
    let own = folder.map_or("this crate".to_owned(), |it| host.repo.path(it));
    lines.extend(shown(&own, &near));
    Ok(lines)
}

fn shown(place: &str, near: &Near) -> Option<String> {
    let names: Vec<_> = near.prefixes.iter().map(|it| format!("`{it}`")).collect();
    let more = match near.more {
        0 => String::new(),
        more => format!(", and {more} more like these"),
    };
    (!names.is_empty()).then(|| format!("{place} has {}{more}", names.join(", ")))
}

/// The names of a crate's functions, which a proof of it left in the cache, or which take seconds.
fn functions(host: &Host, chain: &Chain) -> Result<BTreeSet<String>> {
    let crates = host.read(chain, &mut BTreeMap::new())?;
    let last = crates.last().context("no crate")?;
    let mut plan = Plan::new();
    plan.add(&crates, &Mode::Bodies, &host.logic, &host.tools, None)?;
    let folders = crates
        .iter()
        .map(|it| (it.name().to_owned(), it.folder.clone()))
        .collect();
    let mut session = Session::weighted(
        &plan,
        host.toolchain.clone(),
        Policy::Reuse,
        host.budget(),
        drive::weight,
    );
    host.drive_here(&mut session, &folders)?;
    let mut steps = plan.steps().filter(|it| it.1.kind == Kind::Bodies);
    let (id, _) = steps.next().context("no step for its bodies")?;
    let outputs = session.outputs(id).context("it doesn't compile")?;
    let bodies = outputs.iter().find(|it| it.0.ends_with(".rtb"));
    let (_, digest) = bodies.context("that step wrote no bodies")?;
    let bytes = fs::read(host.store.file(*digest)?)?;
    Ok(names::functions(&bytes, last.name()))
}
