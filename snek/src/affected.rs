//! Which programs a changed crate leaves with the MIR of older sources, for `snek prove --write --affected`.

use crate::bundle;
use crate::external;
use crate::mir;
use crate::repo::{self, Repo, Sources};
use anyhow::{Context, Result};
use snek::manifest::{Manifest, Outside};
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
    let mut wanted = chain.iter().filter_map(|it| manifest.outside(it));
    let has = |it: &Outside| {
        let file = format!("  {}/snek.toml\n", it.from.place());
        outside.iter().any(|it| it.ends_with(&file))
    };
    let is_whole = match wanted.clone().next() {
        Some(_) => wanted.all(has),
        None => outside.is_empty(),
    };
    // Nor does it know which of the crates that `snek` can bring they use, so it takes one that is there whole and as it is now.
    for it in bundle::CRATES {
        if !outside.is_empty() && !chain.iter().any(|own| own == it) {
            let lines = sources.below(manifest, it)?;
            if lines.iter().all(|line| here.contains(&line.as_str())) {
                here.retain(|line| !lines.iter().any(|it| it == line));
            }
        }
    }
    Ok(here.concat() != now || !is_whole)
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
    for (name, folder) in manifest.kept() {
        let chain = manifest.chain(folder).context("it is a crate")?;
        if changed.contains(folder) || !chain.iter().any(|it| changed.contains(it)) {
            continue;
        }
        if is_stale(repo, manifest, &mut sources, folder)?
            || mir::committed(&repo.folder(folder)).is_err()
        {
            stale.push(name);
            found.push(folder.to_owned());
        }
    }
    if !stale.is_empty() {
        eprintln!(
            "these use them and have the MIR of other sources, so they are proved too: {}",
            stale.join(" ")
        );
    }
    Ok(found)
}

/// The folder of a crate, by its name or by a path to it.
pub fn named(repo: &Repo, manifest: &Manifest, word: &str) -> Result<String> {
    let by_name = manifest.folder(word);
    if by_name.is_err()
        && word.contains('/')
        && let Ok(path) = fs::canonicalize(word)
        && let Ok(inside) = path.strip_prefix(fs::canonicalize(&repo.root)?.join(&repo.crates_dir))
        && let Some(folder) = inside.to_str().filter(|it| manifest.has(it))
    {
        return Ok(folder.to_owned());
    }
    Ok(by_name?.to_owned())
}
