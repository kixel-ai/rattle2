//! Which crates a plan covers, settled before anything is downloaded or documented.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};

use crate::git;
use crate::rattle;
use crate::workspace::{Crate, Workspace, canonicalize, strip_prefix};

/// What to plan.
pub enum Scope {
    /// Every crate.
    Workspace,
    /// These, and what their release can move.
    Packages(Vec<String>),
    /// The crates that differ from the merge base with this revision, and what their release can move.
    Changed(String),
}

/// The crates that a plan reads.
pub struct Selection {
    /// Those it plans: compared with their release, checked, and printed.
    pub planned: BTreeSet<String>,
    /// Those that a planned one depends on too. Only their published versions count, as if they had no change since.
    pub needed: BTreeSet<String>,
}

impl Scope {
    /// The same with a revision as the repository at `git_root` names it now. A trial merge has another `HEAD`.
    pub fn pinned(&self, git_root: &Path) -> Result<Scope> {
        Ok(match self {
            Scope::Workspace => Scope::Workspace,
            Scope::Packages(packages) => Scope::Packages(packages.clone()),
            Scope::Changed(rev) => Scope::Changed(git::commit(git_root, rev)?),
        })
    }

    /// Select from the workspace, which is in the Git repository at `git_root`.
    pub fn select(&self, workspace: &Workspace, git_root: &Path) -> Result<Selection> {
        let names = |crates: Vec<&Crate>| {
            crates
                .iter()
                .filter(|c| !workspace.excluded(&c.name))
                .map(|c| c.name.clone())
                .collect()
        };
        let start: BTreeSet<String> = match self {
            Scope::Workspace => names(workspace.crates.iter().collect()),
            Scope::Packages(packages) => {
                for name in packages {
                    ensure!(
                        !workspace.excluded(name),
                        "--package names {name}, which is excluded by release = false"
                    );
                    ensure!(
                        workspace.get(name).is_some(),
                        "--package names {name}, which is not a workspace member"
                    );
                }
                packages.iter().cloned().collect()
            }
            Scope::Changed(rev) => names(touched(
                workspace,
                git_root,
                &changed_files(git_root, rev)?,
            )?),
        };
        let planned = movable(workspace, start);
        let needed = dependencies(workspace, planned.clone());
        Ok(Selection { planned, needed })
    }
}

/// Every file that differs between the merge base of `rev` and `HEAD`, and the working tree, new ones included. A moved file
/// counts at both paths.
fn changed_files(git_root: &Path, rev: &str) -> Result<Vec<PathBuf>> {
    let rev = git::commit(git_root, rev)?;
    let diff = [
        "diff",
        "--name-only",
        "-z",
        "--no-renames",
        "--no-relative",
        "--merge-base",
        &rev,
        "--",
    ];
    let new = [
        "ls-files",
        "-z",
        "--others",
        "--exclude-standard",
        "--full-name",
    ];
    let mut files = Vec::new();
    for args in [diff.as_slice(), &new] {
        let listed = git::bytes(git_root, args)?;
        for path in listed.split(|b| *b == 0).filter(|p| !p.is_empty()) {
            // No packaged file has a name that isn't UTF-8, and a lossy one is still in its folder.
            files.push(git_root.join(&*String::from_utf8_lossy(path)));
        }
    }
    Ok(files)
}

/// The crates that these files can change the release of.
fn touched<'a>(
    workspace: &'a Workspace,
    git_root: &Path,
    files: &[PathBuf],
) -> Result<Vec<&'a Crate>> {
    let mut touched = BTreeSet::new();
    for file in files {
        // The innermost crate owns a file.
        let owner = workspace
            .crates
            .iter()
            .filter(|c| strip_prefix(file, &c.dir).is_some())
            .max_by_key(|c| c.dir.components().count());
        touched.extend(owner.map(|c| c.name.as_str()));

        let name = file.file_name().and_then(|n| n.to_str());
        let folder = file.parent().unwrap_or(file);
        let every = match name {
            // What crates inherit, and the versions that they are checked with.
            Some("Cargo.toml" | "Cargo.lock") => folder == workspace.root,
            // The toolchain, and the groups and ceilings.
            Some("rust-toolchain" | "rust-toolchain.toml" | "snek.toml") => {
                strip_prefix(&workspace.root, folder).is_some()
            }
            Some("config" | "config.toml") if folder.ends_with(".cargo") => folder
                .parent()
                .is_some_and(|above| strip_prefix(&workspace.root, above).is_some()),
            _ => false,
        };
        // Cargo asks each `.gitignore` above a crate what to package.
        let is_ignore = name == Some(".gitignore");
        for krate in &workspace.crates {
            if every || is_ignore && strip_prefix(&krate.dir, folder).is_some() {
                touched.insert(&krate.name);
            }
        }
    }
    // Cargo packages what a link in a crate points at, which may be anywhere in the repository, as may be the Rattle crates that
    // generated Rust comes from.
    for krate in workspace
        .crates
        .iter()
        .filter(|c| !workspace.excluded(&c.name))
    {
        let sources = rattle::dependencies(git_root, &krate.dir)?;
        for target in links(&krate.dir)?.into_iter().chain(sources) {
            if files.iter().any(|f| strip_prefix(f, &target).is_some()) {
                touched.insert(&krate.name);
            }
        }
    }
    Ok(workspace
        .crates
        .iter()
        .filter(|c| touched.contains(c.name.as_str()))
        .collect())
}

/// What the tracked symbolic links below `dir` point at. A dangling one points at nothing, and Cargo refuses to package it.
fn links(dir: &Path) -> Result<Vec<PathBuf>> {
    let listed = git::bytes(dir, &["ls-files", "-z", "--stage", "--", "."])?;
    let mut targets = Vec::new();
    for entry in listed.split(|b| *b == 0) {
        let entry = String::from_utf8_lossy(entry);
        let Some((mode, path)) = entry.split_once('\t') else {
            continue;
        };
        if !mode.starts_with("120000 ") {
            continue;
        }
        match canonicalize(dir.join(path)) {
            Ok(target) => targets.push(target),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                return Err(e).with_context(|| format!("reading the link {path}"));
            }
        }
    }
    Ok(targets)
}

/// `names` and every crate whose next version a release of those can move: each that depends on one, each in a group with
/// one, and, with one that inherits the workspace's version, each other that does.
fn movable(workspace: &Workspace, mut names: BTreeSet<String>) -> BTreeSet<String> {
    loop {
        let groups: BTreeSet<_> = names.iter().filter_map(|n| workspace.group_of(n)).collect();
        let inherits = workspace
            .releasable()
            .any(|c| c.inherits_version && names.contains(&c.name));
        let more: Vec<String> = workspace
            .crates
            .iter()
            .filter(|c| !workspace.excluded(&c.name) && !names.contains(&c.name))
            .filter(|c| {
                // A dev-dependency reaches no caller.
                let mut deps = c.deps.iter().filter(|d| d.path && d.kind != "dev");
                deps.any(|d| names.contains(&d.package))
                    || workspace
                        .group_of(&c.name)
                        .is_some_and(|g| groups.contains(g))
                    || inherits && workspace.is_releasable(c) && c.inherits_version
            })
            .map(|c| c.name.clone())
            .collect();
        if more.is_empty() {
            return names;
        }
        names.extend(more);
    }
}

/// `names` and every workspace crate that they depend on, to build or to test.
fn dependencies(workspace: &Workspace, mut names: BTreeSet<String>) -> BTreeSet<String> {
    let mut pending: Vec<String> = names.iter().cloned().collect();
    while let Some(name) = pending.pop() {
        let deps = workspace.get(&name).map_or(&[][..], |c| &c.deps);
        for dep in deps.iter().filter(|d| d.path) {
            if !workspace.excluded(&dep.package)
                && workspace.get(&dep.package).is_some()
                && names.insert(dep.package.clone())
            {
                pending.push(dep.package.clone());
            }
        }
    }
    names
}
