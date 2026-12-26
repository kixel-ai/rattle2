//! `snek toolchain`: gets the pinned Rattle, and finds the /usr that it runs on.
//!
//! Nothing here is in the key of a step. What it puts in place is: the hash of the bundle, and where Nix has that /usr.

use crate::repo::{Pins, output};
use crate::store::{copy, hash};
use crate::{bundle, http};
use anyhow::{Context, Result, ensure};
use snek::Digest;
use std::env::consts::ARCH;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[cfg(test)]
mod test;

/// Where Nix has the /usr of each sandbox already, as the package of `snek` for x86-64 Linux says.
pub const ROOT: &str = "SNEK_RATTLE_ROOT";

/// The flake that has that /usr, and what evaluating it reads.
const FLAKE: [&str; 4] = [
    "flake.lock",
    "flake.nix",
    "nix/rattle-root.nix",
    "nix/shells/default.nix",
];

/// The repository with Rattle's source.
const SOURCE: &str = "https://github.com/anthropics/rattle";

/// Whether the pinned Rattle is here.
pub fn is_here(pins: &Pins) -> bool {
    pins.checkout.exists() && pins.stdlib.exists()
}

/// Gets the pinned Rattle, unless it is here: Anthropic's source, and our bundle of the compiler and its proven standard library.
/// Each has to have its pinned hash. What is in place never changes, and others may use it.
pub fn fetch(pins: &Pins) -> Result<()> {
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
    match fs::rename(from, to) {
        Err(_) if to.exists() => Ok(()),
        it => it.with_context(|| format!("can't put {} in place", to.display())),
    }
}

fn github(pins: &Pins) -> String {
    format!(
        "https://github.com/{}/releases/download/{}/stdlib.tar.zst",
        pins.repository, pins.release
    )
}

fn key(pins: &Pins) -> String {
    format!("stdlib-{}.tar.zst", pins.stdlib_hash)
}

fn download(pins: &Pins, work: &Path) -> Result<PathBuf> {
    let url = match &pins.mir_url {
        Some(base) => format!("{}/{}", base.trim_end_matches('/'), key(pins)),
        None => github(pins),
    };
    let path = work.join("stdlib.tar.zst");
    http::get(&url, &path)?;
    Ok(path)
}

/// The pinned digest covers the compressed tarball. Never recreate it from the installed tree.
pub fn backfill(pins: &Pins) -> Result<()> {
    let base = pins
        .mir_url
        .as_deref()
        .context("backfill requires mir_url")?;
    let key = key(pins);
    if !http::has(&format!("{}/{key}", base.trim_end_matches('/')))? {
        let work = tempfile::tempdir()?;
        let path = work.path().join(&key);
        http::get(&github(pins), &path)?;
        verify(&path, pins)?;
        if http::put(&key, &path)? {
            println!("copied {key}");
        }
    }
    Ok(())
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
    let mut tar = Command::new("tar");
    tar.arg("--extract").arg("--directory").arg(work);
    let mut tar = tar
        .args(["--file", "-", "stdlib"])
        .stdin(Stdio::piped())
        .spawn()
        .context("can't start `tar`")?;
    let mut to = tar.stdin.take().context("no stdin")?;
    let copied = copy(&mut zstd::Decoder::new(File::open(bundle)?)?, &mut to);
    drop(to);
    ensure!(tar.wait()?.success(), "`tar` can't unpack the bundle");
    copied?;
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

/// The hash of all that decides what [`root`] finds, but for the environment.
pub fn flake() -> Result<Digest> {
    let mut parts = vec![ARCH.as_bytes()];
    for it in ["flake.lock", "nix/rattle-root.nix"] {
        parts.push(bundle::text(it)?.as_bytes());
    }
    Ok(Digest::of_parts(parts))
}

/// Where Nix's store has the `/usr` of each sandbox, if the package of `snek` says so.
pub fn given() -> Result<Option<String>> {
    let Some(root) = std::env::var_os(ROOT).filter(|it| !it.is_empty()) else {
        return Ok(None);
    };
    in_store(Path::new(&root)).map(Some)
}

/// The path that the key of each step has, so nothing there can change.
fn in_store(root: &Path) -> Result<String> {
    let whole = fs::canonicalize(root).with_context(|| format!("can't find {}", root.display()))?;
    ensure!(
        whole.starts_with("/nix/store") && whole.join("usr").is_dir(),
        "{} isn't a folder in Nix's store with a /usr, so what is in it could change",
        whole.display()
    );
    Ok(whole.to_str().context("it isn't UTF-8")?.to_owned())
}

/// The same, or else what Nix builds of our flake. `caches` is the folder of this user's.
pub fn root(caches: &Path) -> Result<String> {
    if let Some(root) = given()? {
        return Ok(root);
    }
    let roots = caches.join("rattle2/roots");
    fs::create_dir_all(&roots)?;
    // Nix remembers this path as what keeps the root from its garbage collection, so no other link may lead to it.
    let link = fs::canonicalize(&roots)?.join(format!("rattle-root-{}", flake()?));
    if !link.exists() {
        let lock = File::create(link.with_extension("lock"))?;
        lock.lock()?;
        if !link.exists() {
            build(&link)?;
        }
    }
    in_store(&link)
}

/// Has Nix build the root, from a folder with just the flake, and make a link to it.
fn build(link: &Path) -> Result<()> {
    let folder = tempfile::tempdir()?;
    for it in FLAKE {
        bundle::unpack(it, folder.path())?;
    }
    let folder = fs::canonicalize(folder.path())?;
    let folder = folder
        .to_str()
        .context("the temporary folder isn't UTF-8")?;
    let mut nix = Command::new("nix");
    nix.args(["--extra-experimental-features", "nix-command flakes"]);
    nix.args(["build", "--out-link"]).arg(link);
    nix.arg(format!("path:{folder}#rattle-root"));
    output(&mut nix).with_context(|| {
        format!(
            "Nix builds the /usr that Rattle runs on, unless {ROOT} says where Nix's store has it"
        )
    })?;
    Ok(())
}
