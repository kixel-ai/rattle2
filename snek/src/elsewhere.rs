//! `snek status` on a host that can't run Rattle, where nothing is ever proven: which MIR Git and this host have.

use crate::mir::{self, Mirs};
use crate::repo::Repo;
use crate::report::{self, Line};
use crate::{Chosen, affected, cache, json};
use anyhow::{Context, Result};
use snek::ledger::{Standing, Target};
use snek::manifest::Manifest;
use std::collections::BTreeMap;

#[cfg(test)]
mod test;

/// Prints what `snek status` does elsewhere, in which all is unknown, and then what there is of each program's MIR.
pub fn status(chosen: &Chosen, target: Option<Target>) -> Result<()> {
    let repo = Repo::find()?;
    let manifest = repo.manifest()?;
    let mut folders: Vec<_> = manifest.crates().map(str::to_owned).collect();
    if !chosen.crates.is_empty() {
        let named = chosen.crates.iter();
        let named = named.map(|it| affected::named(&repo, &manifest, it));
        folders = named.collect::<Result<_>>()?;
    }
    let is_asked = target.is_none_or(|it| it == Target::Mir);
    let lines = folders.iter().filter(|_| is_asked).map(|it| Line {
        folder: repo.path(it),
        target: Some(Target::Mir),
        standing: Standing::Unknown,
    });
    let lines: Vec<_> = lines.collect();
    if chosen.json {
        println!("{}", json(&lines)?);
        return Ok(());
    }
    print!("{}", report::ledger(&lines, &BTreeMap::new()));
    if is_asked {
        let mirs = Mirs::new(&cache()?, mir::Kind::Mir);
        for it in of_programs(&repo, &manifest, &folders, &mirs)? {
            println!("{it}");
        }
    }
    println!("Rattle runs only on x86-64 Linux, so nothing can be proven here");
    Ok(())
}

/// A line for each of these folders whose MIR we keep.
fn of_programs(
    repo: &Repo,
    manifest: &Manifest,
    folders: &[String],
    mirs: &Mirs,
) -> Result<Vec<String>> {
    let (mut sources, mut lines) = (repo.sources()?, Vec::new());
    for folder in folders {
        let Some(name) = manifest.kept_in(folder) else {
            continue;
        };
        let what = if affected::is_stale(repo, manifest, &mut sources, folder)? {
            "Git has no MIR of these sources".to_owned()
        } else {
            let digest = mir::committed(&repo.folder(folder)).context("Git has its sources")?;
            let short = digest.to_string();
            match mirs.read(digest) {
                Some(_) => {
                    format!("Git has the MIR {short:.12} of these sources, and so has this host")
                }
                None => format!(
                    "Git has the MIR {short:.12} of these sources, which `snek fetch {name}` gets"
                ),
            }
        };
        lines.push(format!("{}: {what}", repo.path(folder)));
    }
    Ok(lines)
}
