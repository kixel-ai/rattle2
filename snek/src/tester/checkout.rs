//! The crates of this checkout as they are now, and the hashes of what they are made of.

use super::process::{Processes, each};
use crate::repo::Repo;
use crate::store::Limits;
use anyhow::{Context, Result, ensure};
use snek::Digest;
use snek::manifest::Manifest;
use snek::testing::cargo::{Built, lists_of, read_in};
use snek::testing::verdict::has_example;
use snek::testing::workspace::Workspace;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::SystemTime;

/// What changes whenever a file does.
type Stamp = (SystemTime, u64, u64);

pub struct Checkout {
    pub root: PathBuf,
    pub manifest: Manifest,
    pub workspace: Workspace,
    debug: bool,
    /// Each file that something was decided by, as it was before that.
    stamps: Mutex<BTreeMap<String, Stamp>>,
    hashes: Mutex<BTreeMap<String, Digest>>,
}

/// The Rust that `mir2rs` writes for some crates.
#[derive(Default, Clone)]
pub struct Written {
    /// The hash of its files, for each crate.
    pub digests: BTreeMap<String, Digest>,
    /// The crates whose Rust may have an example in a comment.
    pub documented: BTreeSet<String>,
}

fn lock<T>(it: &Mutex<T>) -> MutexGuard<'_, T> {
    it.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Only the explicit debugging command builds this private copy. Feed Cargo
/// the exact translations we hash and check after the build. No checkout or
/// proof ledger is modified, even if the test process is killed.
fn debug_workspace(root: &Path, out: &Path, files: &BTreeSet<String>) -> Result<()> {
    for file in files {
        let path = out.join(file);
        fs::create_dir_all(path.parent().context("workspace file has no parent")?)?;
        fs::copy(root.join(file), path).with_context(|| format!("can't stage {file}"))?;
    }
    if files.contains("generated/build.rs") {
        fs::write(
            out.join("generated/build.rs"),
            concat!(
                include_str!("debug_build.rs"),
                "\n",
                include_str!("../../../mir2rs-rt/src/wasm.rs")
            ),
        )?;
    }
    Ok(())
}

impl Checkout {
    pub fn open(repo: &Repo, processes: &Processes, debug: Option<PathBuf>) -> Result<Self> {
        let manifest = repo.manifest()?;
        let mut git = processes.command("git", &BTreeMap::new());
        git.args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ]);
        let listed = processes.output_of(in_folder(git, &repo.root))?;
        // Git still knows one that was just deleted.
        let files = listed.split_terminator('\0');
        let files: BTreeSet<_> = files
            .filter(|it| !it.starts_with(".tmp/") && repo.root.join(it).is_file())
            .map(str::to_owned)
            .collect();
        let root = debug.as_ref().unwrap_or(&repo.root).clone();
        if debug.is_some() {
            debug_workspace(&repo.root, &root, &files)?;
        }
        let mut cargo = processes.command("cargo", &BTreeMap::new());
        cargo.args(["metadata", "--format-version=1", "--locked"]);
        let metadata = processes.output_of(in_folder(cargo, &root))?;
        let workspace = Workspace::new(
            serde_json::from_str(&metadata).context("Cargo's metadata isn't as expected")?,
            files,
            &manifest,
        )?;
        let checkout = Checkout {
            root,
            manifest,
            workspace,
            debug: debug.is_some(),
            stamps: Mutex::default(),
            hashes: Mutex::default(),
        };
        for file in checkout.workspace.files() {
            // What the Rust comes from. The MIR itself isn't here, but its hash is.
            let folders = [
                "mir2rs/",
                "mir2rs-rt/",
                "rattle-ir/",
                "rattle-lower/",
                "snek-manifest/",
                "snek/",
            ];
            let is_source = folders.iter().any(|it| file.starts_with(it))
                || file.contains("/mir/")
                || file.ends_with("snek.toml");
            if is_source {
                checkout.watch(file)?;
            }
        }
        Ok(checkout)
    }

    fn stamp(&self, file: &str) -> Result<Stamp> {
        use std::os::unix::fs::MetadataExt;
        let found = fs::metadata(self.root.join(file)).with_context(|| format!("no {file}"))?;
        Ok((found.modified()?, found.len(), found.ino()))
    }

    fn watch(&self, file: &str) -> Result<()> {
        let stamp = self.stamp(file)?;
        // The first counts, as someone may have read it since then.
        lock(&self.stamps).entry(file.to_owned()).or_insert(stamp);
        Ok(())
    }

    /// Whether no file changed since we read it, or a pass would be recorded for another one's inputs.
    pub fn is_unchanged(&self) -> bool {
        let stamps = lock(&self.stamps);
        let mut all = stamps.iter();
        all.all(|(file, before)| self.stamp(file).is_ok_and(|it| it == *before))
    }

    /// The hash of a file, which is read once.
    pub fn hash(&self, file: &str) -> Result<Digest> {
        if let Some(it) = lock(&self.hashes).get(file) {
            return Ok(*it);
        }
        self.watch(file)?;
        let bytes = fs::read(self.root.join(file)).with_context(|| format!("can't read {file}"))?;
        let digest = Digest::of(&bytes);
        lock(&self.hashes).insert(file.to_owned(), digest);
        Ok(digest)
    }

    /// The files that the runtime's own tests are about.
    pub fn runtime(&self) -> Vec<&str> {
        self.workspace.runtime().collect()
    }

    /// Only Rust programs that Cargo can reach, including those behind wrappers.
    pub fn programs(&self, packages: &BTreeSet<String>) -> Result<Vec<String>> {
        let crates: BTreeSet<String> = if packages.is_empty() {
            self.workspace.generated().map(str::to_owned).collect()
        } else {
            let mut found = BTreeSet::new();
            for package in packages {
                found.extend(
                    self.workspace
                        .closure(package)?
                        .own
                        .into_iter()
                        .filter(|it| self.workspace.is_generated(it)),
                );
            }
            found
        };
        Ok(crates.into_iter().collect())
    }

    /// Gets the Rust digest for generated crates reachable from the requested packages.
    pub fn translate(
        &self,
        is_for_size: bool,
        lanes: usize,
        crates: &[String],
        limits: Limits,
    ) -> Result<Written> {
        let all = each(crates, lanes, |it| {
            let program = self
                .root
                .join(self.manifest.path(self.manifest.folder(it)?));
            let mut files = crate::rs::cached_files(&program, it, is_for_size)?;
            if self.debug {
                let out = self
                    .root
                    .join(".tmp")
                    .join(if is_for_size { "size" } else { "speed" })
                    .join(it);
                fs::create_dir_all(&out)?;
                for (name, text) in &files {
                    fs::write(out.join(name), text)?;
                }
            }
            files.sort_by(|left, right| left.0.cmp(&right.0));
            let documented = files.iter().any(|(_, text)| has_example(text));
            let parts = files
                .iter()
                .flat_map(|(name, text)| [name.as_bytes(), text.as_bytes()]);
            Ok((Digest::of_parts(parts), documented))
        })?;
        let mut written = Written::default();
        for (name, (digest, is_documented)) in crates.iter().zip(all) {
            written.digests.insert(name.clone(), digest);
            if is_documented {
                written.documented.insert(name.clone());
            }
        }
        crate::rs::tidy(limits)?;
        Ok(written)
    }

    /// Fails if rustc read something for a crate that its key doesn't have: a file of ours that isn't in
    /// [`Workspace::inputs`], or other Rust than what the hash in `written` is of.
    pub fn check_read(&self, name: &str, built: &Built, written: &Written) -> Result<()> {
        let (known, own) = (
            self.workspace.inputs(name)?,
            self.workspace.closure(name)?.own,
        );
        for made in built.made(name, &own) {
            let missed: Vec<_> = self.files_read(made)?.difference(&known).cloned().collect();
            ensure!(
                missed.is_empty(),
                "{name} reads {missed:?}, which `Workspace::inputs` doesn't have"
            );
        }
        self.check_written(&own, built, written)
    }

    /// The part of that which is about the Rust that `mir2rs` writes, for all of these crates that it is of.
    pub fn check_written(
        &self,
        own: &BTreeSet<String>,
        built: &Built,
        written: &Written,
    ) -> Result<()> {
        for it in own.iter().filter(|it| self.workspace.is_generated(it)) {
            for folder in built.written(it)? {
                let (digest, _) = read_written(Path::new(folder))?;
                ensure!(
                    written.digests.get(it) == Some(&digest),
                    "the build of {it} wrote other Rust to {folder} than what its key has; did a file of mir2rs/ change meanwhile?"
                );
            }
        }
        Ok(())
    }

    /// Our files that rustc read to make this, from the list that it leaves beside it.
    fn files_read(&self, made: &[String]) -> Result<BTreeSet<String>> {
        let lists: BTreeSet<_> = made.iter().flat_map(|it| lists_of(it)).collect();
        let lists: Vec<_> = lists.iter().filter(|it| Path::new(it).is_file()).collect();
        ensure!(
            !lists.is_empty(),
            "rustc left no list of what it read for {made:?}"
        );
        let mut found = BTreeSet::new();
        for list in lists {
            for file in read_in(&fs::read_to_string(list)?) {
                let file = plain(&self.root.join(file));
                let Ok(inside) = file.strip_prefix(&self.root) else {
                    continue;
                };
                if !inside.starts_with(".tmp") {
                    found.insert(inside.to_string_lossy().into_owned());
                }
            }
        }
        ensure!(
            !found.is_empty(),
            "rustc's list for {made:?} has none of our files"
        );
        Ok(found)
    }

    /// Whether rustdoc may find a test in a crate's comments.
    pub fn has_docs(&self, name: &str, written: &Written) -> Result<bool> {
        if written.documented.contains(name) {
            return Ok(true);
        }
        let folder = format!("{}/src/", self.workspace.folder(name)?);
        let own = self.workspace.files();
        for file in own.filter(|it| it.starts_with(&folder) && it.ends_with(".rs")) {
            if has_example(&fs::read_to_string(self.root.join(file))?) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// The hash of the names and the bytes of all files that `mir2rs` wrote to this folder, and whether one may have an example.
pub fn read_written(folder: &Path) -> Result<(Digest, bool)> {
    let mut files = BTreeMap::new();
    let entries = fs::read_dir(folder).with_context(|| format!("no {}", folder.display()))?;
    for entry in entries {
        let entry = entry?;
        let bytes = fs::read(entry.path());
        let bytes = bytes.with_context(|| format!("can't read {}", entry.path().display()))?;
        files.insert(entry.file_name().into_encoded_bytes(), bytes);
    }
    ensure!(!files.is_empty(), "{} is empty", folder.display());
    let is_documented = files
        .values()
        .any(|it| has_example(&String::from_utf8_lossy(it)));
    let parts = files.iter().flat_map(|it| [it.0.as_slice(), it.1]);
    Ok((Digest::of_parts(parts), is_documented))
}

pub fn in_folder(mut command: std::process::Command, folder: &Path) -> std::process::Command {
    command.current_dir(folder);
    command
}

/// The path without `.` and `..`, which it may have even where nothing is.
fn plain(path: &Path) -> PathBuf {
    let mut found = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                found.pop();
            }
            _ => found.push(part),
        }
    }
    found
}
