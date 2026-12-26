//! The packages of our programs, each with its MIR and its interface, and the lines of some, which Git has only by their hashes:
//! `~/.cache/snek/mir` has them for all checkouts of this host, and a public HTTPS store has them for others.
//!
//! What is here has the bytes that some host proved. It never makes anything `proven` on this one, whose own proofs are in
//! the rest of the cache.

use crate::http;
use crate::repo::place;
use crate::seen::{Reading, Seen, Stamp};
use crate::store::{Hashing, copy};
use anyhow::{Context, Result, bail, ensure};
use rattle_ir::proof::PACKAGE;
use serde::Deserialize;
use snek::Digest;
use snek::manifest::Root;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, SystemTime};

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
        "the files in {} aren't those that one proof wrote, as a merge can leave them: {}. On x86-64 Linux, `snek prove --write` writes them again, and deletes any that is no longer made",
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
    /// Where each of its statements is written, of the few programs that have a [`rattle_lower::lines::LINES`].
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

    /// What we call it.
    pub fn shown(self) -> &'static str {
        match self {
            Kind::Mir => "MIR",
            Kind::Lines => "lines",
        }
    }

    /// The command that makes it.
    fn maker(self) -> &'static str {
        match self {
            Kind::Mir => "prove --write",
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

/// How old the last use that a file notes may get before a new one is noted, which has the next run read the file once more. Pruning
/// goes by days.
const RENEWED: Duration = Duration::from_secs(24 * 60 * 60);

/// All of one kind on this host.
pub struct Mirs {
    folder: PathBuf,
    kind: Kind,
    /// Those that a run read whole.
    seen: Seen,
}

impl Drop for Mirs {
    fn drop(&mut self) {
        // Without it, the next run reads them again.
        let _ = self.seen.save(|it| self.path(it).exists());
    }
}

impl Mirs {
    /// In the folder of `snek`'s cache.
    pub fn new(cache: &Path, kind: Kind) -> Self {
        Mirs {
            folder: cache.join("mir"),
            kind,
            seen: Seen::new(cache.join("mir").join(format!("seen{}", kind.suffix()))),
        }
    }

    /// Where the one with this hash is, if it is there.
    pub fn path(&self, digest: Digest) -> PathBuf {
        self.folder.join(format!("{digest}{}", self.kind.suffix()))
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
    /// One that nothing wrote to since this host read it whole isn't read again, by [`Seen`]. Who uses what is in it still
    /// checks its bytes, with [`Self::read`].
    pub fn renew(&self, digest: Digest) -> bool {
        let is_there = self.is_seen(digest) || self.is_whole(digest);
        if is_there && let Ok(file) = fs::File::options().write(true).open(self.path(digest)) {
            let used = file.metadata().and_then(|it| it.modified());
            let is_recent = used.is_ok_and(|it| it.elapsed().is_ok_and(|it| it < RENEWED));
            if !is_recent {
                // Without it, the file is only deleted earlier. This changes its stamp, so the next call reads it once more: a new
                // stamp noted here could hide a write that came between.
                let _ = file.set_modified(SystemTime::now());
            }
        }
        is_there
    }

    /// Whether it is here, and Git has it for the program in this folder.
    pub fn is_committed(&self, folder: &Path, digest: Digest) -> bool {
        committed(folder).is_ok_and(|it| it == digest) && self.renew(digest)
    }

    fn is_seen(&self, digest: Digest) -> bool {
        let stamp = fs::metadata(self.path(digest)).ok();
        let stamp = stamp.and_then(|it| Stamp::of(&it));
        self.seen.get(digest, stamp).is_some()
    }

    /// Reads all of it, and notes that if its hash is right.
    fn is_whole(&self, digest: Digest) -> bool {
        let Ok(file) = fs::File::open(self.path(digest)) else {
            return false;
        };
        let reading = Reading::start(&file, SystemTime::now());
        if self.read(digest).is_none() {
            self.seen.forget(digest);
            return false;
        }
        // If another file took its place meanwhile, this is the stamp of the old one, which the new one hasn't.
        if let Ok(stamp) = reading.and_then(|it| it.end(&file)) {
            self.seen.note(digest, stamp, digest);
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

/// Public reads always use HTTPS. Only the legacy GitHub publisher uses gh.
pub struct Releases<'a> {
    repository: &'a str,
    base: Option<&'a str>,
    gh: Vec<OsString>,
}

impl<'a> Releases<'a> {
    pub fn of(root: &'a Root) -> Self {
        Releases {
            repository: &root.repository,
            base: root.mir_url.as_deref().map(|url| url.trim_end_matches('/')),
            gh: vec!["gh".into()],
        }
    }

    fn github(&self, digest: Digest, key: &str) -> String {
        format!(
            "https://github.com/{}/releases/download/{}/{key}",
            self.repository,
            release_of(digest)
        )
    }

    fn url(&self, digest: Digest, key: &str) -> String {
        match self.base {
            Some(base) => format!("{base}/{key}"),
            None => self.github(digest, key),
        }
    }
}

/// A release has room for 1,000 files, so there is one for each first digit of a hash.
fn release_of(digest: Digest) -> String {
    let name = digest.to_string();
    format!("mir-{}", name.get(..1).unwrap_or_default())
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

/// Keep the concurrency of the sixteen release downloads, even for a repository with many more programs.
/// A digest shared by multiple names needs only one transfer.
fn each_object(wanted: &Named, run: impl Fn(Digest) -> Result<bool> + Sync) -> Result<Vec<String>> {
    let unique = wanted.values().copied().collect::<BTreeSet<_>>();
    let mut selected = BTreeSet::new();
    let objects = Vec::from_iter(unique);
    for batch in objects.chunks(16) {
        thread::scope(|scope| -> Result<()> {
            let mut jobs = Vec::new();
            for &digest in batch {
                let run = &run;
                jobs.push((digest, scope.spawn(move || run(digest))));
            }
            for (digest, job) in jobs {
                if job
                    .join()
                    .map_err(|_| anyhow::anyhow!("an HTTP worker panicked"))??
                {
                    selected.insert(digest);
                }
            }
            Ok(())
        })?;
    }
    Ok(wanted
        .iter()
        .filter(|(_, it)| selected.contains(it))
        .map(|(name, _)| name.clone())
        .collect())
}

/// Stream through EOF so a truncated frame fails even if its decoded prefix has the expected digest.
fn verify(path: &Path, digest: Digest, out: impl Write) -> Result<()> {
    let mut hashing = Hashing::new(out);
    copy(
        &mut zstd::Decoder::new(fs::File::open(path)?)?,
        &mut hashing,
    )?;
    let found = hashing.digest();
    ensure!(found == digest, "expected SHA-256 {digest}, got {found}");
    Ok(())
}

impl Releases<'_> {
    /// Runs GitHub's command line. An error has what it says.
    fn gh(&self, words: &[&str]) -> Result<String> {
        let (program, first) = self.gh.split_first().context("no command")?;
        let done = Command::new(program)
            .args(first)
            .args(words)
            .output()
            .context("can't start `gh`, which publishes the MIR to GitHub")?;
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

    /// Check the digest before the atomic rename. MIR stays compressed, line maps stay plain.
    pub fn fetch(&self, wanted: &Named, mirs: &Mirs) -> Result<Vec<String>> {
        each_object(wanted, |digest| {
            if mirs.renew(digest) {
                return Ok(false);
            }
            let key = mirs.kind.asset(digest);
            let url = self.url(digest, &key);
            place(&mirs.path(digest), |file| {
                let lines = match mirs.kind {
                    Kind::Mir => None,
                    Kind::Lines => Some(tempfile::NamedTempFile::new()?),
                };
                let packed = lines.as_ref().unwrap_or(file).path();
                http::get(&url, packed).with_context(|| {
                    let names = wanted.iter()
                        .filter(|(_, d)| **d == digest)
                        .map(|(name, _)| name.as_str())
                        .collect::<Vec<_>>().join(" ");
                    format!("can't get the {} of {names}. On x86-64 Linux, `snek {} {names}` makes that, and `snek upload {names}` uploads it", mirs.kind.shown(), mirs.kind.maker())
                })?;
                match lines {
                    None => verify(file.path(), digest, std::io::sink()),
                    Some(tmp) => verify(tmp.path(), digest, file),
                }
                .with_context(|| format!("{key} is damaged"))
            })?;
            Ok(true)
        })
    }

    pub fn check(&self, wanted: &Named, kind: Kind) -> Result<()> {
        let missing = each_object(wanted, |digest| {
            Ok(!http::has(&self.url(digest, &kind.asset(digest)))?)
        })?
        .join(" ");
        ensure!(
            missing.is_empty(),
            "no public object has the {} of {missing} (HTTP 404), which other hosts need. `snek upload {missing}` uploads it",
            kind.shown()
        );
        Ok(())
    }

    /// Backfill reads the original release bytes even on a host without a cache or proofs.
    pub fn backfill(&self, wanted: &Named, kind: Kind) -> Result<Vec<String>> {
        self.r2(wanted, kind, |digest, path| {
            let key = kind.asset(digest);
            http::get(&self.github(digest, &key), path)?;
            verify(path, digest, std::io::sink()).with_context(|| format!("{key} is damaged"))
        })
    }

    fn r2(
        &self,
        wanted: &Named,
        kind: Kind,
        prepare: impl Fn(Digest, &Path) -> Result<()> + Sync,
    ) -> Result<Vec<String>> {
        ensure!(
            self.base.is_some(),
            "R2 upload requires mir_url in snek.toml"
        );
        each_object(wanted, |digest| {
            let key = kind.asset(digest);
            if http::has(&self.url(digest, &key))? {
                return Ok(false);
            }
            let work = tempfile::tempdir()?;
            let path = work.path().join(&key);
            prepare(digest, &path)?;
            http::put(&key, &path)
        })
    }

    /// Uploads only missing objects, and gives the names of their programs.
    pub fn upload(&self, wanted: &Named, mirs: &Mirs) -> Result<Vec<String>> {
        if self.base.is_some() {
            return self.r2(wanted, mirs.kind, |digest, path| {
                let bytes = mirs.read(digest).with_context(|| {
                    format!("this host lacks the {} {digest}", mirs.kind.shown())
                })?;
                zstd::stream::copy_encode(&bytes[..], fs::File::create(path)?, RELEASE_LEVEL)?;
                Ok(())
            });
        }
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
                let notes = "The MIR of our programs, which Rattle proved on the host that uploaded it, and where it was written, each file named by the SHA-256 hash of its content before compression. `snek fetch` gets what a checkout needs, and accepts only the hashes that Git has. No file is ever replaced.";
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
