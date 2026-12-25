//! This checkout: its crates, its pins, and what a run leaves in it.

use anyhow::{Context, Result, anyhow, bail, ensure};
use snek::Digest;
use snek::answers::Wanted;
use snek::explain::Record;
use snek::ledger::Target;
use snek::manifest::{self, Entry, Manifest, Root};
use snek::modules::{declares_foreign, of_program};
use snek::plan::{Crate, Foreign, Logic, Tools};
use snek::sources::{self, Listed, PARTS, PRINTING, Program};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::NamedTempFile;

use crate::store::Store;

#[cfg(test)]
mod test;

pub struct Repo {
    pub root: PathBuf,
}

/// The Rattle that all is proved with, from the root's `snek.toml`, and where `rattle/toolchain.sh` puts it.
pub struct Pins {
    pub commit: String,
    pub compiler: Digest,
    pub stdlib_hash: String,
    pub stdlib: PathBuf,
    pub checkout: PathBuf,
    /// All of them, as assignments for the scripts.
    pub shell: String,
}

/// The file beside a program's answers with the hashes of all that those and its MIR come from.
pub const SOURCES_FILE: &str = "sources.sha256";

/// The folders in rattle/ with crates that are proved another way: with programs that others wrote, or with another library.
const OTHERS: [&str; 2] = ["corpus", "stdlib32"];

/// What a command prints, or an error with what it says.
pub fn output(command: &mut Command) -> Result<String> {
    let done = command
        .output()
        .with_context(|| format!("can't start {command:?}"))?;
    if !done.status.success() {
        bail!(
            "{command:?} failed: {}",
            String::from_utf8_lossy(&done.stderr).trim()
        );
    }
    Ok(String::from_utf8(done.stdout)?)
}

impl Repo {
    /// The checkout that `cargo run` is from, or that this folder is in.
    pub fn find() -> Result<Self> {
        let start = match std::env::var_os("CARGO_MANIFEST_DIR") {
            Some(it) => PathBuf::from(it),
            None => std::env::current_dir()?,
        };
        let root = start
            .ancestors()
            .find(|it| it.join("snek.toml").exists() && it.join("rattle").is_dir());
        let root =
            root.with_context(|| format!("{} is in no checkout of rattle2", start.display()))?;
        Ok(Repo {
            root: fs::canonicalize(root)?,
        })
    }

    /// The pins, for the caches in this folder.
    pub fn pins(root: &Root, caches: &Path) -> Result<Pins> {
        let (rattle, stdlib) = (&root.rattle, &root.rattle.stdlib);
        let cache = caches.join("rattle2").join(&rattle.commit);
        let stdlib_folder = cache.join(format!("stdlib-{}", stdlib.sha256));
        let quoted = |it: &Path| {
            let it = it.to_str().context("the cache's folder isn't UTF-8")?;
            Ok::<_, anyhow::Error>(format!("'{}'", it.replace('\'', "'\\''")))
        };
        let shell = [
            ("RATTLE_COMMIT", rattle.commit.clone()),
            ("RATTLE_SHA256", rattle.compiler.to_string()),
            ("STDLIB_REPOSITORY", root.repository.clone()),
            ("STDLIB_RELEASE", stdlib.release.clone()),
            ("STDLIB_SHA256", stdlib.sha256.to_string()),
            ("RATTLE_CACHE", quoted(&cache)?),
            ("STDLIB", quoted(&stdlib_folder)?),
        ];
        Ok(Pins {
            commit: rattle.commit.clone(),
            compiler: rattle.compiler,
            stdlib_hash: stdlib.sha256.to_string(),
            stdlib: stdlib_folder,
            checkout: cache.join("src"),
            shell: shell
                .map(|(name, value)| format!("{name}={value}\n"))
                .concat(),
        })
    }

    /// Reads and checks every `snek.toml`.
    pub fn manifest(&self) -> Result<Manifest> {
        let mut entries = Vec::new();
        find(&self.root.join("rattle"), "", &mut entries)?;
        Ok(Manifest::new(
            read_toml(&self.root.join("snek.toml"))?,
            entries,
        )?)
    }

    /// Reads a crate once, so that an edit during the run changes nothing.
    pub fn read(&self, folder: &Path, store: &Store) -> Result<Crate> {
        let shown = folder.strip_prefix(&self.root).unwrap_or(folder);
        let shown = shown
            .to_str()
            .with_context(|| format!("{} isn't UTF-8", folder.display()))?;
        let mut files = BTreeMap::new();
        ensure!(folder.is_dir(), "{shown} is no folder");
        for part in PARTS {
            if fs::symlink_metadata(folder.join(part)).is_ok() {
                read_into(folder, part, store, &mut files)?;
            }
        }
        let mut sources = BTreeMap::new();
        for (path, digest) in &files {
            if path.starts_with("src/") {
                sources.insert(path.clone(), fs::read(store.file(*digest)?)?);
            }
        }
        Ok(Crate {
            folder: shown.to_owned(),
            files,
            below: Vec::new(),
            is_foreign: sources.values().any(|it| declares_foreign(it)),
            of_program: of_program(&sources),
        })
    }

    /// Reads what the crate in this folder of rattle/ says of its foreign code. Also returns what it names that isn't there, which
    /// makes a proof stale, and without which there is no new one.
    pub fn foreign(
        &self,
        folder: &str,
        declared: &manifest::Foreign,
        store: &Store,
    ) -> Result<(Foreign, Vec<String>)> {
        let paths = declared.sources.iter().chain([&declared.image]);
        let paths: Vec<_> = paths.map(String::as_str).collect();
        let listed = self.listed(&paths)?;
        let (files, missing) = sources::of_image(&listed, &paths);
        let mut missing: Vec<_> = missing.into_iter().map(str::to_owned).collect();
        let mut sources = BTreeMap::new();
        for file in files {
            read_into(&self.root, file, store, &mut sources)?;
        }
        let axioms = format!("rattle/{folder}/{}", declared.axioms);
        let list = match fs::read(self.root.join(&axioms)) {
            Ok(it) => Some(store.add_bytes(&it)?),
            Err(it) if it.kind() == std::io::ErrorKind::NotFound => {
                missing.push(axioms);
                None
            }
            Err(it) => return Err(it).with_context(|| format!("can't read {axioms}")),
        };
        let foreign = Foreign {
            image: declared.image.clone(),
            sources,
            axioms: (declared.axioms.clone(), list),
            stack: declared.stack,
        };
        Ok((foreign, missing))
    }

    /// The files at or below these paths that Git knows or would add. It still knows one that was just deleted, which isn't here.
    fn listed(&self, paths: &[&str]) -> Result<BTreeSet<String>> {
        let listed = output(
            Command::new("git")
                .args(["--literal-pathspecs", "ls-files", "-coz"])
                .args(["--exclude-standard", "--"])
                .args(paths)
                .current_dir(&self.root),
        )?;
        let files = listed.split_terminator('\0');
        let files = files.filter(|it| fs::symlink_metadata(self.root.join(it)).is_ok());
        Ok(files.map(str::to_owned).collect())
    }

    /// These files and folders in rattle/.
    fn ours(&self, names: &[&str], store: &Store) -> Result<BTreeMap<String, Digest>> {
        let ours = self.root.join("rattle");
        let mut files = BTreeMap::new();
        for name in names {
            read_into(&ours, name, store, &mut files)?;
        }
        Ok(in_sandbox(files))
    }

    /// The inputs for the interpreter, which a script of ours prints.
    pub fn cases(&self, folder: &str) -> Result<String> {
        let own = self.root.join(folder).join("cases.py");
        let script = if own.exists() {
            own
        } else {
            self.root.join("rattle/cases.py")
        };
        output(
            Command::new("python3")
                .arg("-I")
                .arg(script)
                .current_dir(&self.root),
        )
    }

    /// The files that Git knows or would add, whose changes make a program's MIR and answers stale.
    pub fn sources<'a>(&'a self, manifest: &'a Manifest) -> Result<Sources<'a>> {
        let files = self.listed(&["rattle"])?.into_iter();
        Ok(Sources {
            repo: self,
            manifest,
            files: files.map(|it| Listed::new(manifest, it)).collect(),
            hashes: BTreeMap::new(),
            of_programs: BTreeMap::new(),
        })
    }

    fn bytes(&self, path: &str) -> Result<Vec<u8>> {
        fs::read(self.root.join(path)).with_context(|| format!("can't read {path}"))
    }

    fn state(&self) -> PathBuf {
        self.root.join(".tmp/snek")
    }

    fn record_path(&self, folder: &str, target: Target) -> PathBuf {
        self.state()
            .join(target.as_str())
            .join(format!("{}.json", folder.replace('/', "+")))
    }

    /// The last run here of a crate for this target.
    pub fn record(&self, folder: &str, target: Target) -> Result<Option<Record>> {
        let path = self.record_path(folder, target);
        match fs::read(&path) {
            Ok(it) => {
                let record = serde_json::from_slice(&it);
                Ok(Some(record.with_context(|| {
                    format!("{} isn't what snek wrote; delete it", path.display())
                })?))
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error).with_context(|| format!("can't read {}", path.display())),
        }
    }

    /// Whether it is a crate of ours, which someone may ask about again, and not a copy with a planted bug.
    pub fn is_ours(folder: &str) -> bool {
        folder.starts_with("rattle/")
    }

    /// Replaces that, for a crate of ours.
    pub fn set_record(&self, folder: &str, target: Target, record: &Record) -> Result<()> {
        if !Self::is_ours(folder) {
            return Ok(());
        }
        write(
            &self.record_path(folder, target),
            &serde_json::to_vec(record)?,
        )
    }

    /// Where AnTT's cache for the trials of a crate stays. With another compiler or logic, it is another file.
    pub fn trial_cache(&self, folder: &str, toolchain: Digest) -> PathBuf {
        let name = Digest::of_parts([folder.as_bytes(), toolchain.as_bytes()]);
        self.state().join("trial-cache").join(format!("{name}.tar"))
    }

    /// Where the words of a step that failed go.
    pub fn log(&self, step: &str) -> PathBuf {
        self.state().join("log").join(format!("{step}.txt"))
    }
}

/// The files of a commit, in a folder that goes with this.
pub struct Tree {
    pub commit: String,
    folder: tempfile::TempDir,
}

impl Tree {
    /// Which commit this names.
    pub fn commit(repo: &Repo, name: &str) -> Result<String> {
        let mut git = Command::new("git");
        git.args(["rev-parse", "--verify", "--end-of-options"]);
        git.arg(format!("{name}^{{commit}}"));
        Ok(output(git.current_dir(&repo.root))?.trim().to_owned())
    }

    /// The files of one that `commit` gave.
    pub fn of(repo: &Repo, commit: String) -> Result<Self> {
        let git = |words: &[&str]| output(Command::new("git").args(words).current_dir(&repo.root));
        let place = repo.root.join(".tmp/snek");
        fs::create_dir_all(&place)?;
        let folder = tempfile::Builder::new().prefix("base-").tempdir_in(place)?;
        let archive = folder.path().join("tree.tar");
        let to = archive
            .to_str()
            .context("the checkout's folder isn't UTF-8")?;
        git(&["archive", "--output", to, &commit])?;
        output(
            Command::new("tar")
                .arg("-xf")
                .arg(&archive)
                .current_dir(folder.path()),
        )?;
        ensure!(
            folder.path().join("snek.toml").exists(),
            "{commit} is from before each crate had a snek.toml"
        );
        Ok(Tree { commit, folder })
    }

    /// The same as a checkout, though Git knows nothing of it.
    pub fn repo(&self) -> Repo {
        Repo {
            root: self.folder.path().to_owned(),
        }
    }
}

/// The files behind each program, each hashed once.
pub struct Sources<'a> {
    repo: &'a Repo,
    manifest: &'a Manifest,
    files: Vec<Listed>,
    hashes: BTreeMap<String, Digest>,
    /// What only the program of a crate has, by the crate's folder.
    of_programs: BTreeMap<String, BTreeSet<String>>,
}

impl Sources<'_> {
    /// The hashes of all that the MIR and the answers of this folder's program come from, for its `sources.sha256`.
    pub fn of(&mut self, folder: &str) -> Result<String> {
        let chain = self.manifest.chain(folder);
        let chain = chain.context("it has no snek.toml")?;
        for it in &chain {
            if !self.of_programs.contains_key(it) {
                let found = self.of_program(it)?;
                self.of_programs.insert(it.clone(), found);
            }
        }
        let own_cases = format!("rattle/{folder}/cases.py");
        let program = Program {
            folder,
            chain: &chain,
            has_cases: self.files.iter().any(|it| it.path == own_cases),
            of_programs: &self.of_programs,
        };
        let mut files = Vec::new();
        for it in self.files.iter().filter(|it| program.comes_from(it)) {
            let path = it.path.as_str();
            let digest = match self.hashes.get(path) {
                Some(it) => *it,
                None => {
                    let digest = Digest::of(&self.repo.bytes(path)?);
                    self.hashes.insert(path.to_owned(), digest);
                    digest
                }
            };
            files.push((path, digest));
        }
        let settings = sources::settings(self.manifest, folder);
        Ok(sources::text(settings, files.into_iter()))
    }

    fn of_program(&self, folder: &str) -> Result<BTreeSet<String>> {
        let mut files = BTreeMap::new();
        for it in &self.files {
            if let Some((own, part)) = &it.of
                && own == folder
                && part.starts_with("src/")
            {
                files.insert(part.clone(), self.repo.bytes(&it.path)?);
            }
        }
        Ok(of_program(&files))
    }
}

/// The tables of a `snek.toml` that say what of a program is translated.
pub const TRANSLATED: &str = "[rs], [c] or [js]";

/// What is printed of a program, and run in the interpreter.
pub fn wanted(manifest: &Manifest, folder: &str) -> Result<Wanted> {
    manifest
        .wanted(folder)
        .with_context(|| format!("rattle/{folder} has no {TRANSLATED}"))
}

fn read_toml<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let text =
        fs::read_to_string(path).with_context(|| format!("can't read {}", path.display()))?;
    toml::from_str(&text).map_err(|it| anyhow!("{}: {it}", path.display()))
}

/// Finds the crates below a folder, which are the folders with a `snek.toml`.
fn find(folder: &Path, name: &str, found: &mut Vec<(String, Entry)>) -> Result<()> {
    let file = folder.join("snek.toml");
    if file.is_file() {
        found.push((name.to_owned(), read_toml(&file)?));
    }
    // Without this, nobody would notice that a new crate is never proved.
    ensure!(
        file.exists() || !folder.join("proofs").exists(),
        "rattle/{name} has proofs and no snek.toml"
    );
    let failed = || format!("can't read {}", folder.display());
    for entry in fs::read_dir(folder).with_context(failed)? {
        let entry = entry.with_context(failed)?;
        // No crate is in a part of another, and a link could lead anywhere.
        if !entry.file_type().with_context(failed)?.is_dir() {
            continue;
        }
        let is_other = |it: &&str| (file.is_file() && PARTS.contains(it)) || OTHERS.contains(it);
        if let Some(it) = entry.file_name().to_str().filter(|it| !is_other(it)) {
            find(
                &entry.path(),
                format!("{name}/{it}").trim_start_matches('/'),
                found,
            )?;
        }
    }
    Ok(())
}

/// Writes a file whole or not at all. A link in its place, which a sandbox may have left there, isn't followed.
pub fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    place(path, |file| Ok(std::io::Write::write_all(file, bytes)?))
}

/// The same for what this function writes.
pub fn place(path: &Path, fill: impl FnOnce(&mut NamedTempFile) -> Result<()>) -> Result<()> {
    let folder = path.parent().context("a file has a folder")?;
    let failed = || format!("can't write {}", path.display());
    fs::create_dir_all(folder).with_context(failed)?;
    let mut file = NamedTempFile::new_in(folder).with_context(failed)?;
    fill(&mut file).with_context(failed)?;
    file.persist(path).with_context(failed)?;
    Ok(())
}

/// The names of the logic's libraries, which the bundle lists in order.
pub fn logic(pins: &Pins) -> Result<Logic> {
    let names = |file: &str| {
        let path = pins.stdlib.join(file);
        let text =
            fs::read_to_string(&path).with_context(|| format!("can't read {}", path.display()))?;
        let names = text
            .lines()
            .map(|it| it.split_whitespace().next().map(str::to_owned));
        names
            .collect::<Option<Vec<_>>>()
            .with_context(|| format!("{} has an empty line", path.display()))
    };
    Ok(Logic {
        crates: names("logic.hashes")?,
        linux: names("linux_logic.hashes")?,
    })
}

/// The files of Rattle's own that run a crate's tests.
pub fn harness(pins: &Pins, store: &Store) -> Result<BTreeMap<String, Digest>> {
    let files = [
        ("src/main.rt", "harness/plain.rt"),
        ("src/protocol.rt", "harness/protocol.rt"),
        ("run_tests.sh", "run_tests.sh"),
    ];
    let read = |(name, file): (&str, &str)| {
        let path = pins.checkout.join("rattle/bazel").join(file);
        let bytes = fs::read(&path).with_context(|| format!("can't read {}", path.display()))?;
        Ok((name.to_owned(), store.add_bytes(&bytes)?))
    };
    files.into_iter().map(read).collect()
}

/// All that a plan may need besides the crates.
pub fn tools(repo: &Repo, pins: &Pins, store: &Store) -> Result<Tools> {
    // A checkout may lack these, such as that of an older commit. Then only what needs them fails.
    let optional = |path| match repo.root.join("rattle").join(path).exists() {
        true => repo.ours(&["steps.py", path], store),
        false => Ok(BTreeMap::new()),
    };
    Ok(Tools {
        harness: harness(pins, store)?,
        printing: repo.ours(&PRINTING, store)?,
        joining: optional("corpus/join")?,
        marking: optional("lines")?,
    })
}

/// Where a step sees files of rattle/.
fn in_sandbox(files: BTreeMap<String, Digest>) -> BTreeMap<String, Digest> {
    let files = files.into_iter();
    files.map(|it| (format!("/ours/{}", it.0), it.1)).collect()
}

fn read_into(
    root: &Path,
    path: &str,
    store: &Store,
    files: &mut BTreeMap<String, Digest>,
) -> Result<()> {
    let whole = root.join(path);
    let failed = || format!("can't read {}", whole.display());
    let kind = fs::symlink_metadata(&whole)
        .with_context(failed)?
        .file_type();
    if kind.is_dir() {
        for entry in fs::read_dir(&whole).with_context(failed)? {
            let name = entry?.file_name();
            let name = name
                .to_str()
                .with_context(|| format!("a name in {} isn't UTF-8", whole.display()))?;
            // Python's own, which no step reads.
            if OsStr::new(name) != "__pycache__" {
                read_into(root, &format!("{path}/{name}"), store, files)?;
            }
        }
    } else if kind.is_file() {
        files.insert(
            path.to_owned(),
            store.add_bytes(&fs::read(&whole).with_context(failed)?)?,
        );
    } else {
        // A link could name anything on this host, and Rattle's code would see it.
        bail!("{} is no file or folder", whole.display());
    }
    Ok(())
}
