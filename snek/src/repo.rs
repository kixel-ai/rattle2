//! This checkout: its crates, its pins, and what a run leaves in it.

use anyhow::{Context, Result, anyhow, bail, ensure};
use snek::Digest;
use snek::answers::Wanted;
use snek::cases::{self, Case};
use snek::explain::Record;
use snek::ledger::Target;
use snek::manifest::{self, Entry, Manifest, Root};
use snek::modules::{declares_foreign, of_program};
use snek::plan::{Crate, Foreign, Logic, Tools};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;
use tempfile::NamedTempFile;

use crate::seen::{Reading, Seen, Stamp};
use crate::store::{Store, hash};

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

/// Our own files and folders in rattle/ that print a program, and run the interpreter.
const PRINTING: [&str; 5] = [
    "print.sh",
    "interpret.sh",
    "steps.py",
    "mirtext",
    "interpret",
];

/// The folders in rattle/ with crates that are proved another way: with programs that others wrote, or with another library.
const OTHERS: [&str; 2] = ["corpus", "stdlib32"];

/// The folders of a crate that Rattle sees.
pub const PARTS: [&str; 4] = ["src", "specs", "lemmas", "proofs"];

/// The crate in this folder with these files that Rattle sees, and what is in those of `src/`.
pub fn crate_of(
    folder: &str,
    files: BTreeMap<String, Digest>,
    sources: &BTreeMap<String, Vec<u8>>,
) -> Crate {
    Crate {
        folder: folder.to_owned(),
        files,
        below: Vec::new(),
        is_foreign: sources.values().any(|it| declares_foreign(it)),
        of_program: of_program(sources),
    }
}

/// What a crate is read for.
#[derive(Clone, Copy)]
pub enum Reader<'a> {
    /// Steps that may run, which see this run's own copy of each file.
    Run(&'a Store),
    /// Only to say what holds. A file that is as it was when its hash was noted isn't read again.
    Look(&'a Seen),
}

impl Reader<'_> {
    /// The hash of these bytes, which it just read.
    pub fn add(self, bytes: &[u8]) -> Result<Digest> {
        match self {
            Reader::Run(store) => Ok(store.add_lazy(bytes.to_vec())),
            Reader::Look(_) => Ok(Digest::of(bytes)),
        }
    }

    /// The hash of what is in a file.
    fn file(self, path: &Path) -> Result<Digest> {
        match self {
            Reader::Run(store) => Ok(store.add_lazy(fs::read(path)?)),
            Reader::Look(seen) => looked(path, seen),
        }
    }
}

/// The hash of what is in a file, or was when it last changed.
pub fn looked(path: &Path, seen: &Seen) -> Result<Digest> {
    let name = Digest::of(path.as_os_str().as_encoded_bytes());
    if let Some(digest) = seen.get(name, Stamp::of(&fs::metadata(path)?)) {
        return Ok(digest);
    }
    let file = File::open(path)?;
    let reading = Reading::start(&file, SystemTime::now())?;
    let digest = hash(&file)?;
    seen.note(name, reading.end(&file)?, digest);
    Ok(digest)
}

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

    /// Reads and checks every `snek.toml` of this checkout. It gets nothing of the crates of other repositories, which
    /// `external::resolve` does.
    pub fn manifest(&self) -> Result<Manifest> {
        let mut entries = Vec::new();
        find(&self.root.join("rattle"), "", &mut entries)?;
        Ok(Manifest::new(
            read_toml(&self.root.join("snek.toml"))?,
            entries,
        )?)
    }

    /// The hashes of this checkout's files that an earlier look took.
    pub fn seen(&self) -> Seen {
        Seen::new(self.state().join("seen"))
    }

    /// Reads a crate once, so that an edit during the run changes nothing.
    pub fn read(&self, folder: &Path, reader: Reader<'_>) -> Result<Crate> {
        let shown = folder.strip_prefix(&self.root).unwrap_or(folder);
        let shown = shown
            .to_str()
            .with_context(|| format!("{} isn't UTF-8", folder.display()))?;
        ensure!(folder.is_dir(), "{shown} is no folder");
        let (mut files, mut sources) = (BTreeMap::new(), BTreeMap::new());
        for part in PARTS {
            if fs::symlink_metadata(folder.join(part)).is_err() {
                continue;
            }
            walk(folder, part, &mut |path, whole| {
                if is_of_cargo(path) {
                    return Ok(());
                }
                let digest = if part == "src" {
                    let text = fs::read(whole)?;
                    let digest = reader.add(&text)?;
                    sources.insert(path.to_owned(), text);
                    digest
                } else {
                    reader.file(whole)?
                };
                files.insert(path.to_owned(), digest);
                Ok(())
            })?;
        }
        Ok(crate_of(shown, files, &sources))
    }

    /// Reads what the crate in this folder of rattle/ says of its foreign code. Also returns what it names that isn't there, which
    /// makes a proof stale, and without which there is no new one.
    pub fn foreign(
        &self,
        folder: &str,
        declared: &manifest::Foreign,
        store: &Store,
        reader: Reader<'_>,
    ) -> Result<(Foreign, Vec<String>)> {
        let (mut sources, mut missing) = (BTreeMap::new(), Vec::new());
        for path in declared.sources.iter().chain([&declared.image]) {
            let mut found = BTreeMap::new();
            for file in self.listed(path)? {
                read_into(&self.root, &file, reader, &mut found)?;
            }
            if found.is_empty() {
                missing.push(path.clone());
            }
            sources.append(&mut found);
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

    /// The files below this path that Git knows or would add. It still knows one that was just deleted, which isn't here.
    pub fn listed(&self, path: &str) -> Result<BTreeSet<String>> {
        let listed = output(
            Command::new("git")
                .args(["--literal-pathspecs", "ls-files", "-coz"])
                .args(["--exclude-standard", "--", path])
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
            read_into(&ours, name, Reader::Run(store), &mut files)?;
        }
        Ok(in_sandbox(files))
    }

    /// The recorded cases of this folder's program. A new one has none.
    pub fn cases(&self, folder: &str) -> Result<Vec<Case>> {
        let path = self.root.join("rattle").join(folder).join(cases::PATH);
        if !path.exists() {
            return Ok(Vec::new());
        }
        let shown = || format!("can't read {}", path.display());
        cases::read(&fs::read_to_string(&path).with_context(shown)?).with_context(shown)
    }

    /// The files that Git knows or would add, whose changes make a program's MIR and answers stale.
    pub fn sources(&self) -> Result<Sources<'_>> {
        Ok(Sources {
            repo: self,
            files: self.listed("rattle")?,
            owned: None,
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

/// The files behind each program of one manifest, each hashed once.
pub struct Sources<'a> {
    repo: &'a Repo,
    files: BTreeSet<String>,
    /// The same by the crate whose folder has them, once `of` was asked. Those in no crate are under None.
    owned: Option<BTreeMap<Option<String>, Vec<String>>>,
    hashes: BTreeMap<String, Digest>,
    /// What only the program of a crate has, by the crate's folder.
    of_programs: BTreeMap<String, BTreeSet<String>>,
}

impl Sources<'_> {
    /// The hashes of all that the MIR and the answers of this folder's program come from, for its `sources.sha256`. Last come
    /// the files of other repositories, if `manifest` has them.
    pub fn of(&mut self, manifest: &Manifest, folder: &str) -> Result<String> {
        let chain = manifest.declared(folder).context("it has no snek.toml")?;
        for it in chain.iter().filter(|it| manifest.outside(it).is_none()) {
            if !self.of_programs.contains_key(it) {
                let found = self.of_program(it)?;
                self.of_programs.insert(it.clone(), found);
            }
        }
        let files = &self.files;
        let owned = self.owned.get_or_insert_with(|| {
            let mut owned = BTreeMap::<_, Vec<_>>::new();
            for file in files {
                // A crate inside of another one's folder is no part of it.
                let folders = Path::new(inside(file)).ancestors().skip(1);
                let mut folders = folders.filter_map(Path::to_str);
                let owner = folders.find(|it| manifest.has(it)).map(str::to_owned);
                // Every program comes from those.
                let owner = owner.filter(|_| !is_printing(file));
                owned.entry(owner).or_default().push(file.clone());
            }
            owned
        });
        let is_source = |own: &str, file: &str| {
            let inside = inside(file);
            let part = inside
                .strip_prefix(own)
                .unwrap_or(inside)
                .trim_start_matches('/');
            if is_of_cargo(part) {
                return false;
            }
            // Of a crate below, only what a step sees of a library.
            if own != folder {
                let of_program = self.of_programs.get(own);
                return PARTS.iter().any(|it| is_below(part, it))
                    && !of_program.is_some_and(|it| it.contains(part));
            }
            // What a crate's proof, inputs and MIR don't come from.
            let is_other = [
                "api.json",
                "snek.toml",
                // `just record` picks inputs with it.
                "cases.py",
                "LICENSE",
                mir2llvm::AXIOMS,
                rattle_lower::lines::LINES,
            ]
            .contains(&part)
                || [".md", ".c"].iter().any(|it| part.ends_with(it));
            !is_other && !is_below(part, "mir")
        };
        let shared = owned.get(&None).into_iter().flatten();
        let mut files: BTreeSet<_> = shared.filter(|it| is_printing(it)).cloned().collect();
        for own in &chain {
            let theirs = owned.get(&Some(own.clone())).into_iter().flatten();
            files.extend(theirs.filter(|it| is_source(own, it)).cloned());
        }
        let mut text = format!("{}  snek.toml\n", settings(manifest, &chain, folder));
        for file in files {
            let digest = match self.hashes.get(&file) {
                Some(it) => *it,
                None => {
                    let digest = Digest::of(&self.repo.bytes(&file)?);
                    self.hashes.insert(file.clone(), digest);
                    digest
                }
            };
            text.push_str(&format!("{digest}  {file}\n"));
        }
        // Git's names for them start with a commit and a colon, as no path in rattle/ does.
        let all = manifest.chain(folder).unwrap_or_default();
        let outside = all.iter().filter_map(|it| manifest.outside(it));
        let outside: BTreeMap<_, _> = outside.flat_map(|it| &it.files).collect();
        for (file, digest) in outside {
            text.push_str(&format!("{digest}  {file}\n"));
        }
        Ok(text)
    }

    fn of_program(&self, folder: &str) -> Result<BTreeSet<String>> {
        let folder = format!("rattle/{folder}/");
        let mut sources = BTreeMap::new();
        for file in &self.files {
            let own = file.strip_prefix(&folder).filter(|it| is_below(it, "src"));
            if let Some(own) = own {
                sources.insert(own.to_owned(), self.repo.bytes(file)?);
            }
        }
        Ok(of_program(&sources))
    }
}

/// A file's path in rattle/.
fn inside(file: &str) -> &str {
    file.strip_prefix("rattle/").unwrap_or(file)
}

/// Whether every program is printed or run with it.
fn is_printing(file: &str) -> bool {
    let inside = inside(file);
    let mut ours = PRINTING.iter();
    ours.any(|it| inside == *it || is_below(inside, it))
}

fn is_below(file: &str, folder: &str) -> bool {
    file.strip_prefix(folder)
        .is_some_and(|it| it.starts_with('/'))
}

/// Whether this file of a crate is only of the package of Rust in the same folder, which Rattle sees nothing of. So neither a new
/// version of that nor `snek rs materialize` makes the MIR stale.
pub fn is_of_cargo(part: &str) -> bool {
    part.ends_with(".rs") || ["Cargo.toml", "Cargo.lock", "src/generated/snek.toml"].contains(&part)
}

/// What the manifests say that decides a program's MIR and answers, and nothing of the rest.
fn settings(manifest: &Manifest, chain: &[String], folder: &str) -> Digest {
    let rattle = &manifest.root().rattle;
    let mut parts = vec![
        rattle.commit.clone(),
        rattle.compiler.to_string(),
        rattle.stdlib.sha256.to_string(),
    ];
    for it in chain {
        parts.push(it.clone());
        parts.push(manifest.declared(it).unwrap_or_default().join(" "));
        parts.extend(manifest.outside(it).map(|it| it.from.place()));
    }
    if let Ok(it) = wanted(manifest, folder) {
        parts.extend([&it.exports, &it.interpreted, &it.shown].map(|it| it.join(" ")));
        parts.extend(it.calls);
    }
    Digest::of_parts(parts.iter().map(|it| it.as_bytes()))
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
        // No crate is in a part of another, nor in what Cargo built there, which can have a copy of it. A link could lead anywhere.
        if !entry.file_type().with_context(failed)?.is_dir() {
            continue;
        }
        let is_inside = |it: &str| PARTS.contains(&it) || it == "target";
        let is_other = |it: &&str| (file.is_file() && is_inside(it)) || OTHERS.contains(it);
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
    reader: Reader<'_>,
    files: &mut BTreeMap<String, Digest>,
) -> Result<()> {
    walk(root, path, &mut |path, whole| {
        files.insert(path.to_owned(), reader.file(whole)?);
        Ok(())
    })
}

/// Gives each file at or below this path, with where it is.
pub fn walk(
    root: &Path,
    path: &str,
    each: &mut impl FnMut(&str, &Path) -> Result<()>,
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
                walk(root, &format!("{path}/{name}"), each)?;
            }
        }
    } else if kind.is_file() {
        each(path, &whole).with_context(failed)?;
    } else {
        // A link could name anything on this host, and Rattle's code would see it.
        bail!("{} is no file or folder", whole.display());
    }
    Ok(())
}
