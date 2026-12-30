//! Fetches and verifies the pinned source and standard library bundle.

use crate::http;
use crate::repo::{Pins, output};
use crate::store::{Store, hash};
use anyhow::{Context, Result, ensure};
use snek::Digest;

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(test)]
mod test;

/// Our fork, which has the source of every commit that we pin.
const SOURCE: &str = "https://github.com/kixel-ai/rattle";

/// Shares the run's pin list without sharing a namespace with any step key.
pub fn commit_key(commit: &str) -> Digest {
    Digest::of_parts([b"rattle-commit\0".as_slice(), commit.as_bytes()])
}

/// Whether the pinned Rattle is here.
pub fn is_here(pins: &Pins) -> bool {
    pins.checkout.exists() && pins.stdlib.exists()
}

/// Gets the pinned Rattle, unless it is here: its source, and our bundle of this host's compiler and its proven standard library.
/// Each has to have its pinned hash. What is in place never changes, and others may use it.
pub fn fetch(pins: &Pins, store: &Store) -> Result<()> {
    store.toolchain(&pins.commit)?;
    if is_here(pins) {
        return check(pins, &pins.stdlib);
    }
    let cache = pins.checkout.parent().context("it is in the cache")?;
    fs::create_dir_all(cache)?;
    // Each run has a folder of its own, so none can disturb another.
    let work = tempfile::Builder::new().prefix("work.").tempdir_in(cache)?;
    if !pins.stdlib.exists() {
        eprintln!("getting Rattle's compiler and standard library, of 450 MB");
        let bundle = download(pins, work.path())?;
        unpack(&bundle, pins, work.path())?;
        let staged = work.path().join("stdlib");
        check(pins, &staged)?;
        settle(&staged, &pins.stdlib)?;
    }
    check(pins, &pins.stdlib)?;
    if !pins.checkout.exists() {
        eprintln!("getting Rattle's source");
        let new = work.path().join("new");
        source(&pins.commit, &new)?;
        let build = new.join("rattle/build");
        fs::create_dir(&build)?;
        let compiler = build.join("rattle");
        // It keeps its mode, which lets it run.
        fs::copy(pins.stdlib.join("rattle"), &compiler)?;
        settle(&new, &pins.checkout)?;
    }
    Ok(())
}

/// That the compiler in the bundle is the pinned one, also in a bundle that was here for another pin.
fn check(pins: &Pins, folder: &Path) -> Result<()> {
    let found = hash(&File::open(folder.join("rattle"))?)?;
    ensure!(
        found == pins.compiler,
        "the compiler in {} has the hash {found}, and not the pinned {}",
        folder.display(),
        pins.compiler
    );
    Ok(())
}

/// Puts a finished folder in its place, or finds that another run did.
fn settle(from: &Path, to: &Path) -> Result<()> {
    freeze(from)?;
    match fs::rename(from, to) {
        Ok(()) => freeze_root(to),
        Err(_) if to.exists() => Ok(()),
        it => it.with_context(|| format!("can't put {} in place", to.display())),
    }
}

fn freeze(path: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                let path = entry.path();
                freeze(&path)?;
                fs::set_permissions(path, fs::Permissions::from_mode(0o555))?;
            } else if entry.file_type()?.is_file() {
                let mode = entry.metadata()?.permissions().mode();
                fs::set_permissions(
                    entry.path(),
                    fs::Permissions::from_mode(if mode & 0o111 != 0 { 0o555 } else { 0o444 }),
                )?;
            }
        }
    }
    Ok(())
}

fn freeze_root(path: &Path) -> Result<()> {
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;
    #[cfg(unix)]
    fs::set_permissions(path, fs::Permissions::from_mode(0o555))?;
    Ok(())
}

fn key(pins: &Pins) -> String {
    format!("stdlib-{}.tar.zst", pins.stdlib_hash)
}

fn download(pins: &Pins, work: &Path) -> Result<PathBuf> {
    let base = pins
        .mir_url
        .as_deref()
        .context("mir-url must be set in snek.toml")?;
    let url = format!("{}/{}", base.trim_end_matches('/'), key(pins));
    let path = work.join("stdlib.tar.zst");
    http::get(&url, &path)?;
    Ok(path)
}

fn verify(bundle: &Path, pins: &Pins) -> Result<()> {
    let found = hash(&File::open(bundle)?)?.to_string();
    ensure!(
        found == pins.stdlib_hash,
        "the bundle has the hash {found}, and not the pinned {}",
        pins.stdlib_hash
    );
    Ok(())
}

fn unpack(bundle: &Path, pins: &Pins, work: &Path) -> Result<()> {
    verify(bundle, pins)?;
    tar::Archive::new(zstd::Decoder::new(File::open(bundle)?)?).unpack(work)?;
    Ok(())
}

/// The files of this commit of Rattle's, without Git's own.
fn source(commit: &str, to: &Path) -> Result<()> {
    let git = |words: &[&str]| {
        let mut git = Command::new("git");
        // A hook that runs `snek` has these, and they name the user's own repository.
        for (name, _) in std::env::vars_os() {
            if name.as_encoded_bytes().starts_with(b"GIT_") {
                git.env_remove(name);
            }
        }
        output(git.arg("-C").arg(to).args(words))
    };
    fs::create_dir(to)?;
    git(&["init", "-q"])?;
    git(&["fetch", "-q", "--depth", "1", SOURCE, commit])?;
    git(&["checkout", "-q", "FETCH_HEAD"])?;
    Ok(fs::remove_dir_all(to.join(".git"))?)
}
