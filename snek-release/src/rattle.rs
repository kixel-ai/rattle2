//! Input-side release checks for crates whose public Rust is made from Rattle MIR.
//!
//! Rattle proves the MIR. This module only tests the recorded interface and the package plumbing
//! used by release tooling. It deliberately refuses a stale or unverifiable package instead of
//! falling back to the Rust-side checker.

use anyhow::{Context, Result, bail, ensure};
use rattle_ir::pkg::{self, Package};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use snek_semver::{self, Finding as InterfaceFinding};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::NamedTempFile;

use crate::api::{Finding, Source};
use crate::git;
use crate::workspace::{Crate, Workspace};

/// One crate's Rattle-side result.
#[derive(Default)]
pub struct Report {
    pub breaks: Vec<Finding>,
    pub additions: Vec<Finding>,
    pub notes: Vec<String>,
    /// Whether a current Rattle package was compared with a release baseline.
    pub checked: bool,
}

struct RattleCrate {
    source: PathBuf,
    /// The Rattle crates that it uses, by their folders below that of all.
    deps: Vec<String>,
    surface: Surface,
}

/// What a `snek.toml` says of what callers get.
#[derive(Default, PartialEq)]
struct Surface {
    exports: BTreeSet<String>,
    /// Those that no binding has.
    refused: BTreeSet<String>,
    /// The types that Rust can make in place of zeros.
    zeroed: BTreeSet<String>,
    stand_ins: BTreeMap<String, String>,
}

/// The release that a crate is compared with.
pub struct Released {
    pub version: Version,
    /// The folder that its archive says it was in, if it says any.
    pub path_in_vcs: Option<String>,
}

/// Check every changed Rattle package in `crates` against its crate tag.
///
/// It takes what [`materialize`] returned for them, as `snek` refused every stale one there: only it knows all that a
/// `sources.sha256` has to name.
pub fn check(
    workspace: &Workspace,
    crates: &[&Crate],
    published: &BTreeMap<String, Released>,
    allow_missing_tags: &BTreeSet<(String, Version)>,
    _fresh: &Materialized,
) -> Result<BTreeMap<String, Report>> {
    let root = git::toplevel(&workspace.root)?;
    let mir_url = root_manifest(&root)?.mir_url;
    let cache = cache_dir()?;
    let mut reports = BTreeMap::new();
    for krate in crates {
        let mut report = Report::default();
        // A workspace member owns its own Rattle inputs. Do not attribute a nested member's
        // interface to the enclosing package as well.
        let mut own = Vec::new();
        for rattle in discover(&krate.dir)? {
            if enclosing_package(&rattle.source)? == krate.dir {
                own.push(rattle);
            }
        }
        if own.is_empty() {
            continue;
        }
        let baseline = match published.get(&krate.name) {
            Some(released) => Tagged::open(
                &root,
                krate,
                released,
                allow_missing_tags.contains(&(krate.name.clone(), released.version.clone())),
                &mut report,
            )?,
            None => {
                report.notes.push(format!(
                    "{}: no published Rattle baseline, so the interface diff is skipped",
                    krate.name
                ));
                None
            }
        };
        let inner: Vec<String> = own
            .iter()
            .map(|it| relative(&krate.dir, &it.source))
            .collect::<Result<_>>()?;
        for (rattle, place) in own.iter().zip(&inner) {
            let source = &rattle.source;
            let hash = rattle_ir::proof::committed(source).map_err(anyhow::Error::msg)?;
            let Some(tagged) = &baseline else { continue };
            let Some(folder) = tagged.folder(place, &inner)? else {
                report.notes.push(format!(
                    "{}: {} has no Rattle in {}, so the interface diff of {place:?} is skipped",
                    krate.name, tagged.tag, tagged.dir
                ));
                continue;
            };
            let hash_file = tagged.read(&root, &format!("{folder}mir/rpkg.sha256"))?;
            let old_hash = hash_line(&hash_file)
                .with_context(|| format!("reading {}:{folder}mir/rpkg.sha256", tagged.tag))?;
            let old = tagged
                .read(&root, &format!("{folder}snek.toml"))
                .and_then(|text| released_surface(std::str::from_utf8(&text)?))
                .with_context(|| format!("reading {}:{folder}snek.toml", tagged.tag))?;
            // The MIR is the same with other Rust in the place of a crate.
            let moved = snek_semver::diff_stand_ins(&old.stand_ins, &rattle.surface.stand_ins);
            report
                .breaks
                .extend(moved.breaks.into_iter().map(to_finding));
            let new = &rattle.surface;
            let listed = |it: &Surface| [&it.exports, &it.refused, &it.zeroed].map(Clone::clone);
            let (was, is) = (listed(&old), listed(new));
            if old_hash == hash && was == is {
                continue;
            }
            let mut baseline_schema = None;
            let baseline = match load_hash_file(&hash_file, &cache, mir_url.as_deref())? {
                Baseline::OlderSchema { version } => {
                    report.notes.push(format!(
                        "{}: Rattle baseline uses older unsupported schema {version}",
                        krate.name
                    ));
                    continue;
                }
                Baseline::Loaded(package) => *package,
                Baseline::First(package) => {
                    baseline_schema = Some(1);
                    report.notes.push(format!(
                        "{}: its baseline has schema 1, which says nothing of a #[repr(C)] struct's source order, a TryFrom's error, a Drop by derive_where or #[non_exhaustive], so those aren't compared",
                        krate.name
                    ));
                    *package
                }
                Baseline::Second(package) => {
                    baseline_schema = Some(2);
                    report.notes.push(format!(
                        "{}: its baseline has schema 2, which predates #[non_exhaustive] metadata, so gains are not compared",
                        krate.name
                    ));
                    *package
                }
            };
            let current = load(&hash, &cache, mir_url.as_deref())
                .with_context(|| format!("loading the current MIR package for {}", krate.name))?;
            let list = |all: BTreeSet<String>| all.into_iter().collect::<Vec<_>>();
            let (was, is) = (was.map(list), is.map(list));
            let diff = snek_semver::diff_releases_baseline(
                snek_semver::Callers::Rust,
                snek_semver::Exported {
                    package: &baseline,
                    exports: &was[0],
                    refused: &was[1],
                    zeroed: &was[2],
                },
                snek_semver::Exported {
                    package: &current,
                    exports: &is[0],
                    refused: &is[1],
                    zeroed: &is[2],
                },
                baseline_schema,
            );
            report.checked = true;
            report
                .breaks
                .extend(diff.breaks.into_iter().map(to_finding));
            report
                .additions
                .extend(diff.additions.into_iter().map(to_finding));
            report.notes.extend(diff.notes);
            let unchecked = format!(
                "the Rattle interface diff doesn't compare {}",
                diff.unchecked.join(", ")
            );
            if !report.notes.contains(&unchecked) {
                report.notes.push(unchecked);
            }
        }
        if !report.breaks.is_empty() || !report.additions.is_empty() || !report.notes.is_empty() {
            reports.insert(krate.name.clone(), report);
        }
    }
    Ok(reports)
}

/// A crate at the tag of its release.
struct Tagged {
    tag: String,
    /// The folder that it was in, with a `/` at its end unless that is the repository.
    dir: String,
    /// Its files, from the repository.
    files: BTreeSet<String>,
}

impl Tagged {
    /// Without a tag there is nothing to read, which only a dry run may take.
    fn open(
        root: &Path,
        krate: &Crate,
        released: &Released,
        allow_missing: bool,
        report: &mut Report,
    ) -> Result<Option<Self>> {
        let tag = format!("{}-v{}", krate.name, released.version);
        if let Err(error) = git::commit(root, &format!("refs/tags/{tag}")) {
            ensure!(allow_missing, "{error:#}: fetch tags");
            report.notes.push(format!(
                "{}: Rattle baseline tag {tag} is missing, so the interface diff is skipped",
                krate.name
            ));
            return Ok(None);
        }
        let dir = match &released.path_in_vcs {
            Some(dir) => dir.clone(),
            None => relative(root, &krate.dir)?,
        };
        let dir = match dir.as_str() {
            "" => dir,
            _ => format!("{dir}/"),
        };
        let mut words = vec!["ls-tree", "-r", "-z", "--name-only", &tag, "--"];
        if !dir.is_empty() {
            words.push(&dir);
        }
        let listed = git::bytes(root, &words)?;
        let files: BTreeSet<String> = listed
            .split(|b| *b == 0)
            .filter_map(|it| Some(std::str::from_utf8(it).ok()?.to_owned()))
            .collect();
        ensure!(
            files.contains(&format!("{dir}Cargo.toml")),
            "{tag} has no {dir}Cargo.toml, so nothing says where {} was",
            krate.name
        );
        Ok(Some(Self { tag, dir, files }))
    }

    fn read(&self, root: &Path, path: &str) -> Result<Vec<u8>> {
        git::bytes(root, &["show", &format!("{}:{path}", self.tag)])
    }

    /// The folder that had what is in `place` of the crate now, of all the `current` ones. None if it had no Rattle that isn't
    /// there still.
    fn folder(&self, place: &str, current: &[String]) -> Result<Option<String>> {
        let whole = |inner: &str| match inner {
            "" => self.dir.clone(),
            _ => format!("{}{inner}/", self.dir),
        };
        let had = |folder: &str| self.files.contains(&format!("{folder}mir/rpkg.sha256"));
        if had(&whole(place)) {
            return Ok(Some(whole(place)));
        }
        let kept: BTreeSet<String> = current.iter().map(|it| whole(it)).collect();
        // Another package in the crate's folder had its own.
        let package = |folder: &str| {
            Path::new(folder.trim_end_matches('/'))
                .ancestors()
                .map(|it| it.to_string_lossy().into_owned())
                .map(|it| if it.is_empty() { it } else { format!("{it}/") })
                .find(|it| self.files.contains(&format!("{it}Cargo.toml")))
        };
        let gone: Vec<&str> = self
            .files
            .iter()
            .filter_map(|it| it.strip_suffix("mir/rpkg.sha256"))
            .filter(|it| !kept.contains(*it) && package(it).as_ref() == Some(&self.dir))
            .collect();
        let name = |folder: &str| {
            let path = Path::new(folder.trim_end_matches('/'));
            path.file_name().map(|it| it.to_os_string())
        };
        let named: Vec<&str> = gone
            .iter()
            .copied()
            .filter(|it| name(it) == name(&whole(place)))
            .collect();
        let new = current.iter().filter(|it| !had(&whole(it))).count();
        match (&named[..], &gone[..]) {
            (_, []) => Ok(None),
            ([one], _) => Ok(Some((*one).to_owned())),
            (_, [one]) if new == 1 => Ok(Some((*one).to_owned())),
            _ => bail!(
                "{} has Rattle in {}, and nothing says which of it is in {place:?} now",
                self.tag,
                gone.join(", ")
            ),
        }
    }
}

/// `path` from `root`, with `/` between its parts.
fn relative(root: &Path, path: &Path) -> Result<String> {
    crate::detect::relative(root, path)
}

/// The files of a folder, by their paths.
type Files = BTreeMap<PathBuf, Vec<u8>>;

/// When the returned guard goes out of scope it leaves each folder of generated files as it was, so a release step that fails, or
/// that only plans, changes nothing in a caller's checkout.
pub struct Materialized {
    /// Each folder, with the files that it had, if it was there.
    before: Vec<(PathBuf, Option<Files>)>,
}

impl Drop for Materialized {
    fn drop(&mut self) {
        for (folder, before) in self.before.iter().rev() {
            if let Err(error) = restore(folder, before.as_ref()) {
                eprintln!("warning: restoring {}: {error:#}", folder.display());
            }
        }
    }
}

/// Every file below this folder, by its path.
fn contents(folder: &Path) -> Result<Files> {
    let mut all = BTreeMap::new();
    let mut pending = vec![folder.to_owned()];
    while let Some(at) = pending.pop() {
        for it in fs::read_dir(&at).with_context(|| format!("reading {}", at.display()))? {
            let it = it?;
            match it.file_type()?.is_dir() {
                true => pending.push(it.path()),
                false => drop(all.insert(it.path(), fs::read(it.path())?)),
            }
        }
    }
    Ok(all)
}

/// Only writes what differs, as Cargo builds what is newer again.
fn restore(folder: &Path, before: Option<&Files>) -> Result<()> {
    let Some(before) = before else {
        return match fs::remove_dir_all(folder) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.into()),
            _ => Ok(()),
        };
    };
    let now = match folder.exists() {
        true => contents(folder)?,
        false => BTreeMap::new(),
    };
    for path in now.keys().filter(|it| !before.contains_key(*it)) {
        fs::remove_file(path)?;
    }
    for (path, bytes) in before
        .iter()
        .filter(|(path, it)| now.get(*path) != Some(it))
    {
        fs::create_dir_all(path.parent().context("a file is in a folder")?)?;
        fs::write(path, bytes)?;
    }
    Ok(())
}

/// Materialize Rattle-backed Cargo packages before `cargo package` or `cargo publish`.
pub fn materialize(workspace: &Workspace, selected: &[&Crate]) -> Result<Materialized> {
    let root = git::toplevel(&workspace.root)?;
    let mut guard = Materialized { before: Vec::new() };
    for krate in selected {
        for rattle in discover(&krate.dir)? {
            if enclosing_package(&rattle.source)? != krate.dir {
                continue;
            }
            let generated = rattle.source.join("src/generated");
            let before = match generated.exists() {
                true => Some(contents(&generated)?),
                false => None,
            };
            guard.before.push((generated, before));
            let program = materialize_name(&root, &rattle.source)?;
            let executable = std::env::var_os("SNEK").unwrap_or_else(|| "snek".into());
            let status = Command::new(executable)
                .args(["rs", "materialize", &program])
                .current_dir(&root)
                .stdout(std::process::Stdio::from(std::io::stderr()))
                .status()
                .with_context(|| format!("materializing Rattle crate {program}"))?;
            ensure!(
                status.success(),
                "snek rs materialize {program} failed: {status}"
            );
        }
    }
    Ok(guard)
}

fn materialize_name(root: &Path, source: &Path) -> Result<String> {
    let relative = source
        .strip_prefix(root)
        .context("Rattle source is outside the repository")?;
    let relative = relative
        .to_str()
        .context("Rattle source is not UTF-8")?
        .replace(std::path::MAIN_SEPARATOR, "/");
    Ok(relative)
}

/// Pack this program's package and build and test it as someone does who has no `snek`.
pub fn verify_package(root: &Path, program: &str, cargo_home: Option<&Path>) -> Result<()> {
    let executable = std::env::var_os("SNEK").unwrap_or_else(|| "snek".into());
    let mut command = Command::new(executable);
    command
        .args(["rs", "verify-package", program])
        .current_dir(root)
        .stdout(std::process::Stdio::from(std::io::stderr()));
    if let Some(home) = cargo_home {
        command.env("CARGO_HOME", home);
    }
    let status = command
        .status()
        .with_context(|| format!("verifying Rattle crate {program}"))?;
    ensure!(
        status.success(),
        "snek rs verify-package {program} failed: {status}"
    );
    Ok(())
}

/// The folders of the other crates that the MIR of this Cargo package comes from too, which no `Cargo.toml` names. Those that `snek`
/// brings or that `[external]` pins change with the root's `snek.toml` alone.
pub fn dependencies(root: &Path, package: &Path) -> Result<BTreeSet<PathBuf>> {
    let root_table = root_manifest(root)?;
    let mut found = BTreeSet::new();
    let mut pending = Vec::new();
    for rattle in discover(package)? {
        if enclosing_package(&rattle.source)? == package {
            pending.extend(rattle.deps);
        }
    }
    if pending.is_empty() {
        return Ok(found);
    }
    let crates = local_crates(root, &root_table)?;
    while let Some(dep) = pending.pop() {
        let dep_name = snek_manifest::normalize_name(&dep).unwrap_or(dep.clone());
        let folder = crates
            .get(&dep_name)
            .cloned()
            .or_else(|| {
                root_table.crates.iter().find_map(|text| {
                    let pattern = snek_manifest::CratePattern::parse(text).ok()?;
                    let parent = match pattern {
                        snek_manifest::CratePattern::Glob { parent, .. } => parent,
                        snek_manifest::CratePattern::Exact(path) => path,
                    };
                    Some(root.join(parent).join(&dep_name))
                })
            })
            .unwrap_or_else(|| root.join(&dep_name));
        // One that is gone changed too, and Git has the files of a linked one where they are.
        let real = match crate::workspace::canonicalize(&folder) {
            Ok(real) => real,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => folder.clone(),
            Err(error) => {
                return Err(error).with_context(|| format!("reading {}", folder.display()));
            }
        };
        if !found.insert(folder.clone()) {
            continue;
        }
        found.insert(real);
        let manifest = folder.join("snek.toml");
        if manifest.is_file() {
            let text = fs::read_to_string(&manifest)?;
            let entry: snek_manifest::Entry =
                toml::from_str(&text).with_context(|| manifest.display().to_string())?;
            pending.extend(entry.deps);
        }
    }
    Ok(found)
}

/// Return the command-line program names represented by the selected Rattle inputs.
pub fn programs(workspace: &Workspace, selected: &[&Crate]) -> Result<Vec<String>> {
    let root = git::toplevel(&workspace.root)?;
    let mut programs = Vec::new();
    for krate in selected {
        for rattle in discover(&krate.dir)? {
            if enclosing_package(&rattle.source)? != krate.dir {
                continue;
            }
            let relative = rattle
                .source
                .strip_prefix(&root)
                .context("Rattle source is outside the repository")?;
            programs.push(
                relative
                    .to_string_lossy()
                    .replace(std::path::MAIN_SEPARATOR, "/"),
            );
        }
    }
    programs.sort();
    programs.dedup();
    Ok(programs)
}

fn local_crates(root: &Path, manifest: &snek_manifest::Root) -> Result<BTreeMap<String, PathBuf>> {
    let mut roots = BTreeSet::new();
    for pattern in &manifest.crates {
        let pattern =
            snek_manifest::CratePattern::parse(pattern).map_err(|error| anyhow::anyhow!(error))?;
        match pattern {
            snek_manifest::CratePattern::Exact(path) => {
                let path = root.join(path);
                ensure!(
                    path.is_dir(),
                    "crate root {} is not a directory",
                    path.display()
                );
                roots.insert(path);
            }
            snek_manifest::CratePattern::Glob {
                parent,
                prefix,
                suffix,
            } => {
                let base = root.join(parent);
                let entries = fs::read_dir(&base)
                    .with_context(|| format!("crate root {} is not a directory", base.display()))?;
                for entry in entries {
                    let entry = entry?;
                    let name = entry.file_name();
                    if entry.file_type()?.is_dir()
                        && !entry.file_type()?.is_symlink()
                        && name
                            .to_str()
                            .is_some_and(|it| !it.starts_with('.') && it != "target")
                        && name
                            .to_str()
                            .is_some_and(|it| it.starts_with(&prefix) && it.ends_with(&suffix))
                    {
                        roots.insert(entry.path());
                    }
                }
            }
        }
    }
    let mut found = BTreeMap::new();
    fn walk(
        root: &Path,
        folder: &Path,
        skipped: &BTreeSet<String>,
        visited: &mut BTreeSet<PathBuf>,
        found: &mut BTreeMap<String, PathBuf>,
    ) -> Result<()> {
        if !visited.insert(folder.to_owned()) {
            return Ok(());
        }
        let relative = folder
            .strip_prefix(root)?
            .to_string_lossy()
            .replace('\\', "/");
        if skipped
            .iter()
            .any(|it| relative == *it || relative.starts_with(&format!("{it}/")))
        {
            return Ok(());
        }
        if folder.join("snek.toml").is_file() {
            let name =
                snek_manifest::normalize_name(&relative).map_err(|error| anyhow::anyhow!(error))?;
            ensure!(
                found.insert(name.clone(), folder.to_owned()).is_none(),
                "two crates are named `{name}`"
            );
        }
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            let file = entry.file_name();
            if entry.file_type()?.is_dir()
                && !entry.file_type()?.is_symlink()
                && file.to_str().is_some_and(|it| {
                    !it.starts_with('.')
                        && it != "target"
                        && (!matches!(it, "src" | "specs" | "lemmas" | "proofs" | "mir")
                            || folder.join(it).join("snek.toml").is_file())
                })
            {
                walk(root, &entry.path(), skipped, visited, found)?;
            }
        }
        Ok(())
    }
    let mut visited = BTreeSet::new();
    for folder in roots {
        walk(root, &folder, &manifest.skipped, &mut visited, &mut found)?;
    }
    Ok(found)
}

fn to_finding(finding: InterfaceFinding) -> Finding {
    Finding {
        source: Source::RattleInterface,
        id: None,
        message: finding.reason,
        items: vec![finding.path],
    }
}

enum Baseline {
    Loaded(Box<Package>),
    /// Of schema 1, which only a baseline may have.
    First(Box<Package>),
    /// Of schema 2, which omitted non-exhaustive metadata.
    Second(Box<Package>),
    OlderSchema {
        version: u32,
    },
}

fn discover(package: &Path) -> Result<Vec<RattleCrate>> {
    let mut manifests = Vec::new();
    if package.join("snek.toml").is_file() {
        manifests.push(package.to_path_buf());
    }
    let mut pending = vec![package.to_path_buf()];
    while let Some(folder) = pending.pop() {
        for entry in
            fs::read_dir(&folder).with_context(|| format!("reading {}", folder.display()))?
        {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                if !matches!(entry.file_name().to_str(), Some(".git" | "target" | ".tmp")) {
                    pending.push(path);
                }
            } else if entry.file_name() == "snek.toml" && path.parent() != Some(package) {
                manifests.push(path.parent().unwrap_or(package).to_path_buf());
            }
        }
    }
    manifests.sort();
    manifests.dedup();
    let mut found = Vec::new();
    for source in manifests {
        let text = fs::read_to_string(source.join("snek.toml"))?;
        if snek_manifest::repository(&text)
            .with_context(|| source.display().to_string())?
            .is_some()
        {
            continue;
        }
        let entry: snek_manifest::Entry = toml::from_str(&text)?;
        let Some(rs) = entry.rs else { continue };
        if !source.join("mir/rpkg.sha256").is_file() {
            continue;
        }
        enclosing_package(&source)?;
        let ffi = entry.ffi.unwrap_or_default();
        found.push(RattleCrate {
            source,
            deps: entry.deps.into_iter().chain(entry.program_deps).collect(),
            surface: Surface {
                exports: rs.exports.into_iter().collect(),
                refused: ffi.refused.into_iter().collect(),
                zeroed: rs.zeroed.into_iter().collect(),
                stand_ins: rs.stand_ins,
            },
        });
    }
    Ok(found)
}

fn enclosing_package(source: &Path) -> Result<PathBuf> {
    source
        .ancestors()
        .find(|it| it.join("Cargo.toml").is_file())
        .map(Path::to_path_buf)
        .with_context(|| format!("{} has [rs] but no enclosing Cargo.toml", source.display()))
}

/// What a released `snek.toml` says, which may have the keys of before.
fn released_surface(text: &str) -> Result<Surface> {
    let table: toml::Table = text.parse()?;
    let of = |table: &str, own: &toml::Table, key: &str| -> Result<Option<toml::Value>> {
        let Some(it) = own.get(table) else {
            return Ok(None);
        };
        let it = it
            .as_table()
            .with_context(|| format!("[{table}] is no table"))?;
        let found = it.get(key).or_else(|| it.get(&key.replace('-', "_")));
        Ok(found.cloned())
    };
    let list = |section: &str, key: &str| -> Result<BTreeSet<String>> {
        match of(section, &table, key)? {
            Some(it) => it
                .try_into()
                .with_context(|| format!("{key} of [{section}]")),
            None => Ok(BTreeSet::new()),
        }
    };
    Ok(Surface {
        exports: list("rs", "exports")?,
        refused: list("ffi", "refused")?,
        zeroed: list("rs", "zeroed")?,
        stand_ins: match of("rs", &table, "stand-ins")? {
            Some(it) => it.try_into().context("[rs.stand-ins]")?,
            None => BTreeMap::new(),
        },
    })
}

pub fn root_manifest(root: &Path) -> Result<snek_manifest::Root> {
    let path = root.join("snek.toml");
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(toml::from_str("")?);
        }
        Err(error) => return Err(error).with_context(|| format!("reading {}", path.display())),
    };
    Ok(toml::from_str(&text)?)
}

fn cache_dir() -> Result<PathBuf> {
    let root = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|it| it.join(".cache")))
        .context("neither HOME nor XDG_CACHE_HOME is set")?;
    let path = root.join("snek/mir");
    fs::create_dir_all(&path).with_context(|| format!("creating {}", path.display()))?;
    Ok(path)
}

fn hash_line(bytes: &[u8]) -> Result<String> {
    let text = std::str::from_utf8(bytes).context("rpkg.sha256 is not UTF-8")?;
    let hash = text
        .lines()
        .find_map(|line| line.split_once("  "))
        .and_then(|(hash, name)| (name == "rpkg.json" && hash.len() == 64).then_some(hash));
    hash.map(str::to_owned)
        .context("rpkg.sha256 has no valid hash of rpkg.json")
}

fn hex(bytes: impl AsRef<[u8]>) -> String {
    bytes.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

fn load(hash: &str, cache: &Path, mir_url: Option<&str>) -> Result<Package> {
    let path = cache.join(format!("{hash}.rpkg.zst"));
    let (packed, fresh) = packed(hash, cache, mir_url)?;
    let json = match unpack(hash, &packed) {
        Ok(json) => json,
        Err(error) => {
            if !fresh {
                let _ = fs::remove_file(&path);
            }
            return Err(error);
        }
    };
    if fresh {
        let temporary = NamedTempFile::new_in(cache)?;
        fs::write(temporary.path(), &packed)?;
        temporary.persist(&path).map_err(|error| error.error)?;
    }
    match load_bytes(&json)? {
        Baseline::Loaded(package) => Ok(*package),
        Baseline::First(_) => bail!("MIR package uses older schema 1"),
        Baseline::Second(_) => bail!("MIR package uses older schema 2"),
        Baseline::OlderSchema { version } => bail!("MIR package uses older schema {version}"),
    }
}

fn load_hash_file(bytes: &[u8], cache: &Path, mir_url: Option<&str>) -> Result<Baseline> {
    let hash = hash_line(bytes)?;
    let path = cache.join(format!("{hash}.rpkg.zst"));
    let (packed, fresh) = packed(&hash, cache, mir_url)?;
    let json = match unpack(&hash, &packed) {
        Ok(json) => json,
        Err(error) => {
            if !fresh {
                let _ = fs::remove_file(&path);
            }
            return Err(error);
        }
    };
    if fresh {
        let temporary = NamedTempFile::new_in(cache)?;
        fs::write(temporary.path(), &packed)?;
        temporary.persist(&path).map_err(|error| error.error)?;
    }
    load_bytes(&json)
}

fn packed(hash: &str, cache: &Path, mir_url: Option<&str>) -> Result<(Vec<u8>, bool)> {
    let path = cache.join(format!("{hash}.rpkg.zst"));
    if path.is_file() {
        return Ok((fs::read(&path)?, false));
    }
    let base = mir_url
        .context("the MIR package is absent and mir-url is not configured")?
        .trim_end_matches('/');
    let url = format!("{base}/{hash}.rpkg.zst");
    let output = Command::new("curl")
        .args([
            "--disable",
            "--fail",
            "--silent",
            "--show-error",
            "--location",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--connect-timeout",
            "30",
            "--max-time",
            "600",
            "--url",
            &url,
        ])
        .output()
        .with_context(|| format!("fetching {url}"))?;
    ensure!(
        output.status.success(),
        "fetching {url} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok((output.stdout, true))
}

fn unpack(hash: &str, packed: &[u8]) -> Result<Vec<u8>> {
    const LIMIT: u64 = 512 << 20;
    let decoder = zstd::Decoder::new(packed).context("MIR package is not zstd")?;
    let mut json = Vec::new();
    decoder.take(LIMIT + 1).read_to_end(&mut json)?;
    ensure!(
        json.len() as u64 <= LIMIT,
        "MIR package unpacks to more than {LIMIT} bytes"
    );
    ensure!(
        hex(Sha256::digest(&json)) == hash,
        "MIR package {hash} has the wrong SHA-256"
    );
    Ok(json)
}

fn load_bytes(bytes: &[u8]) -> Result<Baseline> {
    #[derive(serde::Deserialize)]
    struct Header {
        schema_version: u32,
    }
    let mut decoder = serde_json::Deserializer::from_slice(bytes);
    decoder.disable_recursion_limit();
    let version = Header::deserialize(&mut decoder)
        .context("MIR package has no schema_version")?
        .schema_version;
    if version < pkg::SCHEMA_VERSION {
        if version == 1 {
            return Ok(Baseline::First(Box::new(
                snek_semver::read_v1(bytes).map_err(|error| anyhow::anyhow!(error))?,
            )));
        }
        if version == 2 {
            return Ok(Baseline::Second(Box::new(
                snek_semver::read_v2(bytes).map_err(|error| anyhow::anyhow!(error))?,
            )));
        }
        return Ok(Baseline::OlderSchema { version });
    }
    ensure!(
        version == pkg::SCHEMA_VERSION,
        "MIR package schema {version} is newer than {}",
        pkg::SCHEMA_VERSION
    );
    Ok(Baseline::Loaded(Box::new(
        Package::read(bytes).map_err(|error| anyhow::anyhow!(error))?,
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_release_may_have_the_keys_of_before() {
        for key in ["stand-ins", "stand_ins"] {
            let python = key.replace("stand", "refused").replace("ins", "by-python");
            let python = match key.contains('_') {
                true => python.replace('-', "_"),
                false => python,
            };
            let text = format!(
                "[rs]\nexports = [\"a::f\"]\n[rs.{key}]\ntls = \"ours::tls\"\n[ffi]\n{python} = [\"a::f\"]"
            );
            let found = released_surface(&text).expect("a manifest");
            assert_eq!(found.stand_ins["tls"], "ours::tls");
            assert_eq!(found.exports, ["a::f".to_owned()].into());
            assert!(found.refused.is_empty());
        }
        assert!(released_surface("").expect("empty") == Surface::default());
        for text in ["[rs]\nexports = 1", "rs = 1", "[rs"] {
            assert!(released_surface(text).is_err(), "{text}");
        }
    }

    #[test]
    fn a_moved_folder_is_found_by_its_name_or_as_the_only_one() {
        let tagged = |files: &[&str]| Tagged {
            tag: "a-v0.1.0".into(),
            dir: "old/".into(),
            files: files.iter().map(|it| format!("old/{it}")).collect(),
        };
        let find = |files: &[&str], place: &str, current: &[&str]| {
            let current: Vec<_> = current.iter().map(|it| (*it).to_owned()).collect();
            tagged(files).folder(place, &current)
        };
        let all = ["Cargo.toml", "x/mir/rpkg.sha256", "y/mir/rpkg.sha256"];
        let ok = |it: Result<Option<String>>| it.expect("a folder");
        assert_eq!(ok(find(&all, "x", &["x", "y"])).as_deref(), Some("old/x/"));
        // Moved, and moved with another name.
        assert_eq!(
            ok(find(&all, "z/x", &["z/x", "y"])).as_deref(),
            Some("old/x/")
        );
        assert_eq!(ok(find(&all, "z", &["z", "y"])).as_deref(), Some("old/x/"));
        // One more than there was.
        assert_eq!(ok(find(&all, "z", &["x", "y", "z"])), None);
        assert!(find(&all, "z", &["z", "w"]).is_err());
        // Another package's is no one's here.
        let nested = ["Cargo.toml", "x/Cargo.toml", "x/mir/rpkg.sha256"];
        assert_eq!(ok(find(&nested, "z", &["z"])), None);
    }
}
