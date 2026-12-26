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

use crate::bundle;
use crate::seen::{Reading, Seen, Stamp};
use crate::store::{Store, hash};

#[cfg(test)]
mod test;

pub struct Repo {
    pub root: PathBuf,
    /// The folder in it with the crates.
    pub crates_dir: String,
}

/// The Rattle that all is proved with, from the root's `snek.toml` or as `snek` brings it, and where `snek toolchain` puts it.
pub struct Pins {
    pub commit: String,
    pub compiler: Digest,
    pub stdlib_hash: String,
    pub mir_url: Option<String>,
    pub stdlib: PathBuf,
    pub checkout: PathBuf,
    /// All of them, as assignments for the scripts.
    pub shell: String,
}

/// The file beside a program's answers with the hashes of all that those and its MIR come from.
pub const SOURCES_FILE: &str = "sources.sha256";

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

fn toml_basic_string(value: &str) -> String {
    let mut escaped = String::from('"');
    for character in value.chars() {
        match character {
            '\u{08}' => escaped.push_str("\\b"),
            '\t' => escaped.push_str("\\t"),
            '\n' => escaped.push_str("\\n"),
            '\u{0C}' => escaped.push_str("\\f"),
            '\r' => escaped.push_str("\\r"),
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            character if character.is_control() => {
                let code = u32::from(character);
                if code <= 0xFFFF {
                    escaped.push_str(&format!("\\u{code:04X}"));
                } else {
                    escaped.push_str(&format!("\\U{code:08X}"));
                }
            }
            character => escaped.push(character),
        }
    }
    escaped.push('"');
    escaped
}

impl Repo {
    /// The repository that `cargo run` is from, or that this folder is in.
    pub fn find() -> Result<Self> {
        let start = match std::env::var_os("CARGO_MANIFEST_DIR") {
            Some(it) => PathBuf::from(it),
            None => std::env::current_dir()?,
        };
        Self::above(&start)
    }

    /// The closest folder above whose `snek.toml` is a repository's, and not a crate's.
    fn above(start: &Path) -> Result<Self> {
        for folder in start.ancestors() {
            let file = folder.join("snek.toml");
            if file.is_file() && read_toml::<toml::Table>(&file)?.contains_key("repository") {
                return Self::at(fs::canonicalize(folder)?);
            }
        }
        bail!(
            "no folder above {} has a snek.toml that names its `repository`, as the root of one with crates of Rattle does",
            start.display()
        )
    }

    /// The one with this root.
    pub fn at(root: PathBuf) -> Result<Self> {
        let file = root.join("snek.toml");
        let named = match file.exists() {
            true => read_toml::<toml::Table>(&file)?.remove("crates_dir"),
            false => None,
        };
        let crates_dir = named.map_or(Ok(manifest::crates_dir()), toml::Value::try_into);
        Ok(Repo {
            root,
            crates_dir: crates_dir.context("the `crates_dir` in snek.toml is no text")?,
        })
    }

    /// The path in the repository of the crate in this folder.
    pub fn path(&self, folder: &str) -> String {
        [self.crates_dir.as_str(), folder].join("/")
    }

    /// Where that is on this host.
    pub fn folder(&self, folder: &str) -> PathBuf {
        self.root.join(&self.crates_dir).join(folder)
    }

    /// The folder of the crate that this path in the repository is about, if it is one of a crate.
    pub fn inside<'a>(&self, path: &'a str) -> Option<&'a str> {
        path.strip_prefix(&self.crates_dir)?.strip_prefix('/')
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
            ("RATTLE_CACHE", quoted(&cache)?),
            ("STDLIB", quoted(&stdlib_folder)?),
        ];
        Ok(Pins {
            commit: rattle.commit.clone(),
            compiler: rattle.compiler,
            stdlib_hash: stdlib.sha256.to_string(),
            mir_url: root.stdlib_mir_url().map(str::to_owned),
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
        let root = self.settings()?;
        find(self, &root.skipped, "", &mut entries)?;
        bundle::complete(&root, &mut entries)?;
        Ok(Manifest::new(root, entries)?)
    }

    /// The root's `snek.toml`. One without a `[rattle]` gets the pinned Rattle of `snek`, which our programs in it compile with.
    fn settings(&self) -> Result<Root> {
        let file = self.root.join("snek.toml");
        let mut own: toml::Table = read_toml(&file)?;
        if !own.contains_key("rattle") {
            let mut ours: toml::Table = toml::from_str(bundle::text("snek.toml")?)?;
            let repository = ours.remove("repository").context("ours has one")?;
            let mir_url = ours.remove("mir_url");
            let mut rattle = ours.remove("rattle").context("ours has one")?;
            let stdlib = rattle.get_mut("stdlib").and_then(toml::Value::as_table_mut);
            let stdlib = stdlib.context("ours has one")?;
            stdlib.entry("repository").or_insert(repository);
            if let Some(url) = mir_url {
                stdlib.entry("mir_url").or_insert(url);
            }
            own.insert("rattle".to_owned(), rattle);
        }
        if let Some(url) = own.get("mir_url").and_then(toml::Value::as_str) {
            crate::http::base(url).context("invalid mir_url in snek.toml")?;
        }
        if let Some(url) = own
            .get("rattle")
            .and_then(|it| it.get("stdlib"))
            .and_then(|it| it.get("mir_url"))
            .and_then(toml::Value::as_str)
        {
            crate::http::base(url).context("invalid rattle.stdlib.mir_url in snek.toml")?;
        }
        let read = own.try_into();
        read.map_err(|it: toml::de::Error| anyhow!("{}: {it}", file.display()))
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
        if let Some(brought) = self.brought(shown) {
            let (mut files, mut sources) = (BTreeMap::new(), BTreeMap::new());
            for (path, bytes) in brought {
                if is_of_cargo(path) || !PARTS.iter().any(|it| is_below(path, it)) {
                    continue;
                }
                files.insert(path.to_owned(), reader.add(bytes)?);
                if is_below(path, "src") {
                    sources.insert(path.to_owned(), bytes.to_vec());
                }
            }
            return Ok(crate_of(shown, files, &sources));
        }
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

    /// The files of the crate at this path, if only `snek` has it. Without a snek.toml, a folder there is no crate.
    fn brought(&self, path: &str) -> Option<Vec<(&'static str, &'static [u8])>> {
        let files = bundle::crate_at(self.inside(path)?)?;
        (!self.root.join(path).join("snek.toml").exists()).then_some(files)
    }

    /// Reads what the crate in this folder says of its foreign code. Also returns what it names that isn't there, which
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
        let axioms = format!("{}/{}", self.path(folder), declared.axioms);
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

    /// The recorded cases of this folder's program. A new one has none.
    pub fn cases(&self, folder: &str) -> Result<Vec<Case>> {
        let path = self.folder(folder).join(cases::PATH);
        if !path.exists() {
            return Ok(Vec::new());
        }
        let shown = || format!("can't read {}", path.display());
        cases::read(&fs::read_to_string(&path).with_context(shown)?).with_context(shown)
    }

    /// The files that Git knows or would add, whose changes make a program's MIR and answers stale.
    pub fn sources(&self) -> Result<Sources<'_>> {
        let mut files = self.listed(&self.crates_dir)?;
        // Those of `snek` count, and not what this repository may have in their place.
        files.retain(|it| !self.inside(it).is_some_and(is_printing));
        let brought = bundle::PRINTING.into_iter().flat_map(bundle::ours);
        let brought = brought.map(|(path, bytes)| (path.to_owned(), bytes));
        let mut brought: BTreeMap<_, _> = brought.collect();
        for folder in bundle::CRATES.map(|it| self.path(it)) {
            let Some(own) = self.brought(&folder) else {
                continue;
            };
            // It may still have other crates below it, whose files are theirs.
            let parts = PARTS.map(|it| format!("{folder}/{it}"));
            let is_of_another = |file: &str| {
                let above = Path::new(file).ancestors().skip(1);
                above
                    .take_while(|it| *it != Path::new(&folder))
                    .any(|it| self.root.join(it).join("snek.toml").exists())
            };
            files.retain(|it| !parts.iter().any(|part| is_below(it, part)) || is_of_another(it));
            for (path, bytes) in own {
                brought.insert(format!("{folder}/{path}"), bytes);
            }
        }
        Ok(Sources {
            repo: self,
            files,
            brought,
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
    pub fn is_ours(&self, folder: &str) -> bool {
        self.inside(folder).is_some()
    }

    /// Replaces that, for a crate of ours.
    pub fn set_record(&self, folder: &str, target: Target, record: &Record) -> Result<()> {
        if !self.is_ours(folder) {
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
        // One from before that key has the folders of now, and nothing said that they are skipped.
        let file = folder.path().join("snek.toml");
        if !read_toml::<toml::Table>(&file)?.contains_key("skipped")
            && let Some(skipped) =
                read_toml::<toml::Table>(&repo.root.join("snek.toml"))?.get("skipped")
        {
            let skipped = skipped
                .as_array()
                .context("the root skipped setting isn't an array")?
                .iter()
                .map(|it| {
                    it.as_str()
                        .map(toml_basic_string)
                        .context("the root skipped setting contains a non-string")
                })
                .collect::<Result<Vec<_>>>()?;
            let text = format!(
                "skipped = [{}]\n{}",
                skipped.join(", "),
                fs::read_to_string(&file)?
            );
            fs::write(&file, text)?;
        }
        Ok(Tree { commit, folder })
    }

    /// The same as a checkout, though Git knows nothing of it.
    pub fn repo(&self) -> Result<Repo> {
        Repo::at(self.folder.path().to_owned())
    }
}

/// The files behind each program of one manifest, each hashed once.
pub struct Sources<'a> {
    repo: &'a Repo,
    files: BTreeSet<String>,
    /// The files that `snek` has itself, by the names that a `sources.sha256` has for them.
    brought: BTreeMap<String, &'static [u8]>,
    /// Each file by its nearest enclosing crate. The bundled printing tools are shared by every program.
    owned: Option<BTreeMap<Option<String>, Vec<String>>>,
    hashes: BTreeMap<String, Digest>,
    /// What only the program of a crate has, by the crate's folder.
    of_programs: BTreeMap<String, BTreeSet<String>>,
}

impl Sources<'_> {
    /// The hashes of all that the MIR and the answers of this folder's program come from, for its `sources.sha256`. Last come
    /// the files of other repositories, if `manifest` has them.
    pub fn of(&mut self, manifest: &Manifest, folder: &str) -> Result<String> {
        let declared = manifest.declared(folder).context("it has no snek.toml")?;
        // A crate of another repository can use one that is ours or that `snek` brings.
        let all = manifest.chain(folder).unwrap_or_default();
        let chain: Vec<_> = (all.iter())
            .filter(|it| declared.contains(it) || manifest.outside(it).is_none())
            .cloned()
            .collect();
        let mut text = format!("{}  snek.toml\n", settings(manifest, &declared, folder));
        for line in self.lines(manifest, &chain, folder)? {
            text.push_str(&line);
        }
        // Git's names for them start with a commit and a colon, as no path in rattle/ does.
        let outside = all.iter().filter_map(|it| manifest.outside(it));
        let outside: BTreeMap<_, _> = outside.flat_map(|it| &it.files).collect();
        for (file, digest) in outside {
            text.push_str(&format!("{digest}  {file}\n"));
        }
        Ok(text)
    }

    /// The lines of a `sources.sha256` for this crate below a program, if it is one that `snek` can bring.
    pub fn below(&mut self, manifest: &Manifest, folder: &str) -> Result<Vec<String>> {
        let mut lines = self.lines(manifest, &[folder.to_owned()], "")?;
        let own = format!("  {}/", self.repo.path(folder));
        lines.retain(|it| it.contains(&own));
        Ok(lines)
    }

    /// The lines for the files of these crates, of which the program is in `folder`, and for what prints it.
    fn lines(
        &mut self,
        manifest: &Manifest,
        chain: &[String],
        folder: &str,
    ) -> Result<Vec<String>> {
        for it in chain.iter().filter(|it| manifest.outside(it).is_none()) {
            if !self.of_programs.contains_key(it) {
                let found = self.of_program(it)?;
                self.of_programs.insert(it.clone(), found);
            }
        }
        let owned = self.owned.get_or_insert_with(|| {
            let mut owned = BTreeMap::<_, Vec<_>>::new();
            for file in self.files.iter().chain(self.brought.keys()) {
                // Printing tools keep their bundled names even when crates_dir differs.
                if file.strip_prefix("rattle/").is_some_and(is_printing) {
                    owned.entry(None).or_default().push(file.clone());
                    continue;
                }
                let Some(inside) = self.repo.inside(file) else {
                    continue;
                };
                let folders = Path::new(inside).ancestors().skip(1);
                let mut folders = folders.filter_map(Path::to_str);
                if let Some(owner) =
                    folders.find(|it| manifest.has(it) || bundle::CRATES.contains(it))
                {
                    owned
                        .entry(Some(owner.to_owned()))
                        .or_default()
                        .push(file.clone());
                }
            }
            owned
        });
        let is_source = |own: &str, file: &str| {
            let inside = self.repo.inside(file).unwrap_or(file);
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
                rattle_lower::binding::AXIOMS,
                rattle_lower::lines::LINES,
            ]
            .contains(&part)
                || [".md", ".c"].iter().any(|it| part.ends_with(it));
            !is_other && !is_below(part, "mir")
        };
        let mut files: BTreeSet<_> = owned.get(&None).into_iter().flatten().cloned().collect();
        for own in chain {
            let theirs = owned.get(&Some(own.clone())).into_iter().flatten();
            files.extend(theirs.filter(|it| is_source(own, it)).cloned());
        }
        let mut lines = Vec::new();
        for file in files {
            let digest = match self.hashes.get(&file) {
                Some(it) => *it,
                None => {
                    let digest = Digest::of(&self.bytes(&file)?);
                    self.hashes.insert(file.clone(), digest);
                    digest
                }
            };
            lines.push(format!("{digest}  {file}\n"));
        }
        Ok(lines)
    }

    fn of_program(&self, folder: &str) -> Result<BTreeSet<String>> {
        let folder = format!("{}/", self.repo.path(folder));
        let mut sources = BTreeMap::new();
        for file in self.files.iter().chain(self.brought.keys()) {
            let own = file.strip_prefix(&folder).filter(|it| is_below(it, "src"));
            if let Some(own) = own {
                sources.insert(own.to_owned(), self.bytes(file)?);
            }
        }
        Ok(of_program(&sources))
    }

    fn bytes(&self, file: &str) -> Result<Vec<u8>> {
        match self.brought.get(file) {
            Some(it) => Ok(it.to_vec()),
            None => self.repo.bytes(file),
        }
    }
}

/// Whether this file in the folder of the crates is one of those that print a program, or in its place.
fn is_printing(inside: &str) -> bool {
    let mut names = bundle::PRINTING.iter();
    names.any(|it| inside == *it || is_below(inside, it))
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
        if it == folder {
            parts.push(chain.join(" "));
        } else {
            parts.push(manifest.library_declared(it).unwrap_or_default().join(" "));
        }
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
        .with_context(|| format!("{} has no {TRANSLATED}", manifest.path(folder)))
}

fn read_toml<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let text =
        fs::read_to_string(path).with_context(|| format!("can't read {}", path.display()))?;
    toml::from_str(&text).map_err(|it| anyhow!("{}: {it}", path.display()))
}

/// Finds the crates below a folder, which are the folders with a `snek.toml`.
fn find(
    repo: &Repo,
    skipped: &BTreeSet<String>,
    name: &str,
    found: &mut Vec<(String, Entry)>,
) -> Result<()> {
    let folder = &repo.folder(name);
    let file = folder.join("snek.toml");
    if file.is_file() {
        let entry: Entry = read_toml(&file)?;
        ensure!(
            entry.program_deps.is_empty() || folder.join("src/main.rt").is_file(),
            "{} has program-deps but no src/main.rt",
            repo.path(name)
        );
        found.push((name.to_owned(), entry));
    }
    // Without this, nobody would notice that a new crate is never proved.
    ensure!(
        file.exists() || !folder.join("proofs").exists(),
        "{} has proofs and no snek.toml",
        repo.path(name)
    );
    let failed = || format!("can't read {}", folder.display());
    for entry in fs::read_dir(folder).with_context(failed)? {
        let entry = entry.with_context(failed)?;
        // No crate is in a part of another, nor in what Cargo built there, which can have a copy of it. A link could lead anywhere.
        if !entry.file_type().with_context(failed)?.is_dir() {
            continue;
        }
        let own = entry.file_name();
        let is_inside = |it: &str| PARTS.contains(&it) || it == "target";
        let Some(own) = own.to_str().filter(|it| !(file.is_file() && is_inside(it))) else {
            continue;
        };
        let inside = format!("{name}/{own}");
        let inside = inside.trim_start_matches('/');
        if !skipped.contains(inside) {
            find(repo, skipped, inside, found)?;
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
pub fn tools(pins: &Pins, store: &Store) -> Result<Tools> {
    // A step sees each where `rattle/` has it, in /ours.
    let ours = |names: &[&str]| {
        let mut files = BTreeMap::new();
        for (path, bytes) in names.iter().flat_map(|it| bundle::ours(it)) {
            let inside = path.strip_prefix("rattle").context("it is in rattle/")?;
            files.insert(format!("/ours{inside}"), store.add_bytes(bytes)?);
        }
        anyhow::Ok(files)
    };
    Ok(Tools {
        harness: harness(pins, store)?,
        printing: ours(&bundle::PRINTING)?,
        joining: ours(&["steps.py", "corpus/join"])?,
        marking: ours(&["steps.py", "lines"])?,
    })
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
