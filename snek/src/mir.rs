//! The packages of our programs, each with its MIR and its interface, and the lines of some, which Git has only by their hashes:
//! `~/.cache/snek/mir` has them for all checkouts of this host, and releases of this repository for others.
//!
//! What is here has the bytes that some host proved. It never makes anything `proven` on this one, whose own proofs are in
//! the rest of the cache.

use crate::repo::place;
use crate::store::copy;
use anyhow::{Context, Result, bail, ensure};
use rattle_ir::proof::PACKAGE;
use serde::Deserialize;
use snek::Digest;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::SystemTime;

#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

#[cfg(test)]
mod test;

/// The file with the hash of the package before compression, and those of all files beside it, which `sha256sum` can read. So no
/// merge can put together the files of two proofs.
pub const HASH_FILE: &str = "rpkg.sha256";

/// How far zstd compresses a package on this host, and what it uploads once for all others.
const LEVEL: i32 = 3;
const RELEASE_LEVEL: i32 = 19;

/// What that file says for this package and the files beside it.
pub fn hash_file(digest: Digest, beside: &BTreeMap<String, Digest>) -> String {
    let beside = beside.iter().map(|(name, it)| format!("{it}  {name}\n"));
    [format!("{digest}  {PACKAGE}\n")]
        .into_iter()
        .chain(beside)
        .collect()
}

/// The hash that a program's folder has, if all files beside it came with it.
pub fn committed(folder: &Path) -> Result<Digest> {
    let folder = folder.join("mir");
    let path = folder.join(HASH_FILE);
    let text =
        fs::read_to_string(&path).with_context(|| format!("can't read {}", path.display()))?;
    let digest = text
        .lines()
        .next()
        .and_then(|it| it.strip_suffix(PACKAGE)?.strip_suffix("  ")?.parse().ok());
    let digest = digest.with_context(|| format!("{} isn't what snek wrote", path.display()))?;
    let mut beside = BTreeMap::new();
    for name in files(&folder)? {
        if name != HASH_FILE {
            let bytes = fs::read(folder.join(&name));
            let bytes = bytes.with_context(|| format!("can't read {name}"))?;
            beside.insert(name, Digest::of(&bytes));
        }
    }
    let expected = hash_file(digest, &beside);
    let [was, is]: [BTreeSet<_>; 2] = [&text, &expected].map(|it| it.lines().collect());
    let names = was.symmetric_difference(&is);
    let names: BTreeSet<_> = names
        .filter_map(|it| Some(it.split_once("  ")?.1))
        .collect();
    let names: Vec<_> = names.into_iter().collect();
    ensure!(
        text == expected,
        "the files in {} aren't those that one proof wrote, as a merge can leave them: {}. On x86-64 Linux, `just mir` writes them again, and deletes any that is no longer made",
        folder.display(),
        names.join(", ")
    );
    Ok(digest)
}

/// The names of all that is in a program's `mir` folder, if it is there.
pub fn files(folder: &Path) -> Result<Vec<String>> {
    let failed = || format!("can't read {}", folder.display());
    let entries = match fs::read_dir(folder) {
        Err(it) if it.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        it => it.with_context(failed)?,
    };
    let name = |it: std::io::Result<fs::DirEntry>| {
        let name = it.with_context(failed)?.file_name();
        let name = name.into_string();
        name.map_err(|it| anyhow::anyhow!("{it:?} in {} isn't UTF-8", folder.display()))
    };
    entries.map(name).collect()
}

/// What Git has only by its hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The MIR of a program and its interface, which are one package.
    Mir,
    /// Where each of its statements is written, of the few programs that have a [`rattle_ir::lines::LINES`].
    Lines,
}

impl Kind {
    pub const ALL: [Kind; 2] = [Kind::Mir, Kind::Lines];

    /// The end of its files' names on this host. A package is compressed here too.
    pub fn suffix(self) -> &'static str {
        match self {
            Kind::Mir => ".rpkg.zst",
            Kind::Lines => ".lines",
        }
    }

    /// The recipe of the `justfile` that makes it.
    fn recipe(self) -> &'static str {
        match self {
            Kind::Mir => "mir",
            Kind::Lines => "lines",
        }
    }

    /// What we call it.
    pub fn shown(self) -> &'static str {
        match self {
            Kind::Mir => "MIR",
            Kind::Lines => "lines",
        }
    }

    /// The program's file in a release.
    fn asset(self, digest: Digest) -> String {
        match self {
            Kind::Mir => format!("{digest}{}", self.suffix()),
            Kind::Lines => format!("{digest}{}.zst", self.suffix()),
        }
    }
}

/// All of one kind on this host.
pub struct Mirs {
    folder: PathBuf,
    kind: Kind,
}

impl Mirs {
    /// In the folder of `snek`'s cache.
    pub fn new(cache: &Path, kind: Kind) -> Self {
        Mirs {
            folder: cache.join("mir"),
            kind,
        }
    }

    /// Where the one with this hash is, if it is there.
    pub fn path(&self, digest: Digest) -> PathBuf {
        self.folder.join(format!("{digest}{}", self.kind.suffix()))
    }

    fn stat_path(&self, digest: Digest) -> PathBuf {
        self.folder
            .join(format!("{digest}{}.verified", self.kind.suffix()))
    }

    /// What is in it, if all of that is there.
    pub fn read(&self, digest: Digest) -> Option<Vec<u8>> {
        let bytes = fs::read(self.path(digest)).ok()?;
        match self.kind {
            Kind::Mir => unpack(&bytes, digest).ok(),
            Kind::Lines => (Digest::of(&bytes) == digest).then_some(bytes),
        }
    }

    /// Whether it is here. If so, `snek cache prune` takes it for used now.
    ///
    /// A verified package gets a host-local metadata record. It is only a fast path for
    /// the same inode, size, timestamps and mode. Any change falls back to the full
    /// decompression and SHA-256 check in [`Self::read`].
    pub fn renew(&self, digest: Digest) -> bool {
        let path = self.path(digest);
        let Some(before) = file_stat(&path) else {
            return false;
        };
        if read_stat(&self.stat_path(digest)).is_some_and(|it| it == before) {
            let Ok(file) = fs::File::options().write(true).open(&path) else {
                return false;
            };
            if file.set_modified(SystemTime::now()).is_err() {
                return false;
            }
            if let Some(after) = file_stat(&path) {
                let _ = write_stat(&self.stat_path(digest), after);
            }
            return true;
        }
        if self.read(digest).is_none() {
            let _ = fs::remove_file(self.stat_path(digest));
            return false;
        }
        // Without it, the file is only deleted earlier.
        let file = fs::File::options().write(true).open(&path);
        if file
            .and_then(|it| it.set_modified(SystemTime::now()))
            .is_err()
        {
            return false;
        }
        if let Some(after) = file_stat(&path) {
            let _ = write_stat(&self.stat_path(digest), after);
        }
        true
    }

    /// Adds a program's.
    pub fn add(&self, bytes: &[u8]) -> Result<Digest> {
        let digest = Digest::of(bytes);
        if !self.renew(digest) {
            let packed = match self.kind {
                Kind::Mir => &zstd::encode_all(bytes, LEVEL)?,
                Kind::Lines => bytes,
            };
            place(&self.path(digest), |file| Ok(file.write_all(packed)?))?;
            if let Some(stat) = file_stat(&self.path(digest)) {
                write_stat(&self.stat_path(digest), stat)?;
            }
        }
        Ok(digest)
    }
}

/// A release's assets, by name.
type Assets = BTreeMap<String, Asset>;

#[derive(Debug, Clone, Deserialize)]
struct Asset {
    name: String,
    state: String,
    /// The hash that GitHub has of it, such as `sha256:00…`.
    digest: Option<String>,
}

/// The releases with the MIR.
pub struct Releases<'a> {
    pub repository: &'a str,
    /// GitHub's command line, which has the user's login.
    pub gh: Vec<OsString>,
}

impl<'a> Releases<'a> {
    pub fn of(repository: &'a str) -> Self {
        Releases {
            repository,
            gh: ["gh".into()].into(),
        }
    }
}

/// A release has room for 1,000 files, so there is one for each first digit of a hash.
fn release_of(digest: Digest) -> String {
    let name = digest.to_string();
    format!("mir-{}", name.get(..1).unwrap_or_default())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FileStat {
    dev: u64,
    ino: u64,
    size: u64,
    mtime: i128,
    ctime: i128,
    mode: u32,
}

#[cfg(unix)]
fn file_stat(path: &Path) -> Option<FileStat> {
    let meta = fs::metadata(path).ok()?;
    let nanos = |seconds: i64, rest: i64| {
        i128::from(seconds)
            .checked_mul(1_000_000_000)?
            .checked_add(i128::from(rest))
    };
    Some(FileStat {
        dev: meta.dev(),
        ino: meta.ino(),
        size: meta.size(),
        mtime: nanos(meta.mtime(), meta.mtime_nsec())?,
        ctime: nanos(meta.ctime(), meta.ctime_nsec())?,
        mode: meta.mode(),
    })
}

#[cfg(not(unix))]
fn file_stat(_: &Path) -> Option<FileStat> {
    None
}

fn read_stat(path: &Path) -> Option<FileStat> {
    let text = fs::read_to_string(path).ok()?;
    let [dev, ino, size, mtime, ctime, mode] = text
        .split_whitespace()
        .map(str::parse::<u128>)
        .collect::<Result<Vec<_>, _>>()
        .ok()?
        .try_into()
        .ok()?;
    Some(FileStat {
        dev: u64::try_from(dev).ok()?,
        ino: u64::try_from(ino).ok()?,
        size: u64::try_from(size).ok()?,
        mtime: i128::try_from(mtime).ok()?,
        ctime: i128::try_from(ctime).ok()?,
        mode: u32::try_from(mode).ok()?,
    })
}

fn write_stat(path: &Path, stat: FileStat) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(
        path,
        format!(
            "{} {} {} {} {} {}\n",
            stat.dev, stat.ino, stat.size, stat.mtime, stat.ctime, stat.mode
        ),
    )?;
    Ok(())
}

fn unpack(packed: &[u8], digest: Digest) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    copy(&mut zstd::Decoder::new(packed)?, &mut bytes)?;
    ensure!(
        Digest::of(&bytes) == digest,
        "it has other bytes than its name says"
    );
    Ok(bytes)
}

/// The names of programs, each with its hash.
pub type Named = BTreeMap<String, Digest>;

/// Does this for each release that has some of these, all at once.
fn each_release<T: Send>(
    wanted: &Named,
    run: impl Fn(&str, &BTreeSet<Digest>) -> Result<T> + Sync,
) -> Result<Vec<T>> {
    let mut releases: BTreeMap<String, BTreeSet<Digest>> = BTreeMap::new();
    for digest in wanted.values() {
        releases
            .entry(release_of(*digest))
            .or_default()
            .insert(*digest);
    }
    thread::scope(|scope| {
        let run = &run;
        let jobs = releases
            .iter()
            .map(|(release, digests)| scope.spawn(move || run(release, digests)));
        let jobs: Vec<_> = jobs.collect();
        jobs.into_iter()
            .map(|it| {
                it.join()
                    .map_err(|_| anyhow::anyhow!("a download panicked"))?
            })
            .collect()
    })
}

/// Which of these programs have a hash that is none of those.
fn lacking(wanted: &Named, has: impl Fn(Digest) -> bool) -> Vec<&str> {
    wanted
        .iter()
        .filter(|it| !has(*it.1))
        .map(|it| it.0.as_str())
        .collect()
}

impl Releases<'_> {
    /// Runs GitHub's command line. An error has what it says.
    fn gh(&self, words: &[&str]) -> Result<String> {
        let (program, first) = self.gh.split_first().context("no command")?;
        let done = Command::new(program)
            .args(first)
            .args(words)
            .output()
            .context("can't start `gh`, which gets the MIR from GitHub")?;
        ensure!(
            done.status.success(),
            "`gh {}` failed: {}",
            words.join(" "),
            String::from_utf8_lossy(&done.stderr).trim()
        );
        Ok(String::from_utf8(done.stdout)?)
    }

    /// What a release has, or nothing if there is none yet.
    fn assets(&self, release: &str) -> Result<Option<Assets>> {
        #[derive(Deserialize)]
        struct Release {
            assets: Vec<Asset>,
        }
        let path = format!("repos/{}/releases/tags/{release}", self.repository);
        let text = match self.gh(&["api", &path]) {
            Ok(it) => it,
            Err(error) if error.to_string().contains("(HTTP 404)") => return Ok(None),
            Err(error) => return Err(error),
        };
        let found: Release = serde_json::from_str(&text)?;
        Ok(Some(
            found
                .assets
                .into_iter()
                .map(|it| (it.name.clone(), it))
                .collect(),
        ))
    }

    /// Gets what isn't on this host, and gives the names of what it got.
    pub fn fetch(&self, wanted: &Named, mirs: &Mirs) -> Result<Vec<String>> {
        let missing: Named = wanted
            .iter()
            .filter(|it| !mirs.renew(*it.1))
            .map(|(name, it)| (name.clone(), *it))
            .collect();
        if missing.is_empty() {
            return Ok(Vec::new());
        }
        let errors = each_release(&missing, |release, digests| {
            let folder = tempfile::tempdir()?;
            let to = folder
                .path()
                .to_str()
                .context("the temporary folder isn't UTF-8")?;
            let names: Vec<_> = digests.iter().map(|it| mirs.kind.asset(*it)).collect();
            let mut words = vec![
                "release",
                "download",
                release,
                "--repo",
                self.repository,
                "--dir",
                to,
            ];
            words.extend(names.iter().flat_map(|it| ["--pattern", it]));
            // It passes if it finds any of them, so what is there decides.
            let said = self
                .gh(&words)
                .err()
                .map(|it| format!("{it:#}\n"))
                .unwrap_or_default();
            for (digest, name) in digests.iter().zip(&names) {
                let Ok(packed) = fs::read(folder.path().join(name)) else {
                    continue;
                };
                let bytes = unpack(&packed, *digest)
                    .with_context(|| format!("{name} of the release {release} is damaged"))?;
                mirs.add(&bytes)?;
            }
            Ok(said)
        })?;
        let lacking = lacking(&missing, |it| mirs.path(it).exists());
        if !lacking.is_empty() {
            let names = lacking.join(" ");
            bail!(
                "{}no release of {} has the {} of {names}. On x86-64 Linux, `just {} {names}` makes that, and `just upload {names}` uploads it",
                errors.concat(),
                self.repository,
                mirs.kind.shown(),
                mirs.kind.recipe(),
            );
        }
        Ok(missing.into_keys().collect())
    }

    /// Fails if a release lacks any of these.
    pub fn check(&self, wanted: &Named, kind: Kind) -> Result<()> {
        let found = each_release(wanted, |release, _| self.assets(release))?;
        let there: BTreeSet<_> = found
            .into_iter()
            .flatten()
            .flat_map(Assets::into_values)
            .filter(|it| it.state == "uploaded")
            .map(|it| it.name)
            .collect();
        let lacking = lacking(wanted, |it| there.contains(&kind.asset(it)));
        ensure!(
            lacking.is_empty(),
            "no release of {} has the {} of {names}, which other hosts need; `just upload {names}` uploads it",
            self.repository,
            kind.shown(),
            names = lacking.join(" ")
        );
        Ok(())
    }

    /// Uploads what no release has, and gives the names of what it uploaded. It never replaces anything.
    pub fn upload(&self, wanted: &Named, mirs: &Mirs) -> Result<Vec<String>> {
        let uploaded = each_release(wanted, |release, digests| {
            let there = self.assets(release)?;
            // GitHub refuses the name of an upload that was cut off, which someone has to delete there.
            let whole = there.iter().flat_map(BTreeMap::values);
            let whole = whole.filter(|it| it.state == "uploaded");
            let names: BTreeSet<_> = whole.map(|it| it.name.clone()).collect();
            let new: Vec<_> = digests
                .iter()
                .filter(|it| !names.contains(&mirs.kind.asset(**it)))
                .collect();
            if new.is_empty() {
                return Ok(Vec::new());
            }
            if there.is_none() {
                let notes = "The MIR of our programs, which Rattle proved on the host that uploaded it, and where it was written, each file named by the SHA-256 hash of its content before compression. `just fetch` gets what a checkout needs, and accepts only the hashes that Git has. No file is ever replaced.";
                let words = [
                    "release",
                    "create",
                    release,
                    "--repo",
                    self.repository,
                    "--title",
                    release,
                    "--notes",
                    notes,
                    "--latest=false",
                ];
                // Another host may have been first. If it wasn't that, the upload fails too.
                let _ = self.gh(&words);
            }
            let folder = tempfile::tempdir()?;
            let mut packed = BTreeMap::new();
            for digest in &new {
                let bytes = mirs.read(**digest).with_context(|| {
                    format!("this host lacks the {} {digest}", mirs.kind.shown())
                })?;
                let path = folder.path().join(mirs.kind.asset(**digest));
                let bytes = zstd::encode_all(&bytes[..], RELEASE_LEVEL)?;
                fs::write(&path, &bytes)?;
                packed.insert(
                    mirs.kind.asset(**digest),
                    (path, format!("sha256:{}", Digest::of(&bytes))),
                );
            }
            let mut words = vec!["release", "upload", release, "--repo", self.repository];
            for (path, _) in packed.values() {
                words.push(path.to_str().context("the temporary folder isn't UTF-8")?);
            }
            let said = self.gh(&words).err();
            let after = self.assets(release)?.unwrap_or_default();
            for (name, (_, digest)) in &packed {
                let is_whole = after.get(name).is_some_and(|it| {
                    it.state == "uploaded" && it.digest.as_ref().is_none_or(|it| it == digest)
                });
                if !is_whole {
                    bail!(
                        "{name} isn't whole in the release {release}, so delete it there if it's listed, and upload it again: {}",
                        said.map(|it| format!("{it:#}")).unwrap_or_default()
                    );
                }
            }
            Ok(new.into_iter().copied().collect())
        })?;
        let uploaded: BTreeSet<_> = uploaded.into_iter().flatten().collect();
        Ok(wanted
            .iter()
            .filter(|it| uploaded.contains(it.1))
            .map(|it| it.0.clone())
            .collect())
    }
}
