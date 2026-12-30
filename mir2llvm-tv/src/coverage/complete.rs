//! Whether the gate has every crate that `mir2llvm` builds a binding of. **Tested** only: it proves nothing about a crate.
//!
//! Each crate below `rattle` with an `[rs]`, a `[c]` or a `[js]` is in exactly one place of the coverage file: a table of its own,
//! `excluded` with what stops the checker, or `shadow-exempt`. Anything else fails, also an entry that nothing needs any more.

use super::Result;
use crate::subject::Subject;
use mir2llvm::Target;
use rattle_ir::pkg::Package;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const EXCLUDED: &str = "excluded";
const SHADOW: &str = "shadow-exempt";
pub(super) const KEYS: [&str; 2] = [EXCLUDED, SHADOW];

/// The frozen ports that no list covered on 2026-12-29. `shadow-exempt` can only have these, so a new crate can't be put there. Take
/// one off with its port, and never add one: a crate that stays here is validated, or excluded for what the checker says of it.
const FROZEN: [&str; 36] = [
    "rattle/av1_sequence",
    "rattle/doorbell",
    "rattle/hls",
    "rattle/hls_export",
    "rattle/kuic_base",
    "rattle/kuic_buffer",
    "rattle/kuic_endpoint",
    "rattle/kuic_ids",
    "rattle/kuic_recovery",
    "rattle/kuic_streams",
    "rattle/moq_archive_objects",
    "rattle/moq_auth_kt",
    "rattle/moq_ietf_session",
    "rattle/moq_jitter",
    "rattle/moq_json",
    "rattle/moq_msf",
    "rattle/moq_mux_core",
    "rattle/moq_mux_fmp4",
    "rattle/moq_origin",
    "rattle/moq_priority",
    "rattle/moq_quic_checks",
    "rattle/moq_reconnect",
    "rattle/moq_relay",
    "rattle/moq_session",
    "rattle/moq_track_kt",
    "rattle/moq_webrtc",
    "rattle/moq_wire_c",
    "rattle/moq_wire_kt",
    "rattle/moq_wire_node",
    "rattle/moq_wire_py",
    "rattle/qmux",
    "rattle/rangemap",
    "rattle/sessions_c",
    "rattle/snek_moq_c",
    "rattle/snek_moq_kt",
    "rattle/snek_moq_py",
];

/// The section of its `snek.toml` that says what a crate exports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Section {
    Rs,
    C,
    Js,
}

/// How many crates are in each place.
#[derive(Debug, PartialEq, Eq)]
pub struct Counts {
    pub covered: usize,
    pub excluded: usize,
    pub shadow: usize,
}

/// Reads the manifest of a crate, which refuses any key that it doesn't know. It has no section if it exports nothing.
fn section(path: &str, text: &str) -> Result<Option<Section>> {
    let manifest: snek_manifest::Entry =
        toml::from_str(text).map_err(|it| format!("{path}: {it}"))?;
    // A driver facade has no C functions of its own. Those of its glue, which has a table, are over the same bodies.
    let c = (manifest.c).filter(|it| it.drivers.is_empty() || !it.exports.is_empty());
    match (manifest.rs, c, manifest.js) {
        (None, None, None) => Ok(None),
        (Some(_), None, None) => Ok(Some(Section::Rs)),
        (None, Some(_), None) => Ok(Some(Section::C)),
        (None, None, Some(_)) => Ok(Some(Section::Js)),
        // `Subject` reads one of them, and would leave out the other's exports without a word.
        _ => Err(format!(
            "{path}: the gate only checks one of [rs], [c] and [js]"
        )),
    }
}

/// Finds the manifests below this folder.
fn scan(root: &Path, folder: &str, into: &mut BTreeMap<String, Section>) -> Result<()> {
    let place = |it: std::io::Error| format!("{folder}: {it}");
    for it in std::fs::read_dir(root.join(folder)).map_err(place)? {
        let it = it.map_err(place)?;
        let name = it.file_name();
        let name = name
            .to_str()
            .ok_or_else(|| format!("{folder} has a name that isn't UTF-8"))?;
        // This doesn't follow links.
        if it.file_type().map_err(place)?.is_dir() {
            scan(root, &format!("{folder}/{name}"), into)?;
        } else if name == "snek.toml" {
            let text = std::fs::read_to_string(it.path()).map_err(place)?;
            if let Some(own) = section(folder, &text)? {
                into.insert(folder.into(), own);
            }
        }
    }
    Ok(())
}

/// Compares the coverage file with the crates that there are. Gives everything that is wrong, and what is excluded for which reason.
fn compare(
    text: &str,
    crates: &BTreeMap<String, Section>,
) -> Result<(Vec<String>, BTreeMap<String, String>, Counts)> {
    let mut all: toml::Table = text.parse().map_err(|it| format!("{it}"))?;
    let excluded: BTreeMap<String, String> = match all.remove(EXCLUDED) {
        None => BTreeMap::new(),
        Some(it) => it
            .try_into()
            .map_err(|_| format!("{EXCLUDED} isn't a table of paths and reasons"))?,
    };
    let shadow: Vec<String> = match all.remove(SHADOW) {
        None => Vec::new(),
        Some(it) => it
            .try_into()
            .map_err(|_| format!("{SHADOW} isn't a list of paths"))?,
    };
    let mut wrong = Vec::new();
    // Only a crate is a folder below `rattle`. The other subjects are files of MIR.
    let covered: BTreeMap<_, _> = all.iter().filter(|it| !it.0.ends_with(".mir")).collect();
    let mut places: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let listed = covered.keys().map(|it| (it.as_str(), "a table"));
    let listed = listed.chain(excluded.keys().map(|it| (it.as_str(), EXCLUDED)));
    for (path, place) in listed.chain(shadow.iter().map(|it| (it.as_str(), SHADOW))) {
        places.entry(path).or_default().push(place);
    }
    for (path, own) in &places {
        if own.len() > 1 {
            wrong.push(format!(
                "{path} is in {}, and belongs in one",
                own.join(" and ")
            ));
        }
        if !crates.contains_key(*path) {
            wrong.push(format!(
                "{path} has no [rs], [c] or [js], so take it off the list"
            ));
        }
    }
    for path in &shadow {
        if !FROZEN.contains(&path.as_str()) {
            wrong.push(format!(
                "{path} is no frozen port, and {SHADOW} takes no new entry"
            ));
        }
    }
    for (path, why) in &excluded {
        if why.trim().is_empty() {
            wrong.push(format!("{path} is excluded without a reason"));
        }
    }
    for (path, section) in crates {
        if !places.contains_key(path.as_str()) {
            wrong.push(format!("{path} has {section:?} exports that nothing validates: give it a table in the coverage file"));
        }
        let Some(own) = covered.get(path) else {
            continue;
        };
        let is = |own: Option<&toml::Value>| own.and_then(toml::Value::as_bool) == Some(true);
        if is(own.get("c")) != (*section == Section::C) {
            wrong.push(format!(
                "{path}: `c = true` is for a crate with a [c], and for each of those"
            ));
        }
        // Without it nothing looks at the wrappers and layouts that JavaScript gets.
        if *section == Section::Js && !is(own.get("wasm32").and_then(|it| it.get("web"))) {
            wrong.push(format!(
                "{path}: a [js] needs `web = true` in its wasm32 table"
            ));
        }
    }
    let counts = Counts {
        covered: covered.len(),
        excluded: excluded.len(),
        shadow: shadow.len(),
    };
    Ok((wrong, excluded, counts))
}

/// Says why an exclusion no longer holds. `walked` is what stopped the checker, if anything did.
fn stale(path: &str, target: Target, why: &str, walked: Result<()>) -> Option<String> {
    let name = target.name();
    match walked {
        Ok(()) => Some(format!(
            "{path} for {name}: nothing stops the checker now, so cover it"
        )),
        Err(own) if own.contains(why) => None,
        Err(own) => Some(format!(
            "{path} for {name}: it isn't `{why}` that stops the checker, but {own}"
        )),
    }
}

/// Checks the file against `rattle`, and that each exclusion still has its reason. Prints what is wrong.
pub fn check(
    root: &Path,
    file: &Path,
    package: impl Fn(&str) -> Result<Package> + Sync,
) -> Result<bool> {
    let text = std::fs::read_to_string(file).map_err(|it| format!("{file:?}: {it}"))?;
    let mut crates = BTreeMap::new();
    scan(root, "rattle", &mut crates)?;
    let (mut wrong, excluded, counts) =
        compare(&text, &crates).map_err(|it| format!("{file:?}: {it}"))?;
    // All that `--all-targets` has, so that an exclusion ends once any of them passes.
    let targets = super::all_targets();
    let known = excluded.iter().filter(|it| crates.contains_key(it.0));
    let runs: Vec<_> = known
        .flat_map(|it| targets.clone().map(move |target| (it, target)))
        // A C binding has no wasm32.
        .filter(|((path, _), target)| crates[*path] != Section::C || *target != Target::Wasm32)
        .collect();
    let stops = |path: &str, target| {
        let subject = Subject::of_crate(&root.join(path), package(path)?, target, &[])?;
        subject.walk(Default::default()).map(drop)
    };
    std::thread::scope(|scope| {
        let threads: Vec<_> = runs
            .iter()
            .map(|((path, why), target)| {
                scope.spawn(|| stale(path, *target, why, stops(path, *target)))
            })
            .collect();
        for it in threads {
            wrong.extend(it.join().map_err(|_| "a check panicked".to_owned())?);
        }
        Ok::<_, String>(())
    })?;
    let wrong: BTreeSet<String> = wrong.into_iter().collect();
    for it in &wrong {
        println!("  {it}");
    }
    println!(
        "{} crates: {} covered, {} excluded, {} frozen shadow ports",
        crates.len(),
        counts.covered,
        counts.excluded,
        counts.shadow
    );
    Ok(wrong.is_empty())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod test;
