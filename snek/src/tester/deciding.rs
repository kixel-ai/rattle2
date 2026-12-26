use super::attempt::{Tester, Tried};
use super::checkout::{Checkout, Written};
use super::passes::Passes;
use anyhow::{Context, Result, ensure};
use snek::Digest;
use snek::testing::targets::Target;
use snek::testing::workspace::TRANSLATOR;
use std::collections::{BTreeMap, BTreeSet};

/// The packages that these words name.
pub(super) fn packages(checkout: &Checkout, words: &[String]) -> Result<BTreeSet<String>> {
    let members = checkout.workspace.members();
    let mut found = BTreeSet::new();
    for word in words {
        let name = if members.contains(word) {
            word.as_str()
        } else {
            let folder = checkout.manifest.folder(word)?;
            let package = checkout.manifest.program_in(folder);
            package.with_context(|| {
                format!("{} has no Rust to test", checkout.manifest.path(folder))
            })?
        };
        ensure!(
            name == TRANSLATOR || !checkout.workspace.is_tool(name),
            "`{name}` has no test that a target is about; run `cargo test -p {name}`"
        );
        ensure!(
            members.contains(name),
            "the workspace has no crate `{name}`"
        );
        found.insert(name.to_owned());
    }
    Ok(found)
}

/// Something that passes or fails by itself on a target.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Part {
    Crate(String),
    /// A crate that only has to build where the tests of others run.
    Build(String),
    Runtime,
    Refusal(&'static str),
}

impl std::fmt::Display for Part {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Part::Crate(it) => f.write_str(it),
            Part::Build(it) => write!(f, "{it} (only built)"),
            Part::Runtime => f.write_str(TRANSLATOR),
            Part::Refusal(it) => write!(f, "no {it}"),
        }
    }
}

/// All that a target tests, of these packages, or of all if there are none. The tests of a package that someone names always run.
pub(super) fn parts(
    checkout: &Checkout,
    target: &Target,
    packages: &BTreeSet<String>,
) -> Result<BTreeSet<Part>> {
    let is_chosen = |it: &str| packages.is_empty() || packages.contains(it);
    let members = checkout.workspace.members();
    let tools: BTreeSet<_> = members
        .iter()
        .filter(|it| checkout.workspace.is_tool(it))
        .cloned()
        .collect();
    let without: BTreeSet<_> = members
        .iter()
        .filter(|it| {
            let selected = checkout.workspace.metadata_targets(it);
            !selected.is_empty() && !selected.iter().any(|name| name == target.name)
        })
        .cloned()
        .collect();
    let crates = target.crates_with_tools(&checkout.manifest, &members, &tools, &without)?;
    let run: BTreeSet<_> = matches!(target.name, "wasm32" | "armv7")
        .then(|| {
            checkout
                .manifest
                .programs()
                .filter(|(package, folder)| {
                    members.contains(*package) && checkout.manifest.test_32bit(folder)
                })
                .map(|(package, _)| package.to_owned())
                .collect()
        })
        .unwrap_or_default();
    let only_built = target.only_built(&crates, &run)?;
    let mut parts: BTreeSet<_> = crates
        .into_iter()
        .filter(|it| is_chosen(it))
        .map(|it| {
            if packages.is_empty() && only_built.contains(&it) {
                Part::Build(it)
            } else {
                Part::Crate(it)
            }
        })
        .collect();
    if target.runtime.is_some() && is_chosen(TRANSLATOR) {
        parts.insert(Part::Runtime);
    }
    parts.extend(target.refuses.filter(|it| is_chosen(it)).map(Part::Refusal));
    Ok(parts)
}

/// Tests what didn't pass before, prints what it did, and says whether all is well.
pub(super) struct GateReport {
    pub good: bool,
    pub text: String,
}

pub(super) fn gate(
    tester: &Tester,
    passes: &Passes,
    target: &Target,
    parts: BTreeSet<Part>,
    written: &BTreeMap<bool, Written>,
) -> Result<GateReport> {
    let checkout = tester.checkout;
    let how = passes.of_target(target);
    let own = written.get(&target.is_for_size());
    let own = own.context("no Rust was written")?;
    let mut keys: BTreeMap<Part, Digest> = BTreeMap::new();
    for part in parts {
        let key = match &part {
            Part::Crate(it) => passes.of_crate(checkout, it, own, &how, &[])?,
            Part::Build(it) => passes.of_crate(checkout, it, own, &how, &["built"])?,
            Part::Runtime => passes.of_runtime(checkout, &how)?,
            Part::Refusal(it) => passes.of_crate(checkout, it, own, &how, &["refused"])?,
        };
        keys.insert(part, key);
    }
    let count = keys.len();
    keys.retain(|_, it| !passes.has(*it));
    let name = target.name;
    if keys.is_empty() {
        return Ok(GateReport {
            good: true,
            text: format!("{name}: all {count} passed before"),
        });
    }
    let mut tried = Tried::default();
    for part in keys.keys() {
        match part {
            Part::Crate(it) => {
                tried.crates.insert(it.clone());
            }
            Part::Build(it) => {
                tried.only_built.insert(it.clone());
            }
            Part::Runtime => tried.has_runtime = true,
            Part::Refusal(it) => tried.refused = Some(it),
        }
    }
    let outcome = tester.attempt(target, &tried, own)?;
    let mut passed: Vec<_> = outcome
        .passed
        .into_iter()
        .map(|it| {
            if it == TRANSLATOR {
                Part::Runtime
            } else {
                Part::Crate(it)
            }
        })
        .collect();
    passed.extend(outcome.built.into_iter().map(Part::Build));
    let refused = tried.refused.filter(|_| outcome.has_refused);
    passed.extend(refused.map(Part::Refusal));
    if checkout.is_unchanged() {
        for it in &passed {
            let key = keys.get(it).with_context(|| format!("{it} has no key"))?;
            passes.record(*key, &format!("{name} {it}"))?;
        }
    }
    let changed = !checkout.is_unchanged() && !passed.is_empty();
    let mut problems = outcome.problems;
    // Whatever went wrong, what didn't pass is never taken for a pass.
    if problems.is_empty() && passed.len() != keys.len() {
        problems.push(format!("only {} of {} passed", passed.len(), keys.len()));
    }
    if !problems.is_empty() {
        return Ok(GateReport {
            good: false,
            text: format!("{name}: FAILED\n{}", problems.join("\n")),
        });
    }
    let did = if target.is_only_built {
        "built".to_owned()
    } else {
        format!("{} tests of", outcome.count)
    };
    let shown: Vec<_> = passed.iter().map(Part::to_string).collect();
    let mut text = format!(
        "{name}: {did} {}. {} others passed before",
        shown.join(", "),
        count.saturating_sub(keys.len())
    );
    if changed {
        text.push_str(&format!(
            "\n{name}: a file changed meanwhile, so none of these passes count for a later run"
        ));
    }
    Ok(GateReport { good: true, text })
}
