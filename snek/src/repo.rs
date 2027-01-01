//! This checkout: its crates, its pins, and what a run leaves in it.

use anyhow::{Context, Result, anyhow, bail, ensure};
use rattle_ir::modules::{is_for_tests, may_declare_foreign, of_program};
use snek::Digest;
use snek::answers::Wanted;
use snek::cases::{self, Case};
use snek::explain::Record;
use snek::ledger::Target;
use snek::manifest::{self, Entry, Host, Manifest, Root, Targets, ToolHost};
use snek::plan::{Crate, Foreign, Logic, Tools};
use snek_manifest::{CratePattern, is_rattle_part};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::SystemTime;
use tempfile::NamedTempFile;

use crate::bundle;
use crate::seen::{Reading, Seen, Stamp};
use crate::store::{Store, hash};

#[cfg(test)]
mod test;

pub struct Repo {
    pub root: PathBuf,
    /// The validated repository-relative roots whose crates are discovered.
    pub crates: Vec<CratePattern>,
    /// The first root's directory for legacy command interfaces.
    pub crates_dir: String,
    /// The root's `snek.toml` of an older commit with the keys of now. Its file stays as the commit has it, which its own build reads.
    adapted: Option<toml::Table>,
    /// What Rattle sees of each crate that this run wrote again, by its folder. Git doesn't have those files.
    written: Mutex<BTreeMap<String, Arc<Written>>>,
}

/// The files of a crate, by their paths in it.
pub type Written = BTreeMap<String, String>;

/// Where what `snek ffi` writes is, for the crates that Git doesn't have whole.
pub const GLUE: &str = ".tmp/ffi-glue";

/// The Rattle that this host proves with, from the root's `snek.toml` or as `snek` brings it, and where `snek toolchain` puts it.
pub struct Pins {
    pub commit: String,
    pub compiler: Digest,
    pub stdlib_hash: String,
    /// What the unpacked bundle has to be, by `toolchain::contents`.
    pub manifest: Option<Digest>,
    /// The HTTPS base of its bundle.
    pub stdlib_url: Option<String>,
    pub stdlib: PathBuf,
    pub checkout: PathBuf,
    /// All of them, as assignments for the scripts.
    pub shell: String,
}

/// The bundle of LLVM and Binaryen for this host.
#[derive(Debug, PartialEq, Eq)]
pub struct ToolPin {
    pub sha256: Digest,
    /// The base that has it.
    pub url: String,
}

impl ToolPin {
    /// Where its archive is.
    #[cfg_attr(not(feature = "llvm"), expect(dead_code, reason = "nothing runs it"))]
    pub fn archive(&self) -> String {
        let base = self.url.trim_end_matches('/');
        format!("{base}/tools-{}.tar.zst", self.sha256)
    }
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
        name: snek_manifest::normalize_name(folder)
            .unwrap_or_else(|_| manifest::name_of(folder).to_owned()),
        files,
        below: Vec::new(),
        is_foreign: sources.values().any(|it| may_declare_foreign(it)),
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

/// Match the native relative path to its slash-separated name in the manifest.
pub fn manifest_folder<'a>(manifest: &'a Manifest, inside: &'a Path) -> Option<&'a str> {
    #[cfg(windows)]
    if inside.to_str()?.contains('\\') {
        return manifest.crates().find(|it| Path::new(it) == inside);
    }
    inside.to_str().filter(|it| manifest.has(it))
}

impl Repo {
    /// The repository that `cargo run` is from, or that this folder is in.
    pub fn find() -> Result<Self> {
        Self::above(&Self::start()?)
    }

    /// The same, or nothing where no folder above has any `snek.toml`. One that is no root, or that can't be read, may still pin
    /// something, so that is an error.
    pub fn find_any() -> Result<Option<Self>> {
        Self::any_above(&Self::start()?)
    }

    fn start() -> Result<PathBuf> {
        Ok(match std::env::var_os("CARGO_MANIFEST_DIR") {
            Some(it) => PathBuf::from(it),
            None => std::env::current_dir()?,
        })
    }

    /// That for this folder.
    pub fn any_above(start: &Path) -> Result<Option<Self>> {
        let has = |it: &Path| fs::symlink_metadata(it.join("snek.toml")).is_ok();
        if start.ancestors().any(has) {
            Self::above(start).map(Some)
        } else {
            Ok(None)
        }
    }

    /// The closest folder above whose `snek.toml` is a repository's, and not a crate's. It names its `repository` or has a
    /// `[release]`, which no crate below another root may have.
    fn above(start: &Path) -> Result<Self> {
        let mut only_releases: Option<&Path> = None;
        for folder in start.ancestors() {
            let file = folder.join("snek.toml");
            if file.is_file() {
                let Some(table) = snek_manifest::repository(&fs::read_to_string(&file)?)
                    .with_context(|| file.display().to_string())?
                else {
                    continue;
                };
                let is_named = table.repository.is_some();
                if is_named || table.release.is_some() {
                    if let Some(below) = only_releases {
                        bail!(
                            "{} has a [release], which only the repository's root {} may have",
                            below.join("snek.toml").display(),
                            file.display()
                        );
                    }
                    if is_named {
                        return Self::at(fs::canonicalize(folder)?);
                    }
                    only_releases = Some(folder);
                }
            }
            // Another repository may hold this one, such as in its .worktrees/.
            if only_releases.is_some() && folder.join(".git").exists() {
                break;
            }
        }
        if let Some(root) = only_releases {
            return Self::at(fs::canonicalize(root)?);
        }
        bail!(
            "no folder above {} has a snek.toml that names its `repository` or has a `[release]`, as the root of a repository does",
            start.display()
        )
    }

    /// The one with this root.
    pub fn at(root: PathBuf) -> Result<Self> {
        let file = root.join("snek.toml");
        let (crates, crates_dir) = if file.exists() {
            let root: snek_manifest::Root = read_toml(&file)?;
            let crates_dir = root
                .crates
                .first()
                .and_then(|it| it.strip_suffix("/*"))
                .unwrap_or("rattle")
                .to_owned();
            (
                root.crates
                    .into_iter()
                    .map(|it| CratePattern::parse(&it).map_err(|error| anyhow!(error)))
                    .collect::<Result<Vec<_>>>()?,
                crates_dir,
            )
        } else {
            (
                vec![CratePattern::parse("rattle/*").map_err(|error| anyhow!(error))?],
                "rattle".to_owned(),
            )
        };
        Ok(Repo {
            root,
            crates,
            crates_dir,
            adapted: None,
            written: Mutex::default(),
        })
    }

    /// The path in the repository of the crate in this folder.
    pub fn path(&self, folder: &str) -> String {
        self.relative(folder)
    }

    /// Where that is on this host.
    pub fn folder(&self, folder: &str) -> PathBuf {
        self.root.join(self.relative(folder))
    }

    fn relative(&self, folder: &str) -> String {
        let root = &self.crates_dir;
        if let Some(name) = folder.strip_prefix("rattle/") {
            if root == "rattle" || self.root.join(folder).exists() {
                return folder.to_owned();
            }
            let bundled = format!("{root}/{name}");
            if self.root.join(&bundled).exists() {
                return bundled;
            }
            return folder.to_owned();
        }
        if folder == root
            || folder.starts_with(&format!("{root}/"))
            || folder.starts_with("external/")
            || self.root.join(folder).exists()
        {
            folder.to_owned()
        } else {
            format!("{root}/{folder}")
        }
    }

    /// The first root's directory, for tools whose command-line interface still accepts one base.
    pub fn primary_root(&self) -> Result<String> {
        self.crates
            .iter()
            .find_map(|pattern| match pattern {
                CratePattern::Glob {
                    parent,
                    prefix,
                    suffix,
                } if prefix.is_empty() && suffix.is_empty() => Some(parent.clone()),
                _ => None,
            })
            .context("no bare `parent/*` crate root is available for generated glue")
    }

    /// Where the user and the runner find what Rattle sees of a crate that Git doesn't have whole.
    pub fn glue(&self, folder: &str) -> PathBuf {
        self.root.join(GLUE).join(self.path(folder))
    }

    /// Takes this for all that Rattle sees of the crate in this folder, and writes it to [`Repo::glue`] too.
    pub fn set_written(&self, folder: &str, files: Written) -> Result<()> {
        let folder = self.path(folder);
        let place = self.glue(&folder);
        // Two runs in this checkout that write the same would delete each other's temporary files.
        fs::create_dir_all(place.parent().context("a crate has a folder")?)?;
        let lock = crate::store::open_lock(place.with_extension("lock"))?;
        lock.lock()?;
        let mut old = Vec::new();
        for path in crate::mir::files(&place)? {
            // Each by its own name: an empty path would have what is below it start at the root of this host.
            walk(&place, &path, &mut |path, whole| {
                if !files.contains_key(path) {
                    old.push(whole.to_owned());
                }
                Ok(())
            })?;
        }
        for it in old {
            fs::remove_file(&it).with_context(|| format!("can't delete {}", it.display()))?;
        }
        for (path, text) in &files {
            let path = place.join(path);
            if fs::read(&path).ok().as_deref() != Some(text.as_bytes()) {
                write(&path, text.as_bytes())?;
            }
        }
        let mut written = self.written.lock().unwrap_or_else(PoisonError::into_inner);
        written.insert(folder.to_owned(), Arc::new(files));
        Ok(())
    }

    /// What this run wrote of the crate in this folder.
    pub fn written(&self, folder: &str) -> Option<Arc<Written>> {
        let folder = self.path(folder);
        let written = self.written.lock().unwrap_or_else(PoisonError::into_inner);
        written.get(&folder).cloned()
    }

    /// The folder of the crate that this path in the repository is about, if it is one of a crate.
    pub fn inside<'a>(&self, path: &'a str) -> Option<&'a str> {
        (!path.is_empty() && !path.starts_with('/')).then_some(path)
    }

    /// The pins for this host, for the caches in this folder. One that can't prove reads the libraries of x86-64 Linux, such as for
    /// `snek lookup`, and never runs what is there.
    pub fn pins(root: &Root, caches: &Path) -> Result<Pins> {
        let (arch, os) = (std::env::consts::ARCH, std::env::consts::OS);
        Self::pins_for(root, caches, arch, os)
    }

    fn pins_for(root: &Root, caches: &Path, arch: &str, os: &str) -> Result<Pins> {
        let rattle = &root.rattle;
        let host = Host::of(arch, os).unwrap_or(Host::X64Linux);
        let own = rattle.hosts.get(&host);
        let own = own.with_context(|| {
            let known: Vec<_> = rattle.hosts.keys().map(|it| it.as_str()).collect();
            let known = if known.is_empty() {
                "none".to_owned()
            } else {
                known.join(" and ")
            };
            format!(
                "there is no pinned Rattle for {} in `[rattle.hosts]` of snek.toml, which has {known}",
                host.as_str()
            )
        })?;
        let cache = caches.join("snek/rattle").join(&rattle.commit);
        let stdlib_folder = cache.join(format!("stdlib-{}", own.stdlib));
        let quoted = |it: &Path| {
            let it = it.to_str().context("the cache's folder isn't UTF-8")?;
            Ok::<_, anyhow::Error>(format!("'{}'", it.replace('\'', "'\\''")))
        };
        let shell = [
            ("RATTLE_COMMIT", rattle.commit.clone()),
            ("RATTLE_SHA256", own.compiler.to_string()),
            ("RATTLE_CACHE", quoted(&cache)?),
            ("STDLIB", quoted(&stdlib_folder)?),
        ];
        Ok(Pins {
            commit: rattle.commit.clone(),
            compiler: own.compiler,
            stdlib_hash: own.stdlib.to_string(),
            manifest: own.manifest,
            stdlib_url: rattle.url.as_ref().or(root.mir_url.as_ref()).cloned(),
            stdlib: stdlib_folder,
            checkout: cache.join("src"),
            shell: shell
                .map(|(name, value)| format!("{name}={value}\n"))
                .concat(),
        })
    }

    /// The tools for this host: those that the repository pins, if there is one, or else those of `snek`.
    pub fn tool_pin(root: Option<&Root>) -> Result<ToolPin> {
        let (arch, os) = (std::env::consts::ARCH, std::env::consts::OS);
        let host =
            ToolHost::of(arch, os).with_context(|| format!("no bundle is for {arch} {os}"))?;
        Self::tool_pin_for(root, &bundle::pins()?, host)
    }

    /// Whoever pins a bundle has it at their own `mir-url`, unless a `url` says otherwise. So one that a repository doesn't pin itself
    /// comes from that of `snek`, as the repository's own has only its MIR. A `url` in the repository's `[tools]` applies to both.
    fn tool_pin_for(
        root: Option<&Root>,
        ours: &snek_manifest::Root,
        host: ToolHost,
    ) -> Result<ToolPin> {
        let own = root.and_then(|it| it.tools.as_ref());
        let mirror = own.and_then(|it| it.url.as_ref());
        let of = |hosts: Option<&BTreeMap<ToolHost, snek_manifest::Bundle>>, whose| {
            let pinned = hosts.and_then(|it| it.get(&host)).cloned();
            pinned.with_context(|| {
                format!(
                    "{whose} pins no bundle for {} in `[tools.hosts]` of snek.toml",
                    host.as_str()
                )
            })
        };
        let (pinned, url) = if let Some(hosts) = own.and_then(|it| it.hosts.as_ref()) {
            let pinned = of(Some(hosts), "this repository")?;
            let base = mirror.or(root.and_then(|it| it.mir_url.as_ref()));
            let url = pinned.url.as_ref().or(base).cloned();
            (pinned, url)
        } else {
            let tools = ours.tools.as_ref();
            let pinned = of(tools.and_then(|it| it.hosts.as_ref()), "this snek")?;
            let base = tools
                .and_then(|it| it.url.as_ref())
                .or(ours.mir_url.as_ref());
            let url = mirror.or(pinned.url.as_ref()).or(base).cloned();
            (pinned, url)
        };
        Ok(ToolPin {
            sha256: pinned.sha256,
            url: url.context(
                "`[tools]` in snek.toml has hosts, and neither it nor the file has a URL",
            )?,
        })
    }

    /// Reads and checks every `snek.toml` of this checkout. It gets nothing of the crates of other repositories, which
    /// `external::resolve` does.
    pub fn manifest(&self) -> Result<Manifest> {
        let mut entries = Vec::new();
        let root = self.settings()?;
        for skipped in &root.skipped {
            ensure!(
                skipped.split('/').all(|it| !it.is_empty()
                    && it != "."
                    && it != ".."
                    && !it.contains(['\\', ':']))
                    && self.root.join(skipped).is_dir(),
                "skipped directory {skipped:?} must exist in the repository"
            );
        }
        let mut roots = BTreeSet::new();
        for pattern in &self.crates {
            match pattern {
                CratePattern::Exact(path) => {
                    ensure!(
                        self.root.join(path).is_dir(),
                        "crate root {path:?} is not a directory"
                    );
                    roots.insert(path.clone());
                }
                CratePattern::Glob {
                    parent,
                    prefix,
                    suffix,
                } => {
                    let base = self.root.join(parent);
                    ensure!(
                        base.is_dir(),
                        "crate root parent {parent:?} is not a directory"
                    );
                    let mut children = fs::read_dir(&base)
                        .with_context(|| format!("can't read {}", base.display()))?
                        .collect::<std::result::Result<Vec<_>, _>>()?;
                    children.sort_by_key(|it| it.file_name());
                    for child in children {
                        let ty = child.file_type()?;
                        let name = child.file_name();
                        let Some(name) = name.to_str() else { continue };
                        if ty.is_dir()
                            && !ty.is_symlink()
                            && !name.starts_with('.')
                            && name != "target"
                            && name.starts_with(prefix)
                            && name.ends_with(suffix)
                        {
                            roots.insert(if parent.is_empty() {
                                name.to_owned()
                            } else {
                                format!("{parent}/{name}")
                            });
                        }
                    }
                }
            }
        }
        let mut visited = BTreeSet::new();
        for path in roots {
            if root
                .skipped
                .iter()
                .any(|skip| path == *skip || path.starts_with(&format!("{skip}/")))
            {
                continue;
            }
            find(self, &root.skipped, &path, &mut visited, &mut entries)?;
        }
        bundle::complete(&root, &mut entries)?;
        Ok(Manifest::new(root, entries)?)
    }

    /// The root's `snek.toml`. One without a `[rattle]` gets the pinned Rattle of `snek`, which our programs in it compile with.
    pub fn settings(&self) -> Result<Root> {
        let file = self.root.join("snek.toml");
        let mut own: toml::Table = match &self.adapted {
            Some(it) => it.clone(),
            None => read_toml(&file)?,
        };
        if !own.contains_key("rattle") {
            own.insert("rattle".to_owned(), bundle::rattle()?.into());
        }
        let read: Result<Root, _> = own.try_into();
        let root = read.map_err(|it| anyhow!("{}: {it}", file.display()))?;
        for (key, url) in [("mir-url", &root.mir_url), ("rattle.url", &root.rattle.url)] {
            if let Some(url) = url {
                crate::http::base(url).with_context(|| format!("invalid {key} in snek.toml"))?;
            }
        }
        if let Some(tools) = &root.tools {
            let hosts = tools.hosts.iter().flat_map(BTreeMap::values);
            let urls = hosts.map(|it| &it.url).chain([&tools.url]);
            for url in urls.flatten() {
                crate::http::base(url).context("invalid url of [tools] in snek.toml")?;
            }
        }
        Ok(root)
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
        // Manifest and bundle names always use forward slashes.
        #[cfg(windows)]
        let shown = &*shown.replace('\\', "/");
        let written = self.inside(shown).and_then(|it| self.written(it));
        let written = written.as_ref().map(|it| {
            let files = it.iter();
            files
                .map(|(path, text)| (path.as_str(), text.as_bytes()))
                .collect()
        });
        if let Some(whole) = written.or_else(|| self.brought(shown)) {
            let (mut files, mut sources) = (BTreeMap::new(), BTreeMap::new());
            for (path, bytes) in whole {
                if !is_rattle_part(path) {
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
                if !is_rattle_part(path) {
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
        // Not that it has no root, which says nothing of why.
        ensure!(
            !files.is_empty() || !self.is_generated(folder)?,
            "`snek ffi` writes what Rattle sees of {shown}, and nothing did in this run"
        );
        Ok(crate_of(shown, files, &sources))
    }

    /// Whether the crate in this folder says that Git doesn't have it whole.
    fn is_generated(&self, folder: &Path) -> Result<bool> {
        let file = folder.join("snek.toml");
        Ok(file.exists() && read_toml::<Entry>(&file)?.generated.is_some())
    }

    /// The files of the crate at this path, if only `snek` has it. Without a snek.toml, a folder there is no crate.
    fn brought(&self, path: &str) -> Option<Vec<(&'static str, &'static [u8])>> {
        let name = path.strip_prefix("rattle/").unwrap_or(path);
        let files = bundle::crate_at(name)?;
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
        // A status visits every foreign program. Ask Git once per program, as the runner does.
        let paths = declared.sources.iter().chain([&declared.image]);
        for file in self.listed_in(paths.clone())? {
            read_into(&self.root, &file, reader, &mut sources)?;
        }
        for path in paths {
            if !sources.keys().any(|file| Path::new(file).starts_with(path)) {
                missing.push(path.clone());
            }
        }
        if let Some(hosted) = &declared.hosted {
            let hosted_paths: Vec<String> = hosted
                .c
                .iter()
                .chain(&hosted.drivers)
                .cloned()
                .chain(std::iter::once(format!("{folder}/{}", hosted.axioms)))
                .collect();
            for file in self.listed_in(&hosted_paths)? {
                read_into(&self.root, &file, reader, &mut sources)?;
            }
            for path in hosted_paths {
                if !sources
                    .keys()
                    .any(|file| Path::new(file).starts_with(&path))
                {
                    missing.push(path);
                }
            }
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
        self.listed_in([path])
    }

    pub fn listed_in(
        &self,
        paths: impl IntoIterator<Item = impl AsRef<std::ffi::OsStr>>,
    ) -> Result<BTreeSet<String>> {
        let listed = output(
            crate::toolchain::git()
                .args(["--literal-pathspecs", "ls-files", "-coz"])
                .args(["--exclude-standard", "--"])
                .args(paths)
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
        let manifest = self.manifest()?;
        self.sources_from(self.listed_in(manifest.crates())?)
    }

    /// Build the same ledger for an already enumerated local snapshot.
    pub(crate) fn sources_from(&self, mut files: BTreeSet<String>) -> Result<Sources<'_>> {
        // Those of `snek` count, and not what this repository may have in their place.
        files.retain(|it| !self.inside(it).is_some_and(is_printing));
        let brought = bundle::PRINTING.into_iter().flat_map(bundle::ours);
        let brought = brought.map(|(path, bytes)| (path.to_owned(), Cow::Borrowed(bytes)));
        let mut brought: BTreeMap<_, _> = brought.collect();
        let written = self.written.lock().unwrap_or_else(PoisonError::into_inner);
        for (folder, own) in &*written {
            for (path, text) in &**own {
                let bytes = Cow::Owned(text.clone().into_bytes());
                brought.insert(format!("{}/{path}", self.path(folder)), bytes);
            }
        }
        drop(written);
        for folder in bundle::CRATES.map(|it| format!("rattle/{it}")) {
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
                brought.insert(format!("{folder}/{path}"), Cow::Borrowed(bytes));
            }
        }
        Ok(Sources {
            repo: self,
            stdlib: stdlib_digest()?,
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
        let path = Path::new(folder);
        if path.is_absolute() || folder.starts_with("external/") {
            return false;
        }
        let is_crate = self.crates.iter().any(|pattern| {
            let mut candidate = Some(folder);
            while let Some(path) = candidate {
                if pattern.matches(path) {
                    return true;
                }
                candidate = path.rsplit_once('/').map(|(parent, _)| parent);
            }
            false
        });
        (is_crate && self.root.join(folder).is_dir())
            || folder
                .strip_prefix("rattle/")
                .is_some_and(|name| bundle::CRATES.contains(&name))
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
    /// The root's `snek.toml` with the keys of now.
    root: toml::Table,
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
        // Git for Windows does not accept verbatim absolute paths.
        let to = archive
            .strip_prefix(&repo.root)?
            .to_str()
            .context("the checkout's folder isn't UTF-8")?;
        git(&["archive", "--output", to, &commit])?;
        tar::Archive::new(File::open(archive)?).unpack(folder.path())?;
        ensure!(
            folder.path().join("snek.toml").exists(),
            "{commit} is from before each crate had a snek.toml"
        );
        let file = folder.path().join("snek.toml");
        let mut root: toml::Table = read_toml(&file)?;
        let has_skipped = root.contains_key("skipped");
        adapt(&mut root, read_toml(&repo.root.join("snek.toml"))?)?;
        if !has_skipped
            && let Some(skipped) = root.get_mut("skipped").and_then(toml::Value::as_array_mut)
        {
            skipped.retain(|it| {
                it.as_str()
                    .is_some_and(|it| folder.path().join(it).is_dir())
            });
        }
        Ok(Tree {
            commit,
            folder,
            root,
        })
    }

    /// The same as a checkout, though Git knows nothing of it.
    pub fn repo(&self) -> Result<Repo> {
        let root: snek_manifest::Root = self.root.clone().try_into()?;
        Ok(Repo {
            root: self.folder.path().to_owned(),
            crates: root
                .crates
                .clone()
                .into_iter()
                .map(|it| CratePattern::parse(&it).map_err(|error| anyhow!(error)))
                .collect::<Result<Vec<_>>>()?,
            crates_dir: root
                .crates
                .first()
                .and_then(|it| it.strip_suffix("/*"))
                .unwrap_or("rattle")
                .to_owned(),
            adapted: Some(self.root.clone()),
            written: Mutex::default(),
        })
    }
}

/// Gives the root `snek.toml` of an older commit the keys of now, as nobody can add them there.
pub(crate) fn adapt(root: &mut toml::Table, now: toml::Table) -> Result<()> {
    let mut crate_base = None;
    if let Some(value) = root
        .remove("crates-dir")
        .or_else(|| root.remove("crates_dir"))
    {
        ensure!(
            !root.contains_key("crates"),
            "it has both a legacy crates key and `crates`"
        );
        let path = value.as_str().context("legacy crates-dir isn't a string")?;
        let pattern = if path == "." {
            "*".to_owned()
        } else {
            format!("{path}/*")
        };
        root.insert(
            "crates".to_owned(),
            toml::Value::Array([pattern.into()].into()),
        );
        crate_base = (path != ".").then(|| path.to_owned());
    } else if !root.contains_key("crates") {
        // Before `crates` existed, the only root was the historical `rattle/*`.
        root.insert(
            "crates".to_owned(),
            toml::Value::Array(["rattle/*".to_owned().into()].into()),
        );
        crate_base = Some("rattle".to_owned());
    }
    if let Some(value) = root.remove("mir_url") {
        ensure!(
            !root.contains_key("mir-url"),
            "it has both mir_url and mir-url"
        );
        root.insert("mir-url".to_owned(), value);
    }
    // One from before that key has the folders of now, and nothing said that they are skipped.
    if !root.contains_key("skipped")
        && let Some(skipped) = now.get("skipped")
    {
        root.insert("skipped".to_owned(), skipped.clone());
    }
    if let Some(pattern) = crate_base
        && let Some(skipped) = root.get_mut("skipped").and_then(toml::Value::as_array_mut)
    {
        for item in skipped {
            if let Some(item_text) = item.as_str().map(str::to_owned)
                && !item_text.starts_with(&format!("{pattern}/"))
            {
                *item = format!("{pattern}/{item_text}").into();
            }
        }
    }
    // One from before other hosts proved has the pins of x86-64 Linux alone.
    if let Some(rattle) = root.get_mut("rattle").and_then(toml::Value::as_table_mut)
        && let Some(compiler) = rattle.remove("compiler")
    {
        let bundle = rattle.remove("stdlib").context("it pins no stdlib")?;
        let stdlib = bundle.get("sha256").context("its stdlib has no sha256")?;
        let own = toml::Table::from_iter([
            ("compiler".to_owned(), compiler),
            ("stdlib".to_owned(), stdlib.clone()),
        ]);
        let hosts = toml::Table::from_iter([(Host::X64Linux.as_str().to_owned(), own.into())]);
        rattle.insert("hosts".to_owned(), hosts.into());
    }
    // One from before a bundle's files had a pin has that of now, if it is the same bundle.
    let hosts = |it: &toml::Table| it.get("rattle")?.get("hosts")?.as_table().cloned();
    if let Some(theirs) = root
        .get_mut("rattle")
        .and_then(|it| it.get_mut("hosts"))
        .and_then(toml::Value::as_table_mut)
    {
        for (_, own) in hosts(&now).unwrap_or_default() {
            for it in theirs.iter_mut().filter_map(|it| it.1.as_table_mut()) {
                if it.get("stdlib") == own.get("stdlib")
                    && let Some(manifest) = own.get("manifest")
                {
                    it.entry("manifest").or_insert_with(|| manifest.clone());
                }
            }
        }
    }
    Ok(())
}

/// The files behind each program of one manifest, each hashed once.
pub struct Sources<'a> {
    repo: &'a Repo,
    /// What defines the standard library on every host.
    stdlib: Digest,
    files: BTreeSet<String>,
    /// The files that `snek` has itself or wrote in this run, by the names that a `sources.sha256` has for them.
    brought: BTreeMap<String, Cow<'static, [u8]>>,
    /// Each file by its nearest enclosing crate. The bundled printing tools are of none.
    owned: Option<BTreeMap<Option<String>, Vec<String>>>,
    hashes: BTreeMap<String, Digest>,
    /// What only the program of a crate has, by the crate's folder.
    of_programs: BTreeMap<String, BTreeSet<String>>,
}

impl Sources<'_> {
    /// The complete local closure is part of a crate's sources even when the
    /// first edge crosses into a pinned external repository. Bundled crates,
    /// including `record`, are local here and must follow the same rule.
    fn local_closure(manifest: &Manifest, folder: &str) -> Result<Vec<String>> {
        let declared = manifest.declared(folder).context("it has no snek.toml")?;
        let all = manifest
            .chain(folder)
            .with_context(|| format!("{folder} has no dependency closure"))?;
        Ok(all
            .into_iter()
            .filter(|it| declared.contains(it) || manifest.outside(it).is_none())
            .collect())
    }

    /// The hashes of all that the MIR and the answers of this folder's program come from, for its `sources.sha256`. Last come
    /// the files of other repositories, if `manifest` has them.
    pub fn of(&mut self, manifest: &Manifest, folder: &str) -> Result<String> {
        let folder = manifest.folder(folder).unwrap_or(folder);
        self.of_with(manifest, folder)
    }

    fn of_with(&mut self, manifest: &Manifest, folder: &str) -> Result<String> {
        let declared = manifest.declared(folder).context("it has no snek.toml")?;
        // A crate of another repository can use one that is ours or that `snek` brings.
        let chain = Self::local_closure(manifest, folder)?;
        let settings = settings(manifest, &declared, folder, self.stdlib);
        let mut text = format!("{settings}  snek.toml\n");
        let interpreting = is_run(manifest, folder).then_some(snek::plan::INTERPRET);
        for marker in [snek::plan::PRINT].into_iter().chain(interpreting) {
            let (name, digest) = marker.split_once('=').context("missing build digest")?;
            text.push_str(&format!("{digest}  {name}\n"));
        }
        for line in self.lines(manifest, &chain, folder)? {
            text.push_str(&line);
        }
        // Git's names for them start with a commit and a colon, as no path in rattle/ does.
        let all = manifest.chain(folder).unwrap_or_default();
        let outside = all.iter().filter_map(|it| manifest.outside(it));
        // The folder of a crate can have any name, so only the path in it says which files are for tests.
        let outside: BTreeMap<_, _> = outside
            .flat_map(|it| {
                let place = format!("{}/", it.from.place());
                let files = it.files.iter();
                files.filter(move |(file, _)| {
                    !is_for_tests(file.strip_prefix(&place).unwrap_or(file))
                })
            })
            .collect();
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
            let is_bundled = |folder: &str| {
                folder
                    .strip_prefix("rattle/")
                    .is_some_and(|name| bundle::CRATES.contains(&name))
            };
            for file in self.files.iter().chain(self.brought.keys()) {
                // Printing tools keep their bundled names even when crates_dir differs.
                if is_printing(file) {
                    let Some(tool) = file.strip_prefix("rattle/") else {
                        continue;
                    };
                    if !tool.split_once('/').is_some_and(|it| is_for_tests(it.1)) {
                        owned.entry(None).or_default().push(file.clone());
                    }
                    continue;
                }
                let Some(inside) = self.repo.inside(file) else {
                    continue;
                };
                let folders = Path::new(inside).ancestors().skip(1);
                let mut folders = folders.filter_map(Path::to_str);
                if let Some(owner) = folders.find(|it| manifest.has(it) || is_bundled(it)) {
                    owned
                        .entry(Some(owner.to_owned()))
                        .or_default()
                        .push(file.clone());
                }
            }
            owned
        });
        let answers = manifest.oracle(folder).and_then(|it| it.answers.as_deref());
        let is_source = |own: &str, file: &str| {
            let inside = self.repo.inside(file).unwrap_or(file);
            let part = inside
                .strip_prefix(own)
                .unwrap_or(inside)
                .trim_start_matches('/');
            if is_for_tests(part) {
                return false;
            }
            // A dependency contributes only what its library sees.
            if own != folder {
                let of_program = self.of_programs.get(own);
                return is_rattle_part(part) && !of_program.is_some_and(|it| it.contains(part));
            }
            is_rattle_part(part)
                || part == rattle_lower::stand_ins::AXIOMS
                || (answers == Some(part) && !is_below(part, "mir"))
        };
        // An edit of the interpreter's changes no file of a program that it never runs.
        let is_run = is_run(manifest, folder);
        let tools = owned.get(&None).into_iter().flatten();
        let tools = tools.filter(|it| is_run || !is_interpreting(it));
        let mut files: BTreeSet<_> = tools.cloned().collect();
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
            let own = file
                .strip_prefix(&folder)
                .filter(|it| is_rattle_part(it) && is_below(it, "src"));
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
    let Some(inside) = inside.strip_prefix("rattle/") else {
        return false;
    };
    let mut names = bundle::PRINTING.iter();
    names.any(|it| inside == *it || is_below(inside, it))
}

/// Whether this file in the repository of `snek` is of the program that runs the interpreter.
fn is_interpreting(file: &str) -> bool {
    let inside = file.strip_prefix("rattle/");
    inside.is_some_and(|it| is_below(it, bundle::INTERPRETING))
}

/// Whether the interpreter runs anything of this folder's program.
fn is_run(manifest: &Manifest, folder: &str) -> bool {
    manifest.wanted(folder).is_some_and(|it| it.is_run())
}

fn is_below(file: &str, folder: &str) -> bool {
    file.strip_prefix(folder)
        .is_some_and(|it| it.starts_with('/'))
}

/// What defines the standard library, by the `steps.py` that `snek` brings.
fn stdlib_digest() -> Result<Digest> {
    let digest = rattle_ir::stdlib::digest(bundle::text("rattle/steps.py")?);
    Ok(digest.map_err(|it| anyhow!(it))?.parse()?)
}

/// What the manifests say that decides a program's MIR and answers, and nothing of the rest.
fn settings(manifest: &Manifest, chain: &[String], folder: &str, stdlib: Digest) -> Digest {
    // Not the bundle of any host, which is in the keys of its steps. So each host writes the same, and a new bundle of the same
    // library makes no MIR stale.
    let mut parts = vec![manifest.root().rattle.commit.clone(), stdlib.to_string()];
    let module = |it: &str| {
        if it.starts_with("external/") {
            it.to_owned()
        } else {
            snek_manifest::normalize_name(it).unwrap_or_else(|_| it.to_owned())
        }
    };
    for it in chain {
        parts.push(module(it));
        if it == folder {
            parts.push(
                chain
                    .iter()
                    .map(|it| module(it))
                    .collect::<Vec<_>>()
                    .join(" "),
            );
        } else {
            parts.push(
                manifest
                    .library_declared(it)
                    .unwrap_or_default()
                    .iter()
                    .map(|it| module(it))
                    .collect::<Vec<_>>()
                    .join(" "),
            );
        }
        parts.extend(manifest.outside(it).map(|it| it.from.place()));
        // No crate can have either name. That of another repository is in the hash of its own `snek.toml`, which only a host that gets
        // that repository can read.
        if manifest.outside(it).is_none() && manifest.is_model_only(it) {
            parts.push("model-only".to_owned());
        }
    }
    for (of, module) in manifest.rs(folder).iter().flat_map(|it| &it.stand_ins) {
        parts.push(format!("stand-in {of}={module}"));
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
    visited: &mut BTreeSet<String>,
    found: &mut Vec<(String, Entry)>,
) -> Result<()> {
    if !visited.insert(name.to_owned()) {
        return Ok(());
    }
    let folder = repo.root.join(name);
    let file = folder.join("snek.toml");
    let is_crate = file.is_file();
    if is_crate {
        let text =
            fs::read_to_string(&file).with_context(|| format!("can't read {}", file.display()))?;
        let mut entry: Entry =
            toml::from_str(&text).map_err(|it| anyhow!("{}: {it}", file.display()))?;
        let written_by_ffi = text
            .lines()
            .any(|it| it.trim() == "# Written by `snek ffi`. Do not edit.");
        if written_by_ffi
            && entry.generated.is_none()
            && committed_ffi_source(repo, &folder)?.is_some()
        {
            bail!(
                "{} is written by `snek ffi` but has no `generated` declaration; add `generated = {{ from = \"...\", lang = \"...\" }}` and delete its committed `.rt`/`.antt` glue",
                repo.path(name)
            );
        }
        if repo.adapted.is_some() {
            for dep in entry.deps.iter_mut().chain(entry.program_deps.iter_mut()) {
                if dep.contains('/') {
                    *dep = snek_manifest::normalize_name(dep).map_err(|error| anyhow!(error))?;
                }
            }
        }
        // Leave the archived file in the format its own build scripts read.
        if repo.adapted.is_some()
            && let Some(rs) = &mut entry.rs
            && matches!(&rs.targets, Some(Targets::Workspace(it)) if it.is_empty())
        {
            rs.targets = Some(Targets::External);
        }
        // Or nobody could tell which of the two was proven.
        let part = PARTS.iter().find(|it| folder.join(it).exists());
        if let (Some(_), Some(part)) = (&entry.generated, part) {
            bail!(
                "delete {}/{part}: its snek.toml has `generated`, so `snek ffi` writes that to {GLUE}/{name}",
                repo.path(name)
            );
        }
        if entry.generated.is_some()
            && let Some(path) = committed_ffi_source(repo, &folder)?
        {
            bail!(
                "{} is generated glue but commits `{}`",
                repo.path(name),
                path.strip_prefix(folder).unwrap_or(&path).display()
            );
        }
        ensure!(
            entry.program_deps.is_empty() || folder.join("src/main.rt").is_file(),
            "{} has program-deps but no src/main.rt",
            repo.path(name)
        );
        found.push((name.to_owned(), entry));
    }
    // Without this, nobody would notice that a new crate is never proved.
    ensure!(
        is_crate || !folder.join("proofs").exists(),
        "{} has proofs and no snek.toml",
        repo.path(name)
    );
    let failed = || format!("can't read {}", folder.display());
    for entry in fs::read_dir(&folder).with_context(failed)? {
        let entry = entry.with_context(failed)?;
        // No crate is in a part of another, nor in what Cargo built there, which can have a copy of it. A link could lead anywhere.
        let ty = entry.file_type().with_context(failed)?;
        if !ty.is_dir() || ty.is_symlink() {
            continue;
        }
        let own = entry.file_name();
        let Some(own) = own.to_str().filter(|it| {
            !it.starts_with('.') && *it != "target" && !(is_crate && PARTS.contains(it))
        }) else {
            continue;
        };
        let inside = format!("{name}/{own}");
        let inside = inside.trim_start_matches('/');
        if !skipped
            .iter()
            .any(|skip| inside == skip || inside.starts_with(&format!("{skip}/")))
        {
            find(repo, skipped, inside, visited, found)?;
        }
    }
    Ok(())
}

/// A generated FFI crate has only its manifest, ABI axioms and MIR ledgers in Git.
/// Walk the whole crate so a new generated source cannot hide outside the usual parts.
fn committed_ffi_source(repo: &Repo, folder: &Path) -> Result<Option<PathBuf>> {
    for entry in fs::read_dir(folder).with_context(|| format!("can't read {}", folder.display()))? {
        let entry = entry.with_context(|| format!("can't read {}", folder.display()))?;
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            if path.join("snek.toml").is_file() || path.file_name().is_some_and(|it| it == "tests")
            {
                continue;
            }
            if let Some(found) = committed_ffi_source(repo, &path)? {
                return Ok(Some(found));
            }
        } else if kind.is_file()
            && matches!(
                path.extension().and_then(|it| it.to_str()),
                Some("rt" | "antt")
            )
        {
            let relative = path
                .strip_prefix(&repo.root)
                .with_context(|| format!("{} is outside the repository", path.display()))?;
            let tracked = crate::toolchain::git()
                .args(["ls-files", "--error-unmatch", "--"])
                .arg(relative)
                .current_dir(&repo.root)
                .output()
                .with_context(|| format!("can't check whether {} is committed", path.display()))?;
            if tracked.status.success() {
                return Ok(Some(path));
            }
            if tracked.status.code() != Some(1) {
                bail!(
                    "can't check whether {} is committed: {}",
                    path.display(),
                    String::from_utf8_lossy(&tracked.stderr).trim()
                );
            }
        }
    }
    Ok(None)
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
            files.insert(format!("ours{inside}"), store.add_bytes(bytes)?);
        }
        anyhow::Ok(files)
    };
    let mut hosted_helpers = BTreeMap::new();
    let mut stale_helpers = BTreeMap::new();
    let mut hosted_tooling = BTreeMap::new();
    let mut hosted_packages = BTreeMap::new();
    let mut attested = BTreeMap::new();
    // On x86-64 the pinned compiler builds helpers from source for both backends.
    if !crate::is_native() {
        let manifest = pins.stdlib.join("helpers.sha256");
        if let Ok(text) = fs::read_to_string(&manifest) {
            for line in text.lines().filter(|it| !it.trim().is_empty()) {
                let (expected, name) = line
                    .split_once(' ')
                    .with_context(|| format!("{manifest:?} has no separator in `{line}`"))?;
                let name = name.trim_start();
                let expected: Digest = expected.parse().with_context(|| {
                    format!("{manifest:?} has no SHA-256 source hash for `{name}`")
                })?;
                if !["mirtext", "interpret", "lines", "join", "hosted_mir"].contains(&name) {
                    bail!("{manifest:?} names unsupported helper `{name}`")
                }
                if attested.insert(name.to_owned(), expected).is_some() {
                    bail!("{manifest:?} names helper `{name}` more than once")
                }
            }
        }
        for name in ["mirtext", "interpret", "lines"] {
            let actual = helper_source_hash(name)?;
            let binary = pins.stdlib.join(name);
            let matches = attested
                .get(name)
                .is_some_and(|expected| *expected == actual);
            // A binary without a matching manifest entry is never trusted on a hosted host.
            // If the binary belongs to another architecture, use the source-attested package,
            // which the unified hosted builder can compile for this host.
            if matches && binary.is_file() {
                match ensure_host_arch(name, &binary) {
                    Ok(()) => {
                        hosted_helpers
                            .insert(name.to_owned(), store.add_bytes(&fs::read(&binary)?)?);
                        continue;
                    }
                    Err(error) if !pins.stdlib.join(format!("{name}.hosted.json")).is_file() => {
                        return Err(error);
                    }
                    Err(_) => {}
                }
            }
            if matches {
                let package = pins.stdlib.join(format!("{name}.hosted.json"));
                if package.is_file() {
                    hosted_packages.insert(name.to_owned(), store.add_bytes(&fs::read(package)?)?);
                    continue;
                }
                bail!(
                    "the attested {name} helper is missing from {}; install a matching helper bundle or rebuild it with the hosted mir2llvm builder",
                    pins.stdlib.display()
                );
            }
            stale_helpers.insert(name.to_owned(), actual);
        }
        // These are the pinned compiler's bootstrap tools. Editing a shared
        // mirtext source must not disable the packer needed to rebuild it.
        // The stdlib pin covers both tools and each step keys their exact bytes.
        for name in ["hosted_mir", "join"] {
            let path = pins.stdlib.join(name);
            if path.is_file() && attested.contains_key(name) {
                ensure_host_arch(name, &path)?;
                hosted_tooling.insert(name.to_owned(), store.add_bytes(&fs::read(path)?)?);
            }
        }
    }
    Ok(Tools {
        native_x64: crate::is_native(),
        harness: harness(pins, store)?,
        printing: ours(&bundle::PRINTING)?,
        joining: ours(&["corpus/join"])?,
        marking: ours(&["lines/src"])?,
        hosted_helpers,
        stale_helpers,
        hosted_tooling,
        hosted_packages,
    })
}

/// Check both the compiler and its tools before using a host-specific bundle.
pub(crate) fn ensure_host_arch(name: &str, path: &Path) -> Result<()> {
    let bytes = fs::read(path).with_context(|| format!("can't read {name} {}", path.display()))?;
    let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
    ensure!(
        matches_executable(&bytes, os, arch),
        "the {name} binary {} is not a supported {arch}-{os} executable; install a matching bundle",
        path.display()
    );
    Ok(())
}

/// The bundle contains single-architecture executables, never universal binaries.
fn matches_executable(bytes: &[u8], os: &str, arch: &str) -> bool {
    match (os, arch) {
        ("macos", "aarch64") => {
            // mach_header_64, CPU_TYPE_ARM64, MH_EXECUTE.
            bytes.len() >= 32
                && bytes.starts_with(&[0xcf, 0xfa, 0xed, 0xfe, 12, 0, 0, 1])
                && bytes.get(12..16) == Some(&2u32.to_le_bytes())
        }
        ("linux", "aarch64" | "x86_64") => {
            // ELF64, little endian, EM_AARCH64 or EM_X86_64.
            let machine = if arch == "aarch64" { 183u16 } else { 62u16 };
            bytes.len() >= 64
                && bytes.starts_with(b"\x7fELF\x02\x01")
                && bytes.get(18..20) == Some(&machine.to_le_bytes())
        }
        _ => false,
    }
}

/// Hashes helper source files by path and bytes, in sorted order.
fn helper_source_hash(name: &str) -> Result<Digest> {
    let mut files = Vec::new();
    let source = match name {
        "join" => "corpus/join/src",
        "hosted_mir" => "hosted/src",
        _ => return helper_source_hash_program(name, &mut files),
    };
    for (path, bytes) in bundle::ours(source) {
        files.push((path.to_owned(), bytes.to_vec()));
    }
    if name == "hosted_mir" {
        for path in [
            "hosted/make.py",
            "mirtext/src/json.rt",
            "mirtext/src/names.rt",
            "mirtext/src/print.rt",
        ] {
            let Some((path, bytes)) = bundle::ours(path).into_iter().next() else {
                bail!("snek has no bundled rattle/{path}")
            };
            files.push((path.to_owned(), bytes.to_vec()));
        }
        let Some((path, bytes)) = bundle::ours("steps.py").into_iter().next() else {
            bail!("snek has no bundled rattle/steps.py")
        };
        files.push((path.to_owned(), bytes.to_vec()));
    }
    if name == "join" {
        let Some((path, bytes)) = bundle::ours("steps.py").into_iter().next() else {
            bail!("snek has no bundled rattle/steps.py")
        };
        files.push((path.to_owned(), bytes.to_vec()));
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let listing = files
        .iter()
        .map(|(path, bytes)| format!("{}  {path}\n", Digest::of(bytes)))
        .collect::<String>();
    Ok(Digest::of(listing.as_bytes()))
}

fn helper_source_hash_program(name: &str, files: &mut Vec<(String, Vec<u8>)>) -> Result<Digest> {
    for (path, bytes) in bundle::ours(&format!("{name}/src")) {
        files.push((path.to_owned(), bytes.to_vec()));
    }
    if let Some(script) = match name {
        "interpret" => Some("interpret.sh"),
        "lines" => Some("lines/make.py"),
        _ => None,
    } {
        let Some((path, bytes)) = bundle::ours(script).into_iter().next() else {
            bail!("snek has no bundled rattle/{script}")
        };
        files.push((path.to_owned(), bytes.to_vec()));
    }
    // All three builds are driven by this script, so a change there invalidates the binary too.
    let Some((path, bytes)) = bundle::ours("steps.py").into_iter().next() else {
        bail!("snek has no bundled rattle/steps.py")
    };
    files.push((path.to_owned(), bytes.to_vec()));
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let listing = files
        .iter()
        .map(|(path, bytes)| format!("{}  {path}\n", Digest::of(bytes)))
        .collect::<String>();
    Ok(Digest::of(listing.as_bytes()))
}

#[cfg(test)]
fn helper_source_hash_at(checkout: &Path, name: &str) -> Result<Digest> {
    let root = checkout.join("rattle");
    let mut files = Vec::new();
    let source = match name {
        "join" => "corpus/join/src",
        "hosted_mir" => "hosted/src",
        _ => return helper_source_hash_program_at(checkout, name, &mut files),
    };
    walk(&root, source, &mut |path, whole| {
        let path = path.trim_start_matches('/');
        files.push((format!("rattle/{path}"), fs::read(whole)?));
        Ok(())
    })?;
    if name == "hosted_mir" {
        for path in [
            "hosted/make.py",
            "mirtext/src/json.rt",
            "mirtext/src/names.rt",
            "mirtext/src/print.rt",
        ] {
            let path = checkout.join("rattle").join(path);
            let relative = path
                .strip_prefix(&root)
                .context("helper source is outside rattle")?;
            files.push((
                format!("rattle/{}", relative.display()).replace('\\', "/"),
                fs::read(path)?,
            ));
        }
        files.push((
            "rattle/steps.py".to_owned(),
            fs::read(root.join("steps.py"))?,
        ));
    }
    if name == "join" {
        files.push((
            "rattle/steps.py".to_owned(),
            fs::read(root.join("steps.py"))?,
        ));
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let listing = files
        .iter()
        .map(|(path, bytes)| format!("{}  {path}\n", Digest::of(bytes)))
        .collect::<String>();
    Ok(Digest::of(listing.as_bytes()))
}

#[cfg(test)]
fn helper_source_hash_program_at(
    checkout: &Path,
    name: &str,
    files: &mut Vec<(String, Vec<u8>)>,
) -> Result<Digest> {
    let root = checkout.join("rattle");
    walk(&root, &format!("{name}/src"), &mut |path, whole| {
        let path = path.trim_start_matches('/');
        files.push((format!("rattle/{path}"), fs::read(whole)?));
        Ok(())
    })?;
    if let Some(script) = match name {
        "interpret" => Some("interpret.sh"),
        "lines" => Some("lines/make.py"),
        _ => None,
    } {
        let path = checkout.join("rattle").join(script);
        files.push((format!("rattle/{script}"), fs::read(path)?));
    }
    let steps = checkout.join("rattle/steps.py");
    files.push(("rattle/steps.py".to_owned(), fs::read(steps)?));
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let listing = files
        .iter()
        .map(|(path, bytes)| format!("{}  {path}\n", Digest::of(bytes)))
        .collect::<String>();
    Ok(Digest::of(listing.as_bytes()))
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
            if name != "__pycache__" {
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
