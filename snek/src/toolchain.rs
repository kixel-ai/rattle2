//! Fetches and verifies the pinned source and standard library bundle.

use crate::chains::in_threads;
use crate::http;
use crate::repo::{Pins, looked, output};
use crate::seen::{Reading, Seen, Stamp};
use crate::store::{Store, hash, thaw};
use anyhow::{Context, Result, ensure};
use snek::Digest;

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::SystemTime;

#[cfg(test)]
mod test;

/// Our fork, which has the source of every commit that we pin.
const SOURCE: &str = "https://github.com/kixel-ai/rattle";

/// The bytes of a file that one thread hashes, as `rattle/snek_runner/src/library.rt` has it too.
const PIECE: u64 = 16 << 20;

/// Shares the run's pin list without sharing a namespace with any step key.
pub fn commit_key(commit: &str) -> Digest {
    Digest::of_parts([b"rattle-commit\0".as_slice(), commit.as_bytes()])
}

/// Whether the pinned Rattle is here.
pub fn is_here(pins: &Pins) -> bool {
    pins.checkout.exists() && pins.stdlib.exists()
}

/// Refuses before any download if this host lacks a program that setup is going to start, and says how to get each. `is_proving`
/// is whether the native runner is still to be proven and linked.
pub fn check_programs(pins: &Pins, is_proving: bool, path: &OsStr) -> Result<()> {
    let needed = [
        (
            "curl",
            "downloads the pinned standard library",
            "install `curl`",
            !pins.stdlib.exists(),
        ),
        (
            "git",
            "gets Rattle's source and lists a repository's files",
            "install `git`",
            !pins.checkout.exists() || is_proving,
        ),
        (
            "cc",
            "is the C compiler that links the native runner",
            "install `gcc` or `clang`, such as with `build-essential`, or run `snek toolchain --unsafe-rust-runner`",
            is_proving,
        ),
    ];
    let missing: Vec<_> = needed
        .into_iter()
        .filter(|(name, _, _, is_needed)| *is_needed && !is_on(path, name))
        .map(|(name, what, how, _)| format!("`{name}`, which {what}: {how}"))
        .collect();
    ensure!(
        missing.is_empty(),
        "`snek toolchain` needs programs that aren't on PATH:\n  {}",
        missing.join("\n  ")
    );
    Ok(())
}

/// Whether a folder of this `PATH` has a program of this name.
fn is_on(path: &OsStr, name: &str) -> bool {
    let name = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    std::env::split_paths(path).any(|it| is_program(&it.join(&name)))
}

fn is_program(path: &Path) -> bool {
    let Ok(found) = path.metadata() else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        found.is_file() && found.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    found.is_file()
}

/// Gets the pinned Rattle, unless it is here: its source, and our bundle of this host's compiler and its proven standard library.
/// Each has to have its pinned hash. What is in place never changes, and others may use it.
pub fn fetch(pins: &Pins, store: &Store) -> Result<()> {
    store.toolchain(&pins.commit)?;
    let cache = pins.checkout.parent().context("it is in the cache")?;
    fs::create_dir_all(cache)?;
    let lock = crate::store::open_lock(cache.join(".fetch.lock"))?;
    lock.lock()?;
    if is_here(pins) {
        return check(pins, &pins.stdlib);
    }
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
    verify_files(pins, folder, None)
}

/// When a run reads the bytes of the unpacked library, and doesn't go by its files' stamps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Check {
    /// Never, as it runs nothing.
    Never,
    /// Before the first step that others may reuse.
    BeforeReuse,
    /// Before anything else, as it publishes, or takes nothing from an earlier run.
    First,
}

/// The unpacked library of a run, which reads all of it once at most.
pub(crate) struct Library {
    pub(crate) pins: Pins,
    whole: OnceLock<()>,
}

impl Library {
    pub(crate) fn new(pins: Pins) -> Self {
        Library {
            pins,
            whole: OnceLock::new(),
        }
    }

    /// Refuses a changed library by the stamps of its files, and reads only those that have another one than they had.
    pub(crate) fn look(&self, seen: &Seen) -> Result<()> {
        let pins = &self.pins;
        verify_files(pins, &pins.stdlib, Some(seen))?;
        ensure!(
            looked(&pins.stdlib.join("rattle"), seen)? == pins.compiler,
            "the compiler in {} isn't the pinned one",
            pins.stdlib.display()
        );
        Ok(())
    }

    /// Reads every byte, unless this run did. A stamp can't show that a disk lost a bit, and what a step makes of that would stay in
    /// the cache for a proof.
    pub(crate) fn confirm(&self) -> Result<()> {
        if self.whole.get().is_none() {
            check(&self.pins, &self.pins.stdlib)?;
            self.whole.get_or_init(|| ());
        }
        Ok(())
    }
}

/// That this is the unpacked bundle, each file of it. With what this host has seen, one whose stamp is the same counts as read.
pub(crate) fn verify_files(pins: &Pins, folder: &Path, seen: Option<&Seen>) -> Result<()> {
    let found = contents(folder, seen)?;
    let pinned = pinned(pins).with_context(|| format!("{} has {found}", folder.display()))?;
    ensure!(
        found == pinned,
        "{} differs from the pinned library: its files have the hash {found}, and not {pinned}. Delete it, and run `snek toolchain`",
        folder.display()
    );
    Ok(())
}

pub(crate) fn pinned(pins: &Pins) -> Result<Digest> {
    pins.manifest.with_context(|| {
        format!(
            "snek.toml has no `manifest` beside the `stdlib` {} in `[rattle.hosts]`, which is the hash of its files",
            pins.stdlib_hash
        )
    })
}

/// The hash of the path and the bytes of each file below this folder, in the order of their paths. It refuses a link, as what that
/// names can change. The native runner computes the same.
fn contents(root: &Path, seen: Option<&Seen>) -> Result<Digest> {
    let mut paths = BTreeSet::new();
    walk(root, "", &mut paths)?;
    let next = Mutex::new(paths.iter());
    let found = Mutex::new(BTreeMap::new());
    in_threads(usize::MAX, || {
        loop {
            let next = next.lock().unwrap_or_else(PoisonError::into_inner).next();
            let Some(path) = next else { return Ok(()) };
            let digest = file(&root.join(path), seen)?;
            let mut found = found.lock().unwrap_or_else(PoisonError::into_inner);
            found.insert(path.as_str(), digest);
        }
    })?;
    let found = found.into_inner().unwrap_or_else(PoisonError::into_inner);
    let parts = found
        .iter()
        .flat_map(|(path, digest)| [path.as_bytes(), digest.as_bytes()]);
    Ok(Digest::of_parts(parts))
}

fn walk(root: &Path, inside: &str, to: &mut BTreeSet<String>) -> Result<()> {
    let folder = root.join(inside);
    ensure!(
        folder.symlink_metadata()?.is_dir(),
        "{} isn't a folder",
        folder.display()
    );
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_str().context("a name in it isn't UTF-8")?;
        let path = if inside.is_empty() {
            name.to_owned()
        } else {
            format!("{inside}/{name}")
        };
        if entry.file_type()?.is_dir() {
            walk(root, &path, to)?;
        } else {
            ensure!(
                entry.file_type()?.is_file(),
                "{} isn't a regular file",
                entry.path().display()
            );
            to.insert(path);
        }
    }
    Ok(())
}

/// The hash of the hashes of a file's pieces, each of which has `PIECE` bytes but the last.
fn file(path: &Path, seen: Option<&Seen>) -> Result<Digest> {
    // Not the name that `looked` has for it, as that is of the plain hash.
    let name = Digest::of_parts([b"pieces".as_slice(), path.as_os_str().as_encoded_bytes()]);
    if let Some(it) = seen.and_then(|it| it.get(name, Stamp::of(&fs::metadata(path).ok()?))) {
        return Ok(it);
    }
    let file = File::open(path)?;
    let reading = Reading::start(&file, SystemTime::now())?;
    let mut pieces = Vec::new();
    loop {
        let mut piece = Vec::new();
        (&file).take(PIECE).read_to_end(&mut piece)?;
        if piece.is_empty() && !pieces.is_empty() {
            break;
        }
        pieces.extend_from_slice(Digest::of(&piece).as_bytes());
        if (piece.len() as u64) < PIECE {
            break;
        }
    }
    let digest = Digest::of(&pieces);
    if let Some(seen) = seen {
        seen.note(name, reading.end(&file)?, digest);
    }
    Ok(digest)
}

/// Puts a finished folder in its place, or finds that another run did.
pub fn settle(from: &Path, to: &Path) -> Result<()> {
    if let Err(error) = freeze(from) {
        // A partial traversal may have already frozen entire subtrees.
        thaw(from)?;
        return Err(error);
    }
    match fs::rename(from, to) {
        Ok(()) => freeze_root(to),
        it => {
            // Whoever made it can only delete it like this.
            thaw(from)?;
            if to.exists() {
                return Ok(());
            }
            it.with_context(|| format!("can't put {} in place", to.display()))
        }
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
        .stdlib_url
        .as_deref()
        .context("no mir-url or rattle.url in snek.toml says where the pinned Rattle is")?;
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

/// Git, for the repository in the folder that it is told. A hook that runs `snek` has variables that name the user's own.
pub fn git() -> Command {
    let mut git = Command::new("git");
    for (name, _) in std::env::vars_os() {
        if name.as_encoded_bytes().starts_with(b"GIT_") {
            git.env_remove(name);
        }
    }
    git
}

/// The files of this commit of Rattle's, without Git's own.
fn source(commit: &str, to: &Path) -> Result<()> {
    let git = |words: &[&str]| {
        output(
            self::git()
                .args(["-c", "core.hooksPath=/dev/null", "-C"])
                .arg(to)
                .args(words),
        )
    };
    fs::create_dir(to)?;
    git(&["init", "-q", "--template="])?;
    fs::create_dir_all(to.join(".git/info"))?;
    fs::write(
        to.join(".git/info/attributes"),
        "* -text -ident -filter -working-tree-encoding\n",
    )?;
    git(&["fetch", "-q", "--depth", "1", SOURCE, commit])?;
    git(&["checkout", "-q", "--detach", "FETCH_HEAD"])?;
    let head = git(&["rev-parse", "HEAD"])?;
    ensure!(
        head.trim() == commit,
        "Git gave {} instead of {commit}",
        head.trim()
    );
    Ok(fs::remove_dir_all(to.join(".git"))?)
}
