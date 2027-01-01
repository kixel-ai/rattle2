//! The order to package a batch in, so that each crate finds those that it needs.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, bail};

use crate::workspace::{Crate, PathDependency, Workspace};

/// The publishable crates: first each one `ships` leaves out, then each one it keeps (still to
/// package or upload) after every kept crate it depends on (normal and build) and every kept crate
/// it names as a versioned dev-dependency, unless `published` finds a non-yanked version
/// satisfying its requirement and requested features.
///
/// `cargo publish` keeps a dev-dependency that has a version and resolves it on the registry, so
/// a crate packaged before such a sibling needs a published version of it that the requirement
/// accepts. Mutual dev-dependencies leave no other way to break their cycle, so one is relaxed
/// only when nothing else can go, preferring a crate on the cycle.
pub fn order(
    workspace: &Workspace,
    ships: impl Fn(&str) -> bool,
    published: impl Fn(&PathDependency) -> bool,
) -> Result<Vec<&Crate>> {
    let mut order: Vec<&Crate> = Vec::new();
    let mut pending: BTreeMap<&str, Edges> = BTreeMap::new();
    for krate in workspace.releasable() {
        if !ships(&krate.name) {
            order.push(krate);
            continue;
        }
        let hard = workspace
            .edges(krate)?
            .into_iter()
            .map(|dep| dep.package)
            .collect();
        let soft = workspace.dev_edges(krate)?;
        pending.insert(&krate.name, (hard, soft));
    }
    let kept: BTreeSet<String> = pending.keys().map(|k| k.to_string()).collect();
    for (hard, soft) in pending.values_mut() {
        hard.retain(|dep| kept.contains(dep));
        soft.retain(|dep| kept.contains(&dep.package));
    }
    while !pending.is_empty() {
        let relaxable =
            |(_, (hard, soft)): &(&&str, &Edges)| hard.is_empty() && soft.iter().all(&published);
        let ready = pending
            .iter()
            .find(|(_, (hard, soft))| hard.is_empty() && soft.is_empty())
            .or_else(|| {
                pending
                    .iter()
                    .find(|c| relaxable(c) && on_cycle(&pending, c.0))
            })
            .or_else(|| pending.iter().find(relaxable))
            .map(|(name, _)| *name);
        let Some(ready) = ready else {
            let blocked: Vec<String> = pending
                .iter()
                .flat_map(|(name, (_, soft))| {
                    soft.iter().map(move |dep| format!("{name} on {dep}"))
                })
                .collect();
            bail!(
                "no publish order among {:?}: a dependency cycle, or dev-dependencies no published version meets ({}); make such a dev-dependency path-only so `cargo publish` strips it",
                pending.keys().collect::<Vec<_>>(),
                blocked.join(", ")
            );
        };
        pending.remove(ready);
        for (hard, soft) in pending.values_mut() {
            hard.remove(ready);
            soft.retain(|dep| dep.package != ready);
        }
        order.push(workspace.get(ready).context("a workspace crate")?);
    }
    Ok(order)
}

/// A crate's pending normal and build dependencies, and its versioned dev-dependencies.
type Edges = (BTreeSet<String>, Vec<PathDependency>);

/// Whether `start` reaches itself through the pending crates' remaining edges.
fn on_cycle(pending: &BTreeMap<&str, Edges>, start: &str) -> bool {
    let mut seen = BTreeSet::new();
    let mut stack = vec![start];
    while let Some(name) = stack.pop() {
        let Some((hard, soft)) = pending.get(name) else {
            continue;
        };
        for next in hard.iter().chain(soft.iter().map(|dep| &dep.package)) {
            if next == start {
                return true;
            }
            if seen.insert(next.as_str()) {
                stack.push(next);
            }
        }
    }
    false
}
