//! The `snek explain` command.

use super::super::*;
use snek::manifest::module_name;

pub(crate) fn run(chosen: Chosen, target: Option<Target>) -> Result<ExitCode> {
    let repo = Repo::find()?;
    let manifest = repo.manifest()?;
    let folders = manifest.crates().map(|it| repo.path(it));
    let folders: BTreeMap<_, _> = folders.map(|it| (module_name(&it), it)).collect();
    let mut asked = Vec::new();
    for word in &chosen.crates {
        asked.push(if word.contains('/') {
            let folder = fs::canonicalize(word).with_context(|| format!("no folder {word}"))?;
            let folder = folder
                .strip_prefix(fs::canonicalize(&repo.root)?)
                .context("only crates of this checkout have records")?;
            folder.display().to_string()
        } else {
            repo.path(manifest.folder(word)?)
        });
    }
    let is_all = asked.is_empty();
    if is_all {
        asked.extend(folders.values().cloned());
    }
    let mut found = Vec::new();
    for folder in asked {
        let before = found.len();
        for it in Target::ALL
            .into_iter()
            .filter(|it| target.is_none_or(|only| *it == only))
        {
            if let Some(record) = repo.record(&folder, it)? {
                found.push(Explained {
                    folder: folder.clone(),
                    target: it,
                    record,
                });
            }
        }
        ensure!(
            is_all || found.len() > before,
            "nothing ran here for {folder}"
        );
    }
    if chosen.json {
        println!("{}", json(&found)?);
    } else {
        for it in &found {
            print!(
                "{}",
                report::explain(&it.folder, it.target, &it.record, &folders)
            );
        }
    }
    Ok(ExitCode::SUCCESS)
}
