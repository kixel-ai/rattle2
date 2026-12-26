//! Links the foreign code of a program, with the script that its `snek.toml` names.
//!
//! That is ours, and puts what it runs into a sandbox itself. It sees this checkout, so unlike any other step it could read
//! what isn't in its key. The `[foreign]` of the `snek.toml` has to name all of that.

use crate::repo::{Repo, place};
use crate::store::{Store, copy};
use anyhow::{Context, Result, ensure};
use snek::Digest;
use snek::session::Outputs;
use std::fs::{self, File};
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[cfg(test)]
mod test;

/// Puts what Rattle wrote where the script expects it, and returns where each input is.
pub fn bring(
    program: &str,
    inputs: &Outputs,
    repo: &Repo,
    store: &Store,
) -> Result<Vec<(PathBuf, Digest)>> {
    let written = repo.root.join(format!(".tmp/proofs/{program}.foreign"));
    let mut files = Vec::new();
    for (path, digest) in inputs {
        let file = match path.strip_prefix("/proofs/") {
            Some(name) => {
                let to = written.join(name);
                let from = store.file(*digest)?;
                place(&to, |file| copy(&mut File::open(from)?, file).map(drop))?;
                to
            }
            None => repo.root.join(path),
        };
        files.push((file, *digest));
    }
    Ok(files)
}

/// Runs the script for this program, and returns the image and what the script printed. Any error is of the link, and says
/// nothing about the program's proof.
pub fn link(
    program: &str,
    script: &str,
    inputs: &Outputs,
    repo: &Repo,
    store: &Store,
) -> Result<(Digest, String)> {
    let files = bring(program, inputs, repo, store)?;
    let image = store.temporary()?;
    let done = Command::new("bash")
        .arg(repo.root.join(script))
        .arg(image.path())
        .current_dir(&repo.root)
        .stdin(Stdio::null())
        .output()?;
    let text = [done.stdout, done.stderr].map(|it| String::from_utf8_lossy(&it).into_owned());
    let text = text.concat();
    ensure!(
        done.status.success(),
        "{script} ended with {}:\n{text}",
        done.status
    );
    // The key has what was there before.
    for (path, digest) in files {
        ensure!(
            crate::hash(&path).ok() == Some(digest),
            "{} changed while the image was linked, so prove it again",
            path.display()
        );
    }
    let size = fs::metadata(image.path()).context("the script deleted the image")?;
    ensure!(size.len() > 0, "{script} wrote no image");
    let digest = crate::hash(image.path())?;
    store.add(digest, image)?;
    Ok((digest, text))
}
