//! The crates that `snek ffi` writes and Git doesn't have whole, as `generated` in their `snek.toml` says.
//!
//! What Rattle sees of them is written again from the MIR of the crates that they are for, before anything reads it. Their
//! `sources.sha256` has its hashes under the same paths as if Git had it, so a `snek ffi` that writes something else makes their MIR
//! stale, like an edit does.

use crate::mir::{self, Mirs};
use crate::parallel;
use crate::repo::{PARTS, Repo, Written};
use anyhow::{Context, Result, bail};
use snek::manifest::{Generated, Manifest, name_of, normalize_name};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;

#[cfg(test)]
mod test;

/// The file that makes a folder a library of several crates.
const LIBRARY: &str = "library.toml";

/// Those of these folders in rattle/ that Git doesn't have whole.
pub fn among<'a>(
    manifest: &Manifest,
    folders: impl IntoIterator<Item = &'a str>,
) -> BTreeSet<&'a str> {
    let folders = folders.into_iter();
    folders
        .filter(|it| manifest.generated(it).is_some())
        .collect()
}

/// Rebuild generated crates for the named packages before anything checks or
/// consumes their source ledgers.
pub fn stage_for_names(repo: &Repo, manifest: &Manifest, names: &[String]) -> Result<()> {
    let folders: Vec<_> = names
        .iter()
        .map(|name| manifest.folder(name).map(str::to_owned))
        .collect::<std::result::Result<_, _>>()?;
    let chains: Vec<_> = folders.iter().filter_map(|it| manifest.chain(it)).collect();
    let generated = among(manifest, chains.iter().flatten().map(String::as_str));
    write_all(repo, manifest, &generated)
}

/// The folders in rattle/ of the crates whose MIR this is written from.
pub fn given(repo: &Repo, manifest: &Manifest, it: &Generated) -> Result<Vec<String>> {
    let path = repo.root.join(&it.from).join(LIBRARY);
    if !path.exists() {
        return Ok([manifest.folder(&it.from)?.to_owned()].into());
    }
    #[derive(serde::Deserialize)]
    struct Library {
        crates: Vec<Listed>,
    }
    #[derive(serde::Deserialize)]
    struct Listed {
        #[serde(rename = "crate")]
        name: String,
    }
    let text =
        fs::read_to_string(&path).with_context(|| format!("can't read {}", path.display()))?;
    let library: Library =
        toml::from_str(&text).with_context(|| format!("can't read {}", path.display()))?;
    let mut folders = Vec::new();
    for it in &library.crates {
        let folder = manifest.folder(&it.name)?;
        // One without a proof of its own is a part of another's.
        if manifest.kept_in(folder).is_some() {
            folders.push(folder.to_owned());
        }
    }
    Ok(folders)
}

/// The files outside rattle/ that decide what is written, by their paths in the repository.
pub fn read(repo: &Repo, manifest: &Manifest) -> BTreeSet<String> {
    let all = manifest.crates().filter_map(|it| manifest.generated(it));
    let files = all.flat_map(|it| [LIBRARY, "snek.toml"].map(|file| format!("{}/{file}", it.from)));
    files.filter(|it| repo.root.join(it).is_file()).collect()
}

/// Whether this host has the MIR that these are written from.
pub fn can_write(
    repo: &Repo,
    manifest: &Manifest,
    folders: &BTreeSet<&str>,
    mirs: &Mirs,
) -> Result<bool> {
    for it in folders.iter().filter_map(|it| manifest.generated(it)) {
        for folder in given(repo, manifest, it)? {
            if !mir::committed(&repo.folder(&folder)).is_ok_and(|it| mirs.renew(it)) {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// Writes these crates for this run, all or none of each library's. Gives why for those that it can't.
pub fn try_write(
    repo: &Repo,
    manifest: &Manifest,
    folders: &BTreeSet<&str>,
) -> BTreeMap<String, String> {
    try_write_with(repo, manifest, folders, false)
}

fn try_write_with(
    repo: &Repo,
    manifest: &Manifest,
    folders: &BTreeSet<&str>,
    fetch_external: bool,
) -> BTreeMap<String, String> {
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for folder in folders {
        if let Some(it) = manifest.generated(folder) {
            groups.entry(it).or_default().push(*folder);
        }
    }
    let groups: Vec<_> = groups.into_iter().collect();
    let done = parallel(&groups, |(it, own)| {
        write(repo, manifest, it, own, fetch_external)
    });
    let failed = groups.iter().zip(done).filter_map(|(group, done)| {
        let why = format!("{:#}", done.err()?);
        Some(
            group
                .1
                .iter()
                .map(move |it| ((*it).to_owned(), why.clone())),
        )
    });
    failed.flatten().collect()
}

/// Writes all of these for this run using only cached external sources.
pub fn write_all(repo: &Repo, manifest: &Manifest, folders: &BTreeSet<&str>) -> Result<()> {
    write_all_with(repo, manifest, folders, false)
}

/// Writes all of these for `snek fetch`, fetching external commits on demand only for generated
/// glue crates whose exported FFI surface references an `[external]` crate.
pub fn write_all_fetching(
    repo: &Repo,
    manifest: &Manifest,
    folders: &BTreeSet<&str>,
) -> Result<()> {
    write_all_with(repo, manifest, folders, true)
}

fn write_all_with(
    repo: &Repo,
    manifest: &Manifest,
    folders: &BTreeSet<&str>,
    fetch_external: bool,
) -> Result<()> {
    let failed = try_write_with(repo, manifest, folders, fetch_external);
    if failed.is_empty() {
        return Ok(());
    }
    let whys: BTreeSet<_> = failed.values().map(String::as_str).collect();
    let whys: Vec<_> = whys.into_iter().collect();
    bail!("{}", whys.join("\n"))
}

/// Writes the crates of one library for one language.
fn write(
    repo: &Repo,
    manifest: &Manifest,
    it: &Generated,
    folders: &[&str],
    fetch_external: bool,
) -> Result<()> {
    let failed = || {
        let folders: Vec<_> = folders.iter().map(|it| repo.path(it)).collect();
        format!(
            "can't write {}, which Git doesn't have whole",
            folders.join(" and ")
        )
    };
    let files = files(repo, manifest, it, fetch_external).with_context(failed)?;
    let on_disk = |path: &str| {
        path.split_once('/')
            .and_then(|(folder, inside)| {
                manifest
                    .folder(folder)
                    .ok()
                    .map(|folder| repo.folder(folder).join(inside))
            })
            .unwrap_or_else(|| repo.folder(path))
    };
    let mut crates = BTreeMap::<&str, Written>::new();
    for (path, text) in &files {
        let (folder, inside) = path.split_once('/').context("a file of no crate")?;
        if inside
            .split('/')
            .next()
            .is_some_and(|it| PARTS.contains(&it))
        {
            let own = crates.entry(folder).or_default();
            own.insert(inside.to_owned(), text.clone());
        } else if fs::read_to_string(on_disk(path)).ok().as_ref() != Some(text) {
            // The rest of `snek` already goes by what Git has.
            // With the crates that it is for, whose MIR may be new too and not uploaded yet.
            let given = given(repo, manifest, it)?;
            let given: Vec<_> = given.iter().map(|it| name_of(it)).collect();
            bail!(
                "{} isn't what `snek ffi` writes now. Run `snek ffi {} --lang {}`, and then `snek prove --write --affected --upload {}`",
                repo.path(path),
                it.from,
                it.lang.word(),
                given.join(" ")
            );
        }
    }
    for folder in folders {
        let wanted = normalize_name(folder).map_err(|error| anyhow::anyhow!(error))?;
        if !crates
            .keys()
            .any(|it| normalize_name(it).ok().as_deref() == Some(wanted.as_str()))
        {
            bail!(
                "`snek ffi {} --lang {}` no longer writes {}, so delete that",
                it.from,
                it.lang.word(),
                repo.path(folder)
            );
        }
    }
    for (folder, files) in crates {
        let folder = manifest.folder(folder)?.to_owned();
        repo.set_written(&folder, files)?;
    }
    Ok(())
}

#[cfg(feature = "ffi")]
fn files(
    repo: &Repo,
    manifest: &Manifest,
    it: &Generated,
    fetch_external: bool,
) -> Result<Vec<(String, String)>> {
    crate::ffi::generated(repo, manifest, it, fetch_external)
}

#[cfg(not(feature = "ffi"))]
fn files(_: &Repo, _: &Manifest, _: &Generated, _: bool) -> Result<Vec<(String, String)>> {
    bail!("this `snek` was built without its `ffi` feature")
}
