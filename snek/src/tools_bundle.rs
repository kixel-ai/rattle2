//! LLVM 23 and Binaryen 133 for hosts that lack them: the pinned bundle that `snek/tools-bundle/bundle.py` makes, kept in
//! `~/.cache/snek/tools`. What is on `PATH` comes first, and with that nothing is downloaded.
//!
//! No proof covers these programs, nor what they make. The hash only says that a bundle is the one that was pinned.

use crate::repo::{Repo, ToolPin};
use crate::store::{Store, hash};
use crate::{http, toolchain};
use anyhow::{Context, Result, bail, ensure};
use mir2llvm::tools;
use snek::manifest::Root;
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Mutex, PoisonError};
use std::time::SystemTime;

#[cfg(test)]
mod test;

/// What keeps this from downloading anything.
const NO_DOWNLOAD: &str = "SNEK_NO_DOWNLOAD";

/// What to do on a host that no bundle is for.
const INSTEAD: &str =
    "put LLVM 23 and Binaryen 133 on PATH, or run `nix profile add github:kixel-ai/snek`";

/// The bundle that a repository gives this host, or `snek` itself outside any. While this lives, no collection deletes the one in use.
pub struct ToolsBundle {
    /// Why there is none matters only to who needs one.
    pin: Result<ToolPin, String>,
    /// `~/.cache/snek`.
    cache: PathBuf,
    is_offline: bool,
    lease: Mutex<Option<(PathBuf, Store)>>,
}

impl ToolsBundle {
    pub fn of(root: Option<&Root>, cache: PathBuf) -> Self {
        Self {
            pin: Repo::tool_pin(root).map_err(|it| format!("{it:#}")),
            cache,
            is_offline: is_truthy(std::env::var_os(NO_DOWNLOAD).as_deref()),
            lease: Mutex::new(None),
        }
    }

    /// Refuses network downloads even when `SNEK_NO_DOWNLOAD` is unset.
    pub(crate) fn offline(mut self) -> Self {
        self.is_offline = true;
        self
    }

    /// Whether a pinned bundle can supply the LLVM tools on this host (already cached or downloadable).
    pub(crate) fn can_supply(&self) -> bool {
        let Ok(pin) = &self.pin else {
            return false;
        };
        if !self.is_offline {
            return true;
        }
        Store::open(&self.cache, SystemTime::now())
            .and_then(|store| store.tools(pin.sha256))
            .is_ok_and(|folder| folder.exists())
    }

    /// Whether using the pinned bundle on this host still requires downloading it via `curl`.
    pub(crate) fn needs_download(&self) -> bool {
        let Ok(pin) = &self.pin else {
            return false;
        };
        if self.is_offline {
            return false;
        }
        Store::open(&self.cache, SystemTime::now())
            .and_then(|store| store.tools(pin.sha256))
            .is_ok_and(|folder| !folder.exists())
    }

    /// Has this process run these programs of `mir2llvm::tools`: those on `PATH` if all are the tested versions, or else all of
    /// the bundle, which this gets if it isn't here.
    pub fn ready(&self, needs: &[&str]) -> Result<()> {
        let mut lease = self.lease.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((bin, _)) = &*lease {
            return complete(bin, needs);
        }
        let missing = lacks(needs, None);
        if missing.is_empty() {
            return Ok(());
        }
        let (bin, store) = self.fetch().with_context(|| {
            format!(
                "this needs LLVM {} and Binaryen {}, and on PATH {}",
                tools::LLVM,
                tools::BINARYEN,
                missing.join(", ")
            )
        })?;
        complete(&bin, needs)?;
        tools::use_bundle(&bin).map_err(anyhow::Error::msg)?;
        *lease = Some((bin, store));
        Ok(())
    }

    /// Once selected, its pinned digest identifies every tool it supplies.
    pub(crate) fn selected_digest(&self) -> Option<snek::Digest> {
        let lease = self.lease.lock().unwrap_or_else(PoisonError::into_inner);
        lease.as_ref()?;
        self.pin.as_ref().ok().map(|pin| pin.sha256)
    }

    /// Gets the bundle whatever is on `PATH`, tries each program of it, and gives their folder.
    pub fn prefetch(&self) -> Result<PathBuf> {
        let (bin, _lease) = self.fetch()?;
        complete(&bin, &tools::BUNDLED)?;
        Ok(bin)
    }

    /// The folder with the programs of the bundle, which is here from then on, and what keeps it.
    fn fetch(&self) -> Result<(PathBuf, Store)> {
        let pin = match &self.pin {
            Ok(it) => it,
            Err(why) => bail!("{why}; {INSTEAD}"),
        };
        let store = Store::open(&self.cache, SystemTime::now())?;
        let folder = store.tools(pin.sha256)?;
        let bin = folder.join("bin");
        if !folder.exists() {
            let url = pin.archive();
            ensure!(
                !self.is_offline,
                "{NO_DOWNLOAD} keeps snek from getting {url}; {INSTEAD}"
            );
            eprintln!(
                "getting LLVM {} and Binaryen {}",
                tools::LLVM,
                tools::BINARYEN
            );
            // It goes with the run, also if that is killed.
            let work = tempfile::tempdir_in(store.scratch())?;
            let archive = work.path().join("tools.tar.zst");
            http::get(&url, &archive)?;
            let staged = unpack(&archive, pin, work.path())?;
            starts(&staged.join("bin"))?;
            fs::create_dir_all(folder.parent().context("it is in the cache")?)?;
            toolchain::settle(&staged, &folder)?;
        }
        starts(&bin)?;
        Ok((bin, store))
    }
}

/// What an environment variable for a switch says, as `clap` reads it for our options.
fn is_truthy(value: Option<&OsStr>) -> bool {
    value.is_some_and(|it| {
        let it = it.to_string_lossy().trim().to_lowercase();
        !["", "0", "f", "false", "n", "no", "off"].contains(&it.as_str())
    })
}

/// What is wrong with each of these that isn't as it has to be, in this folder or on `PATH`.
fn lacks(needs: &[&str], bin: Option<&Path>) -> Vec<String> {
    let probed = needs.iter().filter_map(|it| tools::probe(it, bin).err());
    // Two of them can be the same `clang`.
    let probed: BTreeSet<_> = probed.collect();
    probed.into_iter().collect()
}

fn complete(bin: &Path, needs: &[&str]) -> Result<()> {
    let missing = lacks(needs, Some(bin));
    ensure!(
        missing.is_empty(),
        "in {} {}; delete that folder to get it again",
        bin.display(),
        missing.join(", ")
    );
    Ok(())
}

/// Unpacks a bundle that has its pinned hash, and nothing of any other.
fn unpack(archive: &Path, pin: &ToolPin, work: &Path) -> Result<PathBuf> {
    let found = hash(&File::open(archive)?)?;
    ensure!(
        found == pin.sha256,
        "{} has the hash {found}, and not the pinned {}",
        pin.archive(),
        pin.sha256
    );
    tar::Archive::new(zstd::Decoder::new(File::open(archive)?)?).unpack(work)?;
    let folder = work.join("tools");
    ensure!(folder.join("bin").is_dir(), "the bundle has no tools/bin");
    Ok(folder)
}

/// Whether this host can load the bundle's `clang`. The other programs need no more of it.
fn starts(bin: &Path) -> Result<()> {
    let clang = bin.join(format!("clang{}", std::env::consts::EXE_SUFFIX));
    let is_there = clang.is_file();
    let started = Command::new(clang)
        .arg("--version")
        .stdin(Stdio::null())
        .output();
    match refusal(is_there, started) {
        None => Ok(()),
        Some(why) => bail!("the pinned bundle {why}; {INSTEAD}"),
    }
}

/// Why a program that is there didn't start.
fn refusal(is_there: bool, started: io::Result<Output>) -> Option<String> {
    let output = match started {
        Ok(it) if it.status.success() => return None,
        // The kernel says so of the loader that a program names, such as /lib64/ld-linux-x86-64.so.2.
        Err(it) if it.kind() == io::ErrorKind::NotFound && is_there => {
            return Some(
                "needs glibc, whose loader this host lacks, as Alpine and others with musl alone do"
                    .to_owned(),
            );
        }
        Err(it) => return Some(format!("has a clang that doesn't start: {it}")),
        Ok(it) => it,
    };
    let says = String::from_utf8_lossy(&output.stderr);
    let words = says.split(|it: char| !(it.is_ascii_alphanumeric() || "_.+-".contains(it)));
    let symbol = words
        .clone()
        .find(|it| it.starts_with("GLIBC_") || it.starts_with("GLIBCXX_"));
    let library = words.clone().find(|it| it.contains(".so."));
    Some(match (symbol, library) {
        (Some(it), _) if says.contains("not found") => {
            format!("needs {it}, which is newer than what this host has")
        }
        (_, Some(it)) if says.contains("cannot open shared object") => {
            format!("needs {it}, which this host lacks")
        }
        _ => format!(
            "has a clang that doesn't start: {}, {}",
            output.status,
            says.trim()
        ),
    })
}
