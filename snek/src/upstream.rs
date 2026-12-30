//! Gets the originals that the harnesses in parity/ run, from the commits that the root's snek.toml pins.

use crate::repo::output;
use anyhow::{Context, Result, bail, ensure};
use snek::manifest::RootExt as _;
use snek::manifest::{Manifest, Ported, Sources, Upstream, name_of};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(test)]
pub mod test;

/// Files of a commit, by path, each with the hash that Git has for it.
pub type Blobs = BTreeMap<String, String>;

/// Gets what this folder in parity/ builds, if that is anything, into `.tmp/NAME/UPSTREAM/`, and has its `patch.sh` change it.
///
/// What is there already is only patched, which changes nothing that it did before.
pub fn prepare(root: &Path, manifest: &Manifest, harness: &str) -> Result<()> {
    let folder = root.join(harness);
    // A commit from before `patch.sh` had a script that did all of it. One did so for all of `kuic`, and one for `flate` too.
    let mut old = vec![folder.join("fetch.sh")];
    match name_of(harness) {
        "flate" => old.push(root.join("parity/wire/fetch.sh")),
        it if it.starts_with("kuic_") => old.push(root.join("parity/kuic/fetch.sh")),
        _ => {}
    }
    if let Some(old) = old.iter().find(|it| it.exists()) {
        output(Command::new("bash").arg(old).current_dir(root))?;
        return Ok(());
    }
    let Some(sources) = manifest.sources(harness)? else {
        return Ok(());
    };
    let own = root.join(".tmp").join(name_of(harness));
    fs::create_dir_all(&own)?;
    // Two runs that get the same would break each other's.
    let lock = crate::store::open_lock(own.with_extension("lock"))?;
    lock.lock()?;
    for (upstream, commits) in commits(manifest, &sources)? {
        let url = &manifest
            .root()
            .upstream
            .get(upstream)
            .context("it has pins")?
            .url;
        get(&own.join(upstream), url, &commits)
            .with_context(|| format!("can't get what {harness} builds of {upstream}"))?;
    }
    if folder.join("patch.sh").exists() {
        let mut patch = Command::new("bash");
        output(patch.arg(folder.join("patch.sh")).current_dir(root))?;
    }
    Ok(())
}

/// What to get of one commit.
#[derive(Debug, PartialEq, Eq)]
struct Commit {
    hash: String,
    /// Whether to get all of it, and not only `files`.
    is_whole: bool,
    /// What our crates say of its files.
    files: Blobs,
}

/// For each upstream, by its name, the commits that have these sources.
fn commits<'a>(
    manifest: &Manifest,
    sources: &Sources<'a>,
) -> Result<BTreeMap<&'a str, Vec<Commit>>> {
    let mut wanted: BTreeMap<&str, (bool, Blobs)> = BTreeMap::new();
    match sources {
        Sources::Checkout(pin) => {
            let files = manifest.ported().filter(|it| it.pin == *pin);
            let files = files.map(|it| (it.path.to_owned(), it.blob.to_owned()));
            wanted.insert(pin, (true, files.collect()));
        }
        Sources::Ported(files) => {
            for (path, (pin, blob)) in files {
                let (_, own) = wanted.entry(pin).or_default();
                own.insert((*path).to_owned(), (*blob).to_owned());
            }
        }
        _ => bail!("this gets no such sources"),
    }
    let mut found: BTreeMap<&str, Vec<Commit>> = BTreeMap::new();
    for (pin, (is_whole, files)) in wanted {
        let (upstream, _) = pin.split_once('.').context("a pin has an upstream")?;
        found.entry(upstream).or_default().push(Commit {
            hash: manifest.root().pin(pin)?.to_owned(),
            is_whole,
            files,
        });
    }
    Ok(found)
}

/// In a folder, a repository of its own, whatever a hook that runs this says of another.
pub fn git(folder: &Path) -> Command {
    let mut git = Command::new("git");
    for name in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"] {
        git.env_remove(name);
    }
    git.current_dir(folder);
    git
}

/// Has the folder hold these commits' files, and nothing else at first.
fn get(folder: &Path, url: &str, commits: &[Commit]) -> Result<()> {
    // Written last, so that what an interrupted run left is never taken for all of it.
    let marker = folder.join(".git/snek");
    let wanted = format!("{url}\n{commits:?}\n");
    if fs::read_to_string(&marker).is_ok_and(|it| it == wanted) {
        return Ok(());
    }
    if folder.exists() {
        fs::remove_dir_all(folder)?;
    }
    fs::create_dir_all(folder)?;
    output(git(folder).args(["init", "-q"]))?;
    output(git(folder).args(["remote", "add", "origin", url]))?;
    for it in commits {
        let there = blobs(folder, &it.hash, it.is_whole)?;
        for (path, blob) in &it.files {
            let is_same = there.get(path) == Some(blob);
            ensure!(
                is_same,
                "{path} isn't the file in {} that a snek.toml has",
                it.hash
            );
        }
        let mut checkout = git(folder);
        // Git for Windows can cache the absence of a blob that checkout
        // itself fetches on demand from a filtered commit.
        #[cfg(windows)]
        if !it.is_whole {
            checkout.args(["-c", "core.fscache=false"]);
        }
        checkout.args(["checkout", "-q", "FETCH_HEAD"]);
        if !it.is_whole {
            checkout.arg("--").args(it.files.keys());
        }
        output(&mut checkout)?;
    }
    fs::write(marker, wanted)?;
    Ok(())
}

/// Fetches this commit or branch as FETCH_HEAD, and lists its files. Without all of it, Git gets a file once it is needed.
fn blobs(folder: &Path, commit: &str, is_whole: bool) -> Result<Blobs> {
    let mut fetch = git(folder);
    fetch.args(["fetch", "-q", "--depth", "1"]);
    if !is_whole {
        fetch.arg("--filter=blob:none");
    }
    output(fetch.args(["origin", commit]))?;
    listed(&output(git(folder).args([
        "ls-tree",
        "-r",
        "-z",
        "FETCH_HEAD",
    ]))?)
}

/// Reads what `git ls-tree -r -z` prints.
pub fn listed(text: &str) -> Result<Blobs> {
    let lines = text.split_terminator('\0').map(|line| {
        let (head, path) = line.split_once('\t')?;
        let blob = head.rsplit(' ').next()?;
        Some((path.to_owned(), blob.to_owned()))
    });
    let blobs: Option<Blobs> = lines.collect();
    blobs.context("this isn't what `git ls-tree` prints")
}

/// Which of these files changed or are gone in the newest commit of their upstreams, each as a line that says so.
pub fn drift(root: &Path, manifest: &Manifest, files: &[Ported]) -> Result<Vec<String>> {
    let mut lines = Vec::new();
    for (name, upstream) in &manifest.root().upstream {
        let own = |it: &&Ported| it.pin.split_once('.').is_some_and(|it| it.0 == name);
        let files: Vec<_> = files.iter().filter(own).copied().collect();
        if files.is_empty() {
            continue;
        }
        let (commit, now) = newest(root, name, upstream)
            .with_context(|| format!("can't get {name}'s newest commit"))?;
        for it in changed(&files, &now) {
            let old = manifest.root().pin(it.pin)?;
            let what = match now.contains_key(it.path) {
                true => "changed since",
                false => "is gone, and was in",
            };
            lines.push(format!(
                "{}, which {} ports, {what} {old}, as of {commit}",
                it.path,
                manifest.path(it.folder)
            ));
        }
    }
    Ok(lines)
}

/// The commit that upstream's main branch is at, and its files.
fn newest(root: &Path, name: &str, upstream: &Upstream) -> Result<(String, Blobs)> {
    let folder: PathBuf = root.join(".tmp/drift").join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder)?;
    }
    fs::create_dir_all(&folder)?;
    output(git(&folder).args(["init", "-q"]))?;
    output(git(&folder).args(["remote", "add", "origin", &upstream.url]))?;
    let files = blobs(&folder, "HEAD", false)?;
    let commit = output(git(&folder).args(["rev-parse", "FETCH_HEAD"]))?;
    Ok((commit.trim().to_owned(), files))
}

/// Those that aren't what they were, or aren't there.
fn changed<'a>(files: &[Ported<'a>], now: &Blobs) -> Vec<Ported<'a>> {
    let is_same = |it: &&Ported| now.get(it.path).is_some_and(|now| now == it.blob);
    files.iter().filter(|it| !is_same(it)).copied().collect()
}
