//! The workspace as `cargo metadata` reports it, and its optional `snek.toml [release]`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use semver::{Version, VersionReq};
use serde::Deserialize;

use crate::index::{self, Entry, Index};
use crate::solve::Level;

/// `path` resolved, without the `\\?\` prefix Windows adds, since Git and Cargo report and match
/// `C:\` paths: `cargo package` given a `\\?\` manifest finds none of its files in Git. A path
/// past `MAX_PATH` keeps it, since only the prefix reaches it without long-path support.
pub fn canonicalize(path: impl AsRef<Path>) -> std::io::Result<PathBuf> {
    let path = std::fs::canonicalize(path)?;
    #[cfg(windows)]
    if let Some(std::path::Component::Prefix(prefix)) = path.components().next()
        && let std::path::Prefix::VerbatimDisk(_) = prefix.kind()
        && let Some(rest) = path.to_str().and_then(|p| p.strip_prefix(r"\\?\"))
        && rest.encode_utf16().count() < 260
    {
        return Ok(PathBuf::from(rest));
    }
    Ok(path)
}

/// `path` below `base`, like [`Path::strip_prefix`] but reading `\\?\C:\` and `C:\` as one
/// drive, since [`canonicalize`] keeps the verbatim prefix only on a path past `MAX_PATH`, so a
/// root under the limit may hold a member over it.
pub fn strip_prefix<'a>(path: &'a Path, base: &Path) -> Option<&'a Path> {
    let mut rest = path.components();
    for want in base.components() {
        let have = rest.next()?;
        if !same(have, want) {
            return None;
        }
    }
    Some(rest.as_path())
}

fn same(a: std::path::Component, b: std::path::Component) -> bool {
    #[cfg(windows)]
    if let (std::path::Component::Prefix(a), std::path::Component::Prefix(b)) = (a, b) {
        use std::path::Prefix::{Disk, VerbatimDisk};
        let drive = |p: std::path::Prefix| match p {
            Disk(d) | VerbatimDisk(d) => Some(d.to_ascii_uppercase()),
            _ => None,
        };
        if let (Some(x), Some(y)) = (drive(a.kind()), drive(b.kind())) {
            return x == y;
        }
    }
    a == b
}

/// A workspace member.
#[derive(Debug)]
pub struct Crate {
    pub name: String,
    pub version: Version,
    /// Whether this member takes its version from `[workspace.package]`.
    pub inherits_version: bool,
    /// The directory holding its manifest.
    pub dir: PathBuf,
    pub crates_io: bool,
    /// Ships a `bin`, `cdylib`, or `staticlib`.
    pub artifact: bool,
    pub deps: Vec<Dep>,
    pub features: BTreeMap<String, Vec<String>>,
    pub edition: String,
    pub rust_version: Option<String>,
    pub links: Option<String>,
    /// The library, binaries, and build script it ships, not its tests, benches, or examples.
    pub targets: BTreeSet<Target>,
}

/// A shipped build target, with its source relative to the crate.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Target {
    pub name: String,
    pub kind: Vec<String>,
    pub crate_types: Vec<String>,
    pub src_path: String,
    pub edition: String,
    pub required_features: Vec<String>,
}

/// A dependency as Cargo resolves it from a manifest.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Dep {
    /// The package name, not the key it is renamed to.
    pub package: String,
    pub rename: Option<String>,
    pub req: String,
    /// `normal`, `build`, or `dev`.
    pub kind: String,
    pub optional: bool,
    pub default_features: bool,
    pub features: Vec<String>,
    pub target: Option<String>,
    /// Whether it names another crate by path.
    pub path: bool,
    /// Cargo metadata spells both an omitted version and an explicit wildcard as `*`.
    pub versioned: bool,
}

/// A packaged dependency on a publishable workspace member.
pub struct PathDependency {
    pub package: String,
    /// The key the dependent renames it to.
    pub rename: Option<String>,
    pub req: VersionReq,
    pub features: Vec<String>,
}

/// How an error names it: its key and package, requirement, and requested features.
impl std::fmt::Display for PathDependency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(key) = &self.rename {
            write!(f, "{key} ({}) ", self.package)?;
        } else {
            write!(f, "{} ", self.package)?;
        }
        write!(f, "{}", self.req)?;
        if !self.features.is_empty() {
            write!(f, " with features {}", self.features.join(", "))?;
        }
        Ok(())
    }
}

pub use snek_manifest::{Ceiling, Release as Config};
impl From<Ceiling> for Level {
    fn from(ceiling: Ceiling) -> Self {
        match ceiling {
            Ceiling::Fix => Self::Fix,
            Ceiling::Additive => Self::Additive,
            Ceiling::Breaking => Self::Breaking,
        }
    }
}
/// Say that a plan used this file of the cache, as `snek cache prune` deletes what was used longest ago first.
/// False if there is no such file, which that may have deleted just now.
pub fn used(path: &Path) -> Result<bool> {
    let touched = std::fs::File::options()
        .append(true)
        .open(path)
        .and_then(|file| file.set_modified(std::time::SystemTime::now()));
    match touched {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        touched => touched
            .map(|()| true)
            .with_context(|| format!("touching {}", path.display())),
    }
}

/// The release folder of the cache that all checkouts share, which `snek cache prune` bounds.
pub fn release_cache() -> Result<PathBuf> {
    let root = std::env::var_os("XDG_CACHE_HOME")
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|p| p.join(".cache")))
        .context("neither HOME nor XDG_CACHE_HOME is set")?;
    Ok(root.join("snek/release"))
}

#[derive(Debug)]
pub struct Workspace {
    pub root: PathBuf,
    /// Cargo's target directory, where a plan documents both sides of each API. Downloads are in [`release_cache`].
    pub target_dir: PathBuf,
    pub crates: Vec<Crate>,
    pub config: Config,
}

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
    workspace_root: PathBuf,
    target_directory: PathBuf,
    metadata: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    version: Version,
    manifest_path: PathBuf,
    publish: Option<Vec<String>>,
    targets: Vec<MetaTarget>,
    dependencies: Vec<MetaDep>,
    features: BTreeMap<String, Vec<String>>,
    edition: String,
    rust_version: Option<String>,
    links: Option<String>,
}

#[derive(Deserialize)]
struct MetaTarget {
    name: String,
    kind: Vec<String>,
    crate_types: Vec<String>,
    src_path: PathBuf,
    edition: String,
    #[serde(default, rename = "required-features")]
    required_features: Vec<String>,
}

/// Run `cargo metadata --no-deps` with `args` from `dir`, and read every package it lists.
///
/// `dir` picks the `.cargo/config.toml` and rustup toolchain override that apply, so it is the
/// workspace's own directory even when the manifest lives elsewhere.
pub fn metadata(
    dir: &Path,
    args: &[&std::ffi::OsStr],
) -> Result<(Vec<Crate>, PathBuf, PathBuf, Option<serde_json::Value>)> {
    let output = crate::toolchain::cargo(dir)?
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .args(args)
        .output()
        .context("running cargo metadata")?;
    ensure!(
        output.status.success(),
        "cargo metadata failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let meta: Metadata =
        serde_json::from_slice(&output.stdout).context("parsing cargo metadata")?;
    Ok((
        crates(meta.packages),
        meta.workspace_root,
        meta.target_directory,
        meta.metadata,
    ))
}

fn crates(packages: Vec<Package>) -> Vec<Crate> {
    let mut crates: Vec<Crate> = packages
        .into_iter()
        .map(|p| {
            let dir = p
                .manifest_path
                .parent()
                .unwrap_or(&p.manifest_path)
                .to_path_buf();
            let artifact = p
                .targets
                .iter()
                .flat_map(|t| &t.kind)
                .any(|k| matches!(k.as_str(), "bin" | "cdylib" | "staticlib"));
            let targets = p
                .targets
                .into_iter()
                .filter(|t| {
                    !t.kind
                        .iter()
                        .any(|k| matches!(k.as_str(), "test" | "bench" | "example"))
                })
                .map(|t| Target {
                    src_path: t.src_path.strip_prefix(&dir).map_or_else(
                        |_| t.src_path.display().to_string(),
                        |p| p.display().to_string(),
                    ),
                    name: t.name,
                    kind: t.kind,
                    crate_types: t.crate_types,
                    edition: t.edition,
                    required_features: t.required_features,
                })
                .collect();
            Crate {
                name: p.name,
                version: p.version,
                // Cargo metadata flattens inheritance. Workspace::load reads the manifests.
                inherits_version: false,
                dir,
                // `publish = false` lists no registry; any list without crates.io skips it too.
                crates_io: p.publish.is_none_or(|r| r.iter().any(|r| r == "crates-io")),
                artifact,
                deps: p
                    .dependencies
                    .into_iter()
                    .map(|d| Dep {
                        versioned: d.req != "*",
                        package: d.name,
                        rename: d.rename,
                        req: d.req,
                        kind: d.kind.unwrap_or_else(|| "normal".into()),
                        optional: d.optional,
                        default_features: d.uses_default_features,
                        features: d.features,
                        target: d.target,
                        path: d.path.is_some(),
                    })
                    .collect(),
                features: p.features,
                edition: p.edition,
                rust_version: p.rust_version,
                links: p.links,
                targets,
            }
        })
        .collect();
    crates.sort_by(|a, b| a.name.cmp(&b.name));
    crates
}

#[derive(Deserialize)]
struct MetaDep {
    name: String,
    rename: Option<String>,
    req: String,
    kind: Option<String>,
    optional: bool,
    uses_default_features: bool,
    features: Vec<String>,
    target: Option<String>,
    path: Option<PathBuf>,
}

/// The `[release]` of the root `snek.toml` of the repository that holds the workspace at `root`, or the default without one.
fn config(root: &Path, crates: &[Crate]) -> Result<Config> {
    let mut found: Option<(PathBuf, snek_manifest::Root)> = None;
    for folder in root.ancestors() {
        let path = folder.join("snek.toml");
        // A crate's own has neither key.
        if let Some(table) = manifest(&path)?
            && (table.repository.is_some() || table.release.is_some())
        {
            if let Some((below, _)) = &found {
                bail!("{}", misplaced(below, &path));
            }
            let is_named = table.repository.is_some();
            found = Some((path, table));
            if is_named {
                break;
            }
        }
        // Another repository may hold this one.
        if folder.join(".git").exists() {
            break;
        }
    }
    let file = found
        .as_ref()
        .map_or_else(|| root.join("snek.toml"), |(path, _)| path.clone());
    for path in crates.iter().map(|c| c.dir.join("snek.toml")) {
        if path != file && manifest(&path)?.is_some_and(|it| it.release.is_some()) {
            bail!("{}", misplaced(&path, &file));
        }
    }
    let Some((_, root)) = found else {
        return Ok(Config::default());
    };
    let mut config = root.release.unwrap_or_default();
    config.repository = root.repository;
    Ok(config)
}

fn misplaced(path: &Path, root: &Path) -> String {
    format!(
        "{} has a [release], which only the repository's root {} may have",
        path.display(),
        root.display()
    )
}

/// The `snek.toml` at `path`, if there is one.
fn manifest(path: &Path) -> Result<Option<snek_manifest::Root>> {
    let text = match std::fs::read_to_string(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        text => text.with_context(|| format!("reading {}", path.display()))?,
    };
    snek_manifest::repository(&text).with_context(|| format!("parsing {}", path.display()))
}

fn cargo_manifest(dir: &Path) -> Result<toml::Table> {
    let path = dir.join("Cargo.toml");
    std::fs::read_to_string(&path)
        .with_context(|| format!("reading {}", path.display()))?
        .parse()
        .with_context(|| format!("parsing {}", path.display()))
}

/// Only an omitted dev-dependency version is stripped. Look up ambiguous wildcards
/// at their original target and alias, following workspace inheritance as Cargo does.
fn explicit_version(doc: &toml::Table, root: &toml::Table, dep: &Dep) -> Result<bool> {
    let key = dep.rename.as_deref().unwrap_or(&dep.package);
    let table = match dep.kind.as_str() {
        "dev" => "dev-dependencies",
        "build" => "build-dependencies",
        _ => "dependencies",
    };
    let scope = match &dep.target {
        None => doc,
        Some(target) => doc
            .get("target")
            .and_then(toml::Value::as_table)
            .and_then(|t| {
                t.iter()
                    .find(|(name, _)| crate::detect::cfg(name) == crate::detect::cfg(target))
            })
            .and_then(|(_, value)| value.as_table())
            .with_context(|| format!("no target table for {target}"))?,
    };
    let mut declaration = scope
        .get(table)
        .or_else(|| scope.get(&table.replace('-', "_")))
        .and_then(|t| t.get(key))
        .with_context(|| format!("no {key} in [{table}]"))?;
    if declaration.get("workspace").and_then(toml::Value::as_bool) == Some(true) {
        declaration = root
            .get("workspace")
            .and_then(|w| w.get("dependencies"))
            .and_then(|deps| deps.get(key))
            .with_context(|| format!("no {key} in [workspace.dependencies]"))?;
    }
    Ok(declaration.get("version").is_some())
}

impl Workspace {
    /// Read the workspace at `manifest`, or the one around the current directory.
    pub fn load(manifest: Option<&Path>) -> Result<Self> {
        let manifest = manifest
            .map(|m| canonicalize(m).with_context(|| format!("reading {}", m.display())))
            .transpose()?;
        let mut args: Vec<&std::ffi::OsStr> = vec!["--locked".as_ref()];
        if let Some(manifest) = &manifest {
            args.extend(["--manifest-path".as_ref(), manifest.as_os_str()]);
        }
        let dir = match manifest.as_deref().and_then(Path::parent) {
            Some(dir) => dir.to_path_buf(),
            None => std::env::current_dir()?,
        };
        let (mut crates, root, target_dir, meta) = metadata(&dir, &args)?;
        let workspace_manifest = cargo_manifest(&root)?;
        // Git and cargo report resolved paths, so compare against resolved ones.
        for krate in &mut crates {
            krate.dir = canonicalize(&krate.dir)?;
            let doc = cargo_manifest(&krate.dir)?;
            krate.inherits_version = doc
                .get("package")
                .and_then(|p| p.get("version"))
                .and_then(|v| v.get("workspace"))
                .and_then(toml::Value::as_bool)
                == Some(true);
            for dep in krate.deps.iter_mut().filter(|d| d.path && !d.versioned) {
                dep.versioned =
                    explicit_version(&doc, &workspace_manifest, dep).with_context(|| {
                        format!("reading {}'s dependency on {}", krate.name, dep.package)
                    })?;
            }
        }
        let root = canonicalize(root)?;
        let config = config(&root, &crates)?;
        Self::new(root, target_dir, crates, meta, config)
    }

    fn new(
        root: PathBuf,
        target_dir: PathBuf,
        crates: Vec<Crate>,
        meta: Option<serde_json::Value>,
        config: Config,
    ) -> Result<Self> {
        if meta.as_ref().and_then(|m| m.get("release")).is_some() {
            bail!(
                "[workspace.metadata.release] in Cargo.toml is refused. Put release configuration in the root snek.toml [release]"
            );
        }
        let workspace = Workspace {
            root,
            target_dir,
            crates,
            config,
        };
        workspace.validate_config()?;
        Ok(workspace)
    }

    /// A folder for temporary files below the target directory, which a fresh checkout doesn't have yet.
    pub fn scratch(&self) -> Result<tempfile::TempDir> {
        std::fs::create_dir_all(&self.target_dir)
            .with_context(|| format!("creating {}", self.target_dir.display()))?;
        Ok(tempfile::tempdir_in(&self.target_dir)?)
    }

    /// Wait until no other `what` uses this target directory, and keep others out until the file closes.
    pub fn lock(&self, what: &str) -> Result<std::fs::File> {
        let folder = self.target_dir.join("snek-release");
        std::fs::create_dir_all(&folder)
            .with_context(|| format!("creating {}", folder.display()))?;
        let path = folder.join(format!("{what}.lock"));
        let lock =
            std::fs::File::create(&path).with_context(|| format!("creating {}", path.display()))?;
        match lock.try_lock() {
            Ok(()) => return Ok(lock),
            Err(std::fs::TryLockError::WouldBlock) => {
                eprintln!("waiting for another {what} to release {}", path.display());
            }
            Err(std::fs::TryLockError::Error(e)) => {
                return Err(e).with_context(|| format!("locking {}", path.display()));
            }
        }
        lock.lock()
            .with_context(|| format!("locking {}", path.display()))?;
        Ok(lock)
    }

    pub fn get(&self, name: &str) -> Option<&Crate> {
        self.crates.iter().find(|c| c.name == name)
    }

    pub fn excluded(&self, name: &str) -> bool {
        self.config
            .crates
            .get(name)
            .is_some_and(|c| c.release == Some(false))
    }

    pub fn is_releasable(&self, krate: &Crate) -> bool {
        krate.crates_io && !self.excluded(&krate.name)
    }

    pub fn releasable(&self) -> impl Iterator<Item = &Crate> {
        self.crates.iter().filter(|c| self.is_releasable(c))
    }

    pub fn feature_sets(&self, name: &str) -> Option<&[Vec<String>]> {
        self.config.crates.get(name)?.features.as_deref()
    }

    /// The policy ceiling on `name`: its own entry, its group's, or the `default`, if any.
    pub fn ceiling(&self, name: &str) -> Option<Ceiling> {
        let policy = &self.config.policy;
        policy
            .get(name)
            .or_else(|| self.group_of(name).and_then(|g| policy.get(g)))
            .or_else(|| policy.get("default"))
            .copied()
    }

    /// The group each crate belongs to.
    pub fn group_of(&self, name: &str) -> Option<&str> {
        self.config
            .groups
            .iter()
            .find(|(_, members)| members.iter().any(|m| m == name))
            .map(|(g, _)| g.as_str())
    }

    fn validate_config(&self) -> Result<()> {
        let config = &self.config;
        for (name, settings) in &config.crates {
            let krate = self.get(name).with_context(|| {
                format!("snek.toml [release.crates.{name}] names no workspace member")
            })?;
            ensure!(
                !self.excluded(name) || krate.crates_io,
                "snek.toml [release.crates.{name}] sets release = false but Cargo already disables publication to crates.io (publish = false or restricted registries)"
            );
            for feature in settings.features.iter().flatten().flatten() {
                ensure!(
                    feature == "default" || krate.features.contains_key(feature),
                    "snek.toml [release.crates.{name}] names unknown feature `{feature}`"
                );
            }
        }
        for (key, command) in [("post-bump", &config.post_bump), ("check", &config.check)] {
            if let Some(command) = command {
                ensure!(
                    command.first().is_some_and(|program| !program.is_empty()),
                    "snek.toml [release] {key} must name a program as its first element"
                );
            }
        }
        let mut seen: BTreeMap<&str, &str> = BTreeMap::new();
        for (group, members) in &config.groups {
            ensure!(
                !members.is_empty(),
                "snek.toml [release] group {group} has no members"
            );
            let mut lines = BTreeSet::new();
            for member in members {
                if let Some(other) = seen.insert(member, group) {
                    ensure!(
                        other != group,
                        "snek.toml [release] group {group} lists {member} twice"
                    );
                    bail!(
                        "snek.toml [release] {member} is in both group {other} and group {group}"
                    );
                }
                let Some(krate) = self.get(member) else {
                    bail!(
                        "snek.toml [release] group {group} names {member}, which is not a workspace member"
                    );
                };
                ensure!(
                    self.is_releasable(krate),
                    "snek.toml [release] group {group} names {member}, which is {}",
                    self.reason(member)
                );
                lines.insert((krate.version.major, krate.version.minor));
            }
            if lines.len() > 1 {
                let versions: Vec<String> = members
                    .iter()
                    .filter_map(|m| self.get(m))
                    .map(|c| format!("{} {}", c.name, c.version))
                    .collect();
                bail!(
                    "snek.toml [release] group {group} must share one MAJOR.MINOR, but has {}",
                    versions.join(", ")
                );
            }
        }
        for (name, ceiling) in &config.policy {
            if name == "default" {
                continue;
            }
            let group = config.groups.get(name);
            let Some(krate) = self.get(name) else {
                ensure!(
                    group.is_some(),
                    "snek.toml [release] policy names {name}, which is neither a group nor a workspace member"
                );
                continue;
            };
            if let Some(members) = group {
                ensure!(
                    members.contains(name),
                    "snek.toml [release] policy names {name}, both a group and a crate outside it"
                );
            }
            ensure!(
                self.is_releasable(krate),
                "snek.toml [release] policy names {name}, which is {}",
                self.reason(name)
            );
            if let Some(group) = self.group_of(name)
                && let Some(theirs) = config.policy.get(group)
            {
                ensure!(
                    theirs == ceiling,
                    "snek.toml [release] policy gives {name} {ceiling} but its group {group} {theirs}"
                );
            }
        }
        Ok(())
    }

    fn reason(&self, name: &str) -> &'static str {
        if self.excluded(name) {
            "excluded by release = false"
        } else {
            "not published"
        }
    }

    /// An excluded member can supply only a registry version. Keep its entries for staging,
    /// outside the solver, publish order and first-publish list.
    pub fn validate(&self, index: &Index) -> Result<BTreeMap<String, Vec<Entry>>> {
        let mut entries = BTreeMap::new();
        for krate in self.releasable() {
            for dep in self
                .packaged(krate)
                .filter(|dep| self.excluded(&dep.package))
            {
                let name = &dep.package;
                ensure!(
                    dep.versioned,
                    "{} has a {} path dependency on {name} (release = false) with no registry version",
                    krate.name,
                    dep.kind
                );
                let edge = path_dependency(krate, dep)?;
                if !entries.contains_key(name) {
                    entries.insert(name.clone(), index.versions(name)?);
                }
                ensure!(
                    index::matching(&entries[name], &edge.req, &edge.features).is_some(),
                    "{} has a {} dependency on {edge} (release = false) that no published version supplies{}",
                    krate.name,
                    dep.kind,
                    if dep.kind == "dev" {
                        ". Make the dev-dependency path-only so Cargo strips it"
                    } else {
                        ""
                    }
                );
            }
        }
        Ok(entries)
    }

    /// A shared version edit moves parked members too. Refuse a requirement
    /// the bumper would have to raise beyond what the registry supplies.
    pub fn validate_inherited(
        &self,
        next: &Version,
        entries: &BTreeMap<String, Vec<Entry>>,
    ) -> Result<()> {
        for krate in self.releasable() {
            for dep in self.packaged(krate).filter(|dep| {
                self.excluded(&dep.package)
                    && self.get(&dep.package).is_some_and(|c| c.inherits_version)
            }) {
                let edge = path_dependency(krate, dep)?;
                if !edge.req.matches(next) {
                    let raised = crate::bump::raise(&edge.req, &dep.req, next);
                    let req = VersionReq::parse(&raised)?;
                    let available = entries
                        .get(&dep.package)
                        .context("a validated parked dependency")?;
                    ensure!(
                        index::matching(available, &req, &edge.features).is_some(),
                        "workspace version {next} would raise {}'s dependency on {} to {raised}, which no published version supplies (release = false)",
                        krate.name,
                        dep.package
                    );
                }
            }
        }
        Ok(())
    }

    /// The path dependencies Cargo retains when packaging, including versioned dev-dependencies.
    fn packaged<'a>(&self, krate: &'a Crate) -> impl Iterator<Item = &'a Dep> {
        krate
            .deps
            .iter()
            .filter(|d| d.path && (d.kind != "dev" || d.versioned && d.package != krate.name))
    }

    /// Each releasable crate's normal and build dependencies on other releasable members.
    pub fn edges(&self, krate: &Crate) -> Result<Vec<PathDependency>> {
        self.path_edges(krate, |dep, target| {
            dep.kind != "dev" && self.is_releasable(target)
        })
    }

    /// The versioned dev-dependencies that Cargo keeps when packaging.
    pub fn dev_edges(&self, krate: &Crate) -> Result<Vec<PathDependency>> {
        self.path_edges(krate, |dep, target| {
            dep.kind == "dev" && self.is_releasable(target)
        })
    }

    /// Staging also needs registry versions of excluded dependencies.
    pub fn stage_edges(&self, krate: &Crate) -> Result<Vec<PathDependency>> {
        self.path_edges(krate, |_, target| {
            self.is_releasable(target) || self.excluded(&target.name)
        })
    }

    fn path_edges(
        &self,
        krate: &Crate,
        select: impl Fn(&Dep, &Crate) -> bool,
    ) -> Result<Vec<PathDependency>> {
        self.packaged(krate)
            .filter(|dep| self.get(&dep.package).is_some_and(|t| select(dep, t)))
            .map(|dep| path_dependency(krate, dep))
            .collect()
    }
}

fn path_dependency(krate: &Crate, dep: &Dep) -> Result<PathDependency> {
    let req = VersionReq::parse(&dep.req)
        .with_context(|| format!("{}'s requirement on {}", krate.name, dep.package))?;
    Ok(PathDependency {
        package: dep.package.clone(),
        rename: dep.rename.clone(),
        req,
        features: effective_features(krate, dep),
    })
}

/// The features a dependency is asked for: its own `features`, plus each the crate's `[features]`
/// forward to it as `key/feature` or `key?/feature`, `key` being its rename or package name.
fn effective_features(krate: &Crate, dep: &Dep) -> Vec<String> {
    let key = dep.rename.as_deref().unwrap_or(&dep.package);
    let forwarded = krate.features.values().flatten().filter_map(|item| {
        let (name, feature) = item.split_once('/')?;
        (name.strip_suffix('?').unwrap_or(name) == key).then_some(feature)
    });
    let mut features = dep.features.clone();
    features.extend(forwarded.map(str::to_string));
    features.sort();
    features.dedup();
    features
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pruned_file_is_no_longer_used() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.crate");
        assert!(!used(&path).unwrap());
        assert!(!path.exists());
        std::fs::write(&path, "a").unwrap();
        assert!(used(&path).unwrap());
    }

    #[test]
    fn forwarded_features_reach_only_the_dependency_they_name() {
        let dep = |package: &str, rename: Option<&str>, features: &[&str]| Dep {
            package: package.into(),
            rename: rename.map(Into::into),
            req: "0.1".into(),
            kind: "dev".into(),
            optional: false,
            default_features: true,
            features: features.iter().map(|f| f.to_string()).collect(),
            target: None,
            path: true,
            versioned: true,
        };
        let krate = Crate {
            name: "a".into(),
            version: Version::new(0, 1, 0),
            inherits_version: false,
            dir: PathBuf::new(),
            crates_io: true,
            artifact: false,
            deps: Vec::new(),
            features: [
                ("x", vec!["b/one", "dep:b", "c/other"]),
                ("y", vec!["b?/two", "b/one", "bb/three"]),
                ("z", vec!["b"]),
            ]
            .into_iter()
            .map(|(k, v)| (k.to_string(), v.into_iter().map(String::from).collect()))
            .collect(),
            edition: "2024".into(),
            rust_version: None,
            links: None,
            targets: BTreeSet::new(),
        };
        assert_eq!(
            effective_features(&krate, &dep("b", None, &["own"])),
            ["one", "own", "two"]
        );
        assert_eq!(
            effective_features(&krate, &dep("beta", Some("bb"), &[])),
            ["three"]
        );
        assert_eq!(effective_features(&krate, &dep("bb", None, &[])), ["three"]);
    }

    #[test]
    fn strip_prefix_matches_whole_components() {
        let p = |s: &str| PathBuf::from(s);
        assert_eq!(strip_prefix(&p("/w/a/b"), &p("/w")), Some(Path::new("a/b")));
        assert_eq!(strip_prefix(&p("/w/a"), &p("/w/a")), Some(Path::new("")));
        assert_eq!(strip_prefix(&p("/wx/a"), &p("/w")), None);
        assert_eq!(strip_prefix(&p("/w"), &p("/w/a")), None);
    }

    #[cfg(windows)]
    #[test]
    fn strip_prefix_reads_verbatim_and_plain_drives_as_one() {
        let p = |s: &str| PathBuf::from(s);
        assert_eq!(
            strip_prefix(&p(r"\\?\C:\w\a\b"), &p(r"C:\w")),
            Some(Path::new(r"a\b"))
        );
        assert_eq!(
            strip_prefix(&p(r"C:\w\a"), &p(r"\\?\c:\w")),
            Some(Path::new("a"))
        );
        assert_eq!(strip_prefix(&p(r"\\?\D:\w\a"), &p(r"C:\w")), None);
    }

    fn workspace(release: serde_json::Value) -> Result<Workspace> {
        let config = Config::deserialize(release).map_err(anyhow::Error::from)?;
        let package = |name: &str, version: &str, publish: serde_json::Value| {
            serde_json::json!({
                "name": name, "version": version, "manifest_path": format!("/w/{name}/Cargo.toml"),
                "publish": publish, "dependencies": [], "features": {}, "edition": "2024",
                "targets": [{"name": name, "kind": ["lib"], "crate_types": ["lib"], "src_path": format!("/w/{name}/src/lib.rs"), "edition": "2024"}],
            })
        };
        let meta = serde_json::json!({
            "packages": [
                package("kuic", "0.1.4", serde_json::Value::Null),
                package("kongest", "0.1.0", serde_json::Value::Null),
                package("kio", "0.7.0", serde_json::Value::Null),
                package("internal", "0.0.0", serde_json::json!([])),
            ],
            "workspace_root": "/w",
            "target_directory": "/w/target",
            "metadata": {"other-tool": {"anything": true}},
        });
        let meta: Metadata = serde_json::from_value(meta).unwrap();
        Workspace::new(
            meta.workspace_root,
            meta.target_directory,
            crates(meta.packages),
            meta.metadata,
            config,
        )
    }

    fn refused(release: serde_json::Value) -> String {
        format!("{:#}", workspace(release).unwrap_err())
    }

    #[test]
    fn accepts_groups_and_commands() {
        let w = workspace(serde_json::json!({
            "groups": {"kuic": ["kuic", "kongest"]},
            "post-bump": ["just", "rs", "cargo-nix"],
            "check": ["just", "api-diff", "--json"],
        }))
        .unwrap();
        assert_eq!(w.group_of("kongest"), Some("kuic"));
        assert_eq!(w.group_of("kio"), None);
        assert!(!w.is_releasable(w.get("internal").unwrap()));
    }

    #[test]
    fn a_fresh_checkout_has_scratch_space() {
        let root = tempfile::tempdir().unwrap();
        let mut w = workspace(serde_json::json!({})).unwrap();
        w.target_dir = root.path().join("no/target");
        assert!(w.scratch().unwrap().path().starts_with(&w.target_dir));
    }

    #[test]
    fn refuses_invalid_config() {
        assert!(refused(serde_json::json!({"group": {}})).contains("unknown field `group`"));
        // `run` lands every release through a pull request and its merge queue, which gate it.
        assert!(
            refused(serde_json::json!({"pre-release": ["true"]}))
                .contains("unknown field `pre-release`")
        );
        assert!(
            refused(serde_json::json!({"groups": {"g": ["nope"]}}))
                .contains("nope, which is not a workspace member")
        );
        assert!(
            refused(serde_json::json!({"groups": {"a": ["kuic"], "b": ["kuic"]}}))
                .contains("both group a and group b")
        );
        assert!(
            refused(serde_json::json!({"groups": {"g": ["internal"]}})).contains("not published")
        );
        assert!(
            refused(serde_json::json!({"groups": {"g": ["kuic", "kio"]}}))
                .contains("must share one MAJOR.MINOR")
        );
        assert!(
            refused(serde_json::json!({"groups": {"g": ["kuic", "kuic"]}}))
                .contains("lists kuic twice")
        );
        assert!(refused(serde_json::json!({"groups": {"g": []}})).contains("no members"));
        assert!(
            refused(serde_json::json!({"post-bump": []})).contains("post-bump must name a program")
        );
        assert!(refused(serde_json::json!({"check": "just api-diff"})).contains("invalid type"));
        assert!(refused(serde_json::json!(["groups"])).contains("invalid type"));
        assert!(
            refused(serde_json::json!({"policy": {"nope": "fix"}})).contains("neither a group nor")
        );
        assert!(
            refused(serde_json::json!({"policy": {"internal": "fix"}})).contains("not published")
        );
        assert!(
            refused(serde_json::json!({"policy": {"kio": "minor"}}))
                .contains("unknown variant `minor`")
        );
        assert!(
			refused(
				serde_json::json!({"groups": {"g": ["kuic", "kongest"]}, "policy": {"g": "fix", "kuic": "breaking"}})
			)
			.contains("policy gives kuic breaking but its group g fix")
		);
        assert!(
            refused(serde_json::json!({"groups": {"kio": ["kuic"]}, "policy": {"kio": "fix"}}))
                .contains("both a group and a crate outside it")
        );
    }

    #[test]
    fn policy_resolves_crate_then_group_then_default() {
        let w = workspace(serde_json::json!({
            "groups": {"g": ["kuic", "kongest"]},
            "policy": {"default": "additive", "g": "fix", "kongest": "fix"},
        }))
        .unwrap();
        assert_eq!(w.ceiling("kuic"), Some(Ceiling::Fix));
        assert_eq!(w.ceiling("kio"), Some(Ceiling::Additive));
        assert_eq!(
            workspace(serde_json::json!({})).unwrap().ceiling("kio"),
            None
        );
        assert_eq!("additive".parse::<Ceiling>().unwrap(), Ceiling::Additive);
        assert!("none".parse::<Ceiling>().is_err());
    }
}
