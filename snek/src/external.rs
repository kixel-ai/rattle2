//! The crates of other repositories, at the commits that the root's `snek.toml` pins, and all that those use.
//!
//! `~/.cache/snek/git/COMMIT` has all files of a commit for all checkouts of this host, and nothing writes there once it has that
//! name. Each file is checked against the hash that the commit has for it whenever it is read, so an edited one is refused.
//!
//! Only what proves or prints a program needs them. What only builds from MIR that Git has the hash of never gets them.

use crate::bundle;
use crate::repo::{Reader, crate_of, output};
use crate::store::{Store, set_mode};
use crate::upstream::{Blobs, git, listed};
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use sha1::{Digest as _, Sha1};
use snek::Digest;
use snek::manifest::CheckExternal as _;
use snek::manifest::{
    self, CratePattern, External, Manifest, Outside, module_name, outside_folder,
};
use snek::plan::Crate;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[cfg(test)]
mod test;

/// What we need of another repository's root `snek.toml`. It may be for another version of `snek`, so the rest can be anything.
#[derive(Deserialize)]
struct Root {
    #[serde(default)]
    external: BTreeMap<String, External>,
    /// The folder with its crates.
    #[serde(rename = "crates-dir")]
    crates_dir: Option<String>,
    /// What that was called. Nobody can edit a commit, and reading on without it would look in the wrong folder.
    #[serde(rename = "crates_dir")]
    old_crates_dir: Option<String>,
    #[serde(default)]
    crates: Option<Vec<String>>,
    #[serde(default)]
    skipped: Vec<String>,
}

/// The same of a crate's.
#[derive(Deserialize)]
struct Entry {
    #[serde(default)]
    deps: Vec<String>,
    #[serde(default, rename = "model-only")]
    model_only: bool,
}

/// A commit of another repository.
struct Tree {
    rev: String,
    folder: PathBuf,
    /// The hash that Git has for each file.
    blobs: Blobs,
}

pub(crate) fn commit_key(rev: &str) -> Digest {
    Digest::of_parts([b"external git".as_slice(), rev.as_bytes()])
}

impl Tree {
    /// Gets the commit if this host lacks it. `config` is more of Git's configuration.
    fn open(store: &Store, from: &External, config: &[String]) -> Result<Self> {
        store.uses("git", &from.rev, commit_key(&from.rev))?;
        let folder = store.cache_root().join("git").join(&from.rev);
        let lock = crate::store::open_lock(folder.with_extension("lock"))?;
        lock.lock()?;
        if !folder.exists() {
            fetch(&folder, from, config)
                .with_context(|| format!("can't get {} of {}", from.rev, from.git))?;
        }
        // Also finish a checkout interrupted between rename and chmod.
        set_mode(&folder, 0o555)?;
        drop(lock);
        Tree::at(folder, from)
    }

    /// The same for what never fetches, such as a lookup. Without the commit, it writes nothing to the cache.
    fn cached(cache: &Path, lease: &mut Option<Store>, from: &External) -> Result<Self> {
        let folder = cache.join("git").join(&from.rev);
        let is_here = || {
            ensure!(
                folder.exists(),
                "{} isn't on this host; run `snek fetch --sources`",
                from.place()
            );
            Ok(())
        };
        is_here()?;
        leased(lease, cache)?.uses("git", &from.rev, commit_key(&from.rev))?;
        // It may have been collected just before that pinned it.
        is_here()?;
        Tree::at(folder, from)
    }

    fn at(folder: PathBuf, from: &External) -> Result<Self> {
        let blobs = output(
            git(&folder)
                .env("GIT_NO_LAZY_FETCH", "1")
                .env("GIT_ALLOW_PROTOCOL", "")
                .args(["ls-tree", "-r", "-z", &from.rev]),
        );
        let blobs = blobs.with_context(|| damaged(&folder))?;
        Ok(Tree {
            rev: from.rev.clone(),
            blobs: listed(&blobs)?,
            folder,
        })
    }

    /// What the commit has in this file.
    fn read(&self, path: &str) -> Result<Vec<u8>> {
        let blob = self.blobs.get(path);
        let blob = blob.with_context(|| format!("the commit {} has no {path}", self.rev))?;
        let whole = self.folder.join(path);
        let kind = fs::symlink_metadata(&whole).with_context(|| damaged(&self.folder))?;
        ensure!(kind.is_file(), "{} is no file", whole.display());
        let bytes = fs::read(&whole).with_context(|| damaged(&self.folder))?;
        ensure!(
            blob_of(&bytes) == *blob,
            "{path} isn't what that commit has: {}",
            damaged(&self.folder)
        );
        Ok(bytes)
    }

    fn toml<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let text = String::from_utf8(self.read(path)?);
        let text = text.with_context(|| format!("{}:{path} isn't UTF-8", self.rev))?;
        toml::from_str(&text).map_err(|it| anyhow!("{}:{path}: {it}", self.rev))
    }

    /// The files of the crate in this folder that Rattle sees, by their paths in it.
    fn files(&self, folder: &str) -> Result<BTreeMap<String, Vec<u8>>> {
        let mut found = BTreeMap::new();
        for path in self.blobs.keys() {
            let inside = path
                .strip_prefix(folder)
                .and_then(|it| it.strip_prefix('/'));
            let Some(inside) = inside.filter(|it| snek_manifest::is_rattle_part(it)) else {
                continue;
            };
            // It would be more than a line of `sources.sha256`.
            ensure!(
                !path.contains('\n'),
                "{path:?} of {} can't be listed",
                self.rev
            );
            found.insert(inside.to_owned(), self.read(path)?);
        }
        Ok(found)
    }
}

fn damaged(folder: &Path) -> String {
    let folder = folder.display();
    format!(
        "{folder} was changed since it was fetched; `chmod -R u+w {folder} && rm -r {folder}` has the next run fetch it again"
    )
}

/// The name that Git has for a file with these bytes.
fn blob_of(bytes: &[u8]) -> String {
    let mut hasher = Sha1::new();
    hasher.update(format!("blob {}\0", bytes.len()));
    hasher.update(bytes);
    let hash = hasher.finalize();
    hash.iter().map(|it| format!("{it:02x}")).collect()
}

/// Gets all files of the commit into this folder, which is there whole or not at all.
fn fetch(folder: &Path, from: &External, config: &[String]) -> Result<()> {
    let new = folder.with_extension("part");
    if new.exists() {
        // A run that was killed left it.
        set_modes(&new, true)?;
        fs::remove_dir_all(&new)?;
    }
    fs::create_dir(&new)?;
    let run = |words: &[&str]| {
        let mut git = git(&new);
        // It fails where it would ask for a password, and runs nothing of the user's or the repository's.
        git.env("GIT_TERMINAL_PROMPT", "0");
        git.args(["-c", "core.hooksPath=/dev/null", "-c", "gc.auto=0"]);
        git.args(["-c", "maintenance.auto=false"]);
        for it in config {
            git.args(["-c", it]);
        }
        output(git.args(words))
    };
    run(&["init", "-q", "--template="])?;
    // The files are the commit's bytes, whatever its own attributes or the user's configuration say.
    fs::create_dir_all(new.join(".git/info"))?;
    let attributes = "* -text -ident -filter -working-tree-encoding\n";
    fs::write(new.join(".git/info/attributes"), attributes)?;
    run(&[
        "fetch",
        "-q",
        "--depth=1",
        "--no-tags",
        "--",
        &from.git,
        &from.rev,
    ])?;
    run(&["checkout", "-q", "--detach", "FETCH_HEAD"])?;
    let head = run(&["rev-parse", "HEAD"])?;
    ensure!(head.trim() == from.rev, "Git gave {} instead", head.trim());
    // Darwin needs write access to the root until it is in place.
    set_children(&new, false)?;
    fs::rename(&new, folder)?;
    Ok(())
}

/// Lets nobody write to anything in a folder, or lets its owner again.
fn set_modes(folder: &Path, is_writable: bool) -> Result<()> {
    if is_writable {
        set_mode(folder, 0o755)?;
    }
    set_children(folder, is_writable)?;
    set_mode(folder, if is_writable { 0o755 } else { 0o555 })?;
    Ok(())
}

fn set_children(folder: &Path, is_writable: bool) -> Result<()> {
    let file = if is_writable { 0o644 } else { 0o444 };
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            set_modes(&entry.path(), is_writable)?;
        } else if kind.is_file() {
            set_mode(&entry.path(), file)?;
        }
    }
    Ok(())
}

/// Where the crates of other repositories are on this host, by what stands for their folders in rattle/.
#[derive(Default)]
pub struct Externals {
    lease: Option<Store>,
    trees: BTreeMap<String, Tree>,
    crates: BTreeMap<String, (PathBuf, External)>,
}

impl Externals {
    /// The folder of the crate that this stands for.
    pub fn place(&self, folder: &str) -> Option<&Path> {
        self.crates.get(folder).map(|it| it.0.as_path())
    }

    /// What stands for the crate in this folder.
    pub fn at(&self, place: &Path) -> Option<&str> {
        let found = self.crates.iter().find(|it| it.1.0 == place);
        found.map(|it| it.0.as_str())
    }

    /// Reads the crate that this stands for, as `Repo::read` does one of ours. Its bytes are checked against its commit for
    /// a look too.
    pub fn read(&self, folder: &str, reader: Reader<'_>) -> Result<Crate> {
        let (mut files, mut sources) = (BTreeMap::new(), BTreeMap::new());
        for (path, bytes) in self.files(folder)? {
            files.insert(path.clone(), reader.add(&bytes)?);
            if path.starts_with("src/") {
                sources.insert(path, bytes);
            }
        }
        Ok(crate_of(folder, files, &sources))
    }

    /// What Rattle sees of the crate that this stands for, by the paths in its folder, checked against its commit.
    pub fn files(&self, folder: &str) -> Result<BTreeMap<String, Vec<u8>>> {
        let (_, from) = self.crates.get(folder).context("it was resolved")?;
        let tree = self.trees.get(&from.rev).context("it was fetched")?;
        tree.files(&from.path)
    }
}

/// Fetch the external crates that local libraries and programs use, including transitive dependencies.
pub fn resolve(
    manifest: Manifest,
    cache: &Path,
    config: &[String],
) -> Result<(Manifest, Externals)> {
    resolve_with(
        manifest,
        None,
        |_| false,
        |lease, from| Tree::open(leased(lease, cache)?, from, config),
    )
}

/// The same for what these crates use, whose folders these are, and without fetching: a commit that this host lacks is an
/// error. The manifest keeps no other crate, as nothing was read of what those use.
pub fn resolve_cached(
    manifest: Manifest,
    cache: &Path,
    roots: &[String],
) -> Result<(Manifest, Externals)> {
    resolve_with(
        manifest,
        Some(roots),
        |_| false,
        |lease, from| Tree::cached(cache, lease, from),
    )
}

/// Follow cached downstream dependencies up to the pins a caller audit
/// will replace. The replaced pins need no local checkout of their own.
pub(crate) fn downstream(
    manifest: Manifest,
    cache: &Path,
    replaces: impl Fn(&External) -> bool,
) -> Result<(Manifest, Externals)> {
    resolve_with(manifest, None, replaces, |lease, from| {
        Tree::cached(cache, lease, from)
    })
}

/// The store that pins what this run reads, opened when it is first needed.
fn leased<'a>(lease: &'a mut Option<Store>, cache: &Path) -> Result<&'a Store> {
    if lease.is_none() {
        *lease = Some(Store::open(cache, std::time::SystemTime::now())?);
    }
    lease.as_ref().context("it was just opened")
}

fn resolve_with(
    manifest: Manifest,
    roots: Option<&[String]>,
    replaces: impl Fn(&External) -> bool,
    open: impl Fn(&mut Option<Store>, &External) -> Result<Tree>,
) -> Result<(Manifest, Externals)> {
    let (mut all, mut found) = (Externals::default(), BTreeMap::<String, Outside>::new());
    if manifest.is_resolved() {
        return Ok((manifest, all));
    }
    // The runner bootstrap shares the root manifest but needs only the pins its crates use.
    let mut wanted = Vec::new();
    let users = match roots {
        None => manifest.crates().map(str::to_owned).collect(),
        Some(roots) => {
            let mut users = BTreeSet::new();
            for root in roots {
                let chain = manifest.declared(root);
                users.extend(chain.with_context(|| format!("there is no crate {root}"))?);
            }
            users
        }
    };
    for (folder, entry) in manifest.entries().filter(|it| users.contains(it.0)) {
        // Only a root's own program uses these.
        let is_root = roots.is_none_or(|it| it.contains(folder));
        let of_program = entry.program_deps.iter().filter(|_| is_root);
        for dep in entry.deps.iter().chain(of_program) {
            if let Some(pin) = manifest.outside(dep) {
                wanted.push((module_name(dep), pin.from.clone()));
            }
        }
    }
    while let Some((name, from)) = wanted.pop() {
        from.check(&name)?;
        if let Some(before) = found.get(&name) {
            let places = [before.from.place(), from.place()];
            ensure!(
                places[0] == places[1],
                "{} and {} are both `{name}`, and all that use it have to pin the same",
                places[0],
                places[1]
            );
            continue;
        }
        if replaces(&from) {
            found.insert(
                name,
                Outside {
                    from,
                    deps: Vec::new(),
                    is_model_only: false,
                    files: BTreeMap::new(),
                },
            );
            continue;
        }
        if !all.trees.contains_key(&from.rev) {
            let tree = open(&mut all.lease, &from)?;
            all.trees.insert(from.rev.clone(), tree);
        }
        let tree = all.trees.get(&from.rev).context("it was just opened")?;
        let failed = || format!("can't read [external.{name}] of {}", from.git);
        let (it, deps) = outside(tree, &from).with_context(failed)?;
        // Check transitive pins against the root too, even when the local crates
        // only use them indirectly. The root can also provide a shared record.
        wanted.extend(it.deps.iter().filter_map(|dep| {
            let pin = manifest.root().external.get(dep)?;
            Some((dep.clone(), pin.clone()))
        }));
        wanted.extend(deps);
        let place = tree.folder.join(&from.path);
        all.crates.insert(outside_folder(&name), (place, from));
        found.insert(name, it);
    }
    let brought = brought(&manifest, &found)?;
    Ok((manifest.resolve(found, brought, roots)?, all))
}

/// The crates that some of these use, and that neither their repositories nor ours have, but `snek`.
fn brought(
    manifest: &Manifest,
    found: &BTreeMap<String, Outside>,
) -> Result<Vec<(String, manifest::Entry)>> {
    let mut entries: Vec<_> = manifest
        .entries()
        .map(|(folder, it)| (folder.clone(), it.clone()))
        .collect();
    let before = entries.len();
    for (name, it) in found {
        let deps = it.deps.iter().filter(|it| !found.contains_key(*it));
        let entry = manifest::Entry {
            deps: deps.cloned().collect(),
            ..manifest::Entry::default()
        };
        entries.push((outside_folder(name), entry));
    }
    bundle::complete(manifest.root(), &mut entries)?;
    let new = entries.into_iter().skip(before);
    Ok(new.filter(|it| it.1.is_brought).collect())
}

/// What the commit has of a crate, and where the crates are that it uses, but for those that only `snek` has.
fn outside(tree: &Tree, from: &External) -> Result<(Outside, Vec<(String, External)>)> {
    let own = format!("{}/snek.toml", from.path);
    let (entry, root): (Entry, Root) = (tree.toml(&own)?, tree.toml("snek.toml")?);
    let legacy_dir = match (root.crates_dir, root.old_crates_dir) {
        (Some(_), Some(_)) => bail!(
            "{}:snek.toml has both `crates-dir` and `crates_dir`",
            from.rev
        ),
        (new, old) => new.or(old),
    };
    let legacy_base = legacy_dir
        .clone()
        .or_else(|| root.crates.is_none().then(manifest::crates_dir));
    let patterns: Vec<_> = root
        .crates
        .unwrap_or_else(|| {
            let directory = legacy_base.clone().unwrap_or_else(manifest::crates_dir);
            vec![if directory == "." {
                "*".to_owned()
            } else {
                format!("{directory}/*")
            }]
        })
        .into_iter()
        .map(|it| CratePattern::parse(&it).map_err(|error| anyhow!(error)))
        .collect::<Result<_>>()?;
    let skipped: Vec<_> = root
        .skipped
        .iter()
        .map(|skip| {
            if let Some(base) = legacy_base.as_deref().filter(|it| *it != ".")
                && !skip.starts_with(&format!("{base}/"))
            {
                format!("{base}/{skip}")
            } else {
                skip.clone()
            }
        })
        .collect();
    let mut discovered = BTreeMap::new();
    for path in tree
        .blobs
        .keys()
        .filter(|it| it.ends_with("/snek.toml") && *it != "snek.toml")
    {
        let folder = path.trim_end_matches("/snek.toml");
        let matched = patterns.iter().any(|pattern| {
            let mut candidate = Some(folder);
            while let Some(path) = candidate {
                if pattern.matches(path) {
                    return true;
                }
                candidate = path.rsplit_once('/').map(|(parent, _)| parent);
            }
            false
        });
        if matched
            && !skipped
                .iter()
                .any(|skip| folder == skip || folder.starts_with(&format!("{skip}/")))
        {
            let name = manifest::normalize_name(folder).map_err(|error| anyhow!(error))?;
            ensure!(
                discovered.insert(name.clone(), folder.to_owned()).is_none(),
                "{} has two crates named `{name}`",
                from.rev
            );
        }
    }
    let (mut deps, mut names) = (Vec::new(), Vec::new());
    for dep in &entry.deps {
        names.push(module_name(dep));
        let module = manifest::normalize_name(dep).map_err(|error| anyhow!(error))?;
        let path = discovered
            .get(&module)
            .cloned()
            .or_else(|| {
                let old = format!("{}/{}", legacy_base.clone().unwrap_or_default(), dep);
                tree.blobs
                    .contains_key(&format!("{old}/snek.toml"))
                    .then_some(old)
            })
            .unwrap_or_else(|| format!("rattle/{dep}"));
        let beside = External {
            path,
            ..from.clone()
        };
        let is_beside = tree
            .blobs
            .contains_key(&format!("{}/snek.toml", beside.path));
        let place = match root.external.get(dep) {
            Some(it) => {
                ensure!(
                    !is_beside,
                    "`{dep}` is both {} and in its [external]",
                    beside.place()
                );
                it.clone()
            }
            None if !is_beside && bundle::CRATES.contains(&dep.as_str()) => continue,
            None => {
                ensure!(
                    is_beside,
                    "it uses `{dep}`, and {}/snek.toml isn't there",
                    beside.place()
                );
                beside
            }
        };
        deps.push((module_name(dep), place));
    }
    let mut files = BTreeMap::new();
    for path in [own.as_str(), "snek.toml"] {
        files.insert(
            format!("{}:{path}", from.rev),
            Digest::of(&tree.read(path)?),
        );
    }
    for (path, bytes) in tree.files(&from.path)? {
        files.insert(format!("{}/{path}", from.place()), Digest::of(&bytes));
    }
    let it = Outside {
        from: from.clone(),
        deps: names,
        is_model_only: entry.model_only,
        files,
    };
    Ok((it, deps))
}

/// Whether a line of a `sources.sha256` is of a file of another repository.
pub fn is_outside(line: &str) -> bool {
    let commit = line.split_once("  ").and_then(|it| it.1.split_once(':'));
    commit.is_some_and(|(it, _)| it.len() == 40 && it.bytes().all(|it| it.is_ascii_hexdigit()))
}
