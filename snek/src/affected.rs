//! Which programs have the MIR of other sources, or files of no one proof, for `snek prove --write` with `--stale` or `--affected`
//! and for `snek list --stale`.

use crate::bundle;
use crate::external;
use crate::glue;
use crate::lines;
use crate::mir;
use crate::repo::{self, Repo, Sources};
use anyhow::{Context, Result, bail};
use snek::manifest::Manifest;
use std::collections::BTreeSet;
use std::fs;

#[cfg(test)]
mod test;

/// Whether Git has the MIR of this program of other sources than these, or none.
pub fn is_stale(
    repo: &Repo,
    manifest: &Manifest,
    sources: &mut Sources<'_>,
    folder: &str,
) -> Result<bool> {
    let place = repo.folder(folder).join("mir");
    let was = fs::read_to_string(place.join(repo::SOURCES_FILE)).unwrap_or_default();
    let now = sources.of(manifest, folder)?;
    if manifest.is_resolved() {
        return Ok(was != now);
    }
    // A host that proves nothing never gets the other repositories. Their commits decide what is in them, so it is enough that
    // the MIR is of those commits.
    let (outside, mut here): (Vec<_>, Vec<_>) = was
        .split_inclusive('\n')
        .partition(|it| external::is_outside(it));
    let chain = manifest.declared(folder).context("it is a crate")?;
    let wanted: BTreeSet<_> = if manifest.is_resolved() {
        chain
            .iter()
            .filter_map(|it| manifest.outside(it))
            .flat_map(|it| it.files.keys())
            .filter(|path| path.ends_with("snek.toml"))
            .cloned()
            .collect()
    } else {
        chain
            .iter()
            .filter_map(|it| {
                let name = it.strip_prefix("external/").unwrap_or(it);
                manifest.root().external.get(name)
            })
            .flat_map(|pin| [format!("{}:{}/snek.toml", pin.rev, pin.path)])
            .collect()
    };
    // A non-resolved manifest cannot know the hashes of an external checkout,
    // but it can and must know exactly which pinned dependency manifests were
    // part of the proof. Matching one suffix used to let an added or removed
    // external dependency pass silently.
    let has: BTreeSet<_> = outside
        .iter()
        .filter_map(|line| line.trim_end().split_once("  ").map(|(_, path)| path))
        .filter(|path| path.ends_with("/snek.toml"))
        .map(ToOwned::to_owned)
        .collect();
    let wanted_paths: BTreeSet<_> = wanted
        .iter()
        .filter_map(|it| it.split_once(':').map(|(_, path)| path))
        .collect();
    let has_direct: BTreeSet<_> = has
        .iter()
        .filter(|path| {
            path.split_once(':')
                .is_some_and(|(_, path)| wanted_paths.contains(path))
        })
        .cloned()
        .collect();
    let is_whole = if manifest.is_resolved() {
        wanted == has
    } else {
        wanted == has_direct
    };
    // Nor does it know which of the crates that `snek` can bring they use, so it takes one that is there whole and as it is now.
    for it in bundle::CRATES {
        let folder = format!("rattle/{it}");
        if !outside.is_empty() && !chain.iter().any(|own| own == &folder) {
            let lines = sources.below(manifest, &folder)?;
            if lines.iter().all(|line| here.contains(&line.as_str())) {
                here.retain(|line| !lines.iter().any(|it| it == line));
            }
        }
    }
    Ok(here.concat() != now || !is_whole)
}

/// The same, or whether what is beside the MIR, or its lines, isn't of that one proof, as a merge can leave them, or has cases
/// that are still in conflict or that no run would take, as after `--bootstrap-cases`.
fn is_outdated(
    repo: &Repo,
    manifest: &Manifest,
    sources: &mut Sources<'_>,
    conflicted: &BTreeSet<String>,
    folder: &str,
) -> Result<bool> {
    Ok(conflicted.contains(folder)
        || is_stale(repo, manifest, sources, folder)?
        || mir::committed(&repo.folder(folder)).is_err()
        || repo
            .whole_cases(folder, &repo::wanted(manifest, folder)?)
            .is_err()
        || (lines::path(repo, folder).exists() && lines::committed(repo, folder).is_err()))
}

/// The name and folder of each program that we translate whose files `snek prove --write` has to write again.
///
/// What `snek ffi` writes is written again from the MIR of other crates, if that is of their sources. So this fails if this host
/// lacks that MIR: without it, nothing can tell whether the MIR of what is written from it is stale.
pub fn stale_programs(repo: &Repo, manifest: &Manifest) -> Result<Vec<(String, String)>> {
    let (mut stale, mut after) = (BTreeSet::new(), Vec::new());
    let mut sources = repo.sources()?;
    let conflicted = repo.conflicted_cases(manifest.kept().map(|it| it.1))?;
    for (_, folder) in manifest.kept() {
        let chain = manifest.chain(folder).context("it is a crate")?;
        let generated = glue::among(manifest, chain.iter().map(String::as_str));
        if generated.is_empty() {
            if is_outdated(repo, manifest, &mut sources, &conflicted, folder)? {
                stale.insert(folder);
            }
            continue;
        }
        let mut given = BTreeSet::new();
        for it in generated.iter().filter_map(|it| manifest.generated(it)) {
            given.extend(glue::given(repo, manifest, it)?);
        }
        let generated = generated.into_iter().map(str::to_owned);
        after.push((folder, generated.collect::<BTreeSet<_>>(), given));
    }
    // Nobody can write these before that MIR is there, and then they may be others.
    after.retain(|(folder, _, given)| {
        let is_of_stale = given.iter().any(|it| stale.contains(it.as_str()));
        if is_of_stale {
            stale.insert(folder);
        }
        !is_of_stale
    });
    let generated = after.iter().flat_map(|it| &it.1).map(String::as_str);
    let failed = glue::try_write(repo, manifest, &generated.collect());
    if !failed.is_empty() {
        let (mut names, mut lacking) = (BTreeSet::new(), BTreeSet::new());
        for (folder, generated, given) in &after {
            if generated.iter().any(|it| failed.contains_key(it)) {
                names.extend(manifest.kept_in(folder));
                let is_lacking = |it: &&String| rattle_ir::proof::json(&repo.folder(it)).is_err();
                let folders = given.iter().filter(is_lacking);
                lacking.extend(folders.filter_map(|it| manifest.kept_in(it)));
            }
        }
        let whys: BTreeSet<_> = failed.into_values().collect();
        let whys = Vec::from_iter(whys).join("\n");
        let names = Vec::from_iter(names).join(" ");
        if lacking.is_empty() {
            bail!("can't tell whether the MIR of {names} is stale:\n{whys}");
        }
        let lacking = Vec::from_iter(lacking).join(" ");
        bail!(
            "can't tell whether the MIR of {names} is stale, as this host lacks the MIR that they are written from. Run `snek fetch {lacking}` first:\n{whys}"
        );
    }
    let mut sources = repo.sources()?;
    for (folder, ..) in after {
        if is_outdated(repo, manifest, &mut sources, &conflicted, folder)? {
            stale.insert(folder);
        }
    }
    let all = manifest.kept().filter(|it| stale.contains(it.1));
    Ok(all
        .map(|(name, folder)| (name.to_owned(), folder.to_owned()))
        .collect())
}

/// The folders of the crates that these words name, and then those of the programs that we translate which use one of them and
/// whose MIR is stale, or beside files of another proof.
pub fn folders(repo: &Repo, manifest: &Manifest, words: &[String]) -> Result<Vec<String>> {
    let mut found = Vec::new();
    for word in words {
        let folder = named(repo, manifest, word)?;
        if !found.contains(&folder) {
            found.push(folder);
        }
    }
    let changed: BTreeSet<_> = found.iter().cloned().collect();
    let (mut sources, mut stale) = (repo.sources()?, Vec::new());
    let conflicted = repo.conflicted_cases(manifest.kept().map(|it| it.1))?;
    for (name, folder) in manifest.kept() {
        let mut chain = manifest.chain(folder).context("it is a crate")?;
        let generated = manifest.generated(folder);
        if let Some(it) = generated {
            chain.extend(glue::given(repo, manifest, it)?);
        }
        if changed.contains(folder) || !chain.iter().any(|it| changed.contains(it)) {
            continue;
        }
        // What `snek ffi` writes depends on the MIR that this very run makes.
        if generated.is_some() {
            stale.push(name);
            found.push(folder.to_owned());
            continue;
        }
        if is_outdated(repo, manifest, &mut sources, &conflicted, folder)? {
            stale.push(name);
            found.push(folder.to_owned());
        }
    }
    if !stale.is_empty() {
        eprintln!(
            "these use them, and have the MIR of other sources or are written from theirs, so they are proved too: {}",
            stale.join(" ")
        );
    }
    Ok(found)
}

/// The folder of a crate, by its name or by a path to it.
pub fn named(repo: &Repo, manifest: &Manifest, word: &str) -> Result<String> {
    let by_name = manifest.folder(word);
    if by_name.is_err()
        && word.contains(std::path::is_separator)
        && let Ok(path) = fs::canonicalize(word)
        && let Ok(inside) = path.strip_prefix(fs::canonicalize(&repo.root)?)
        && let Some(folder) = repo::manifest_folder(manifest, inside)
    {
        return Ok(folder.to_owned());
    }
    Ok(by_name?.to_owned())
}
