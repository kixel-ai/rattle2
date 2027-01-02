//! One directory policy for checkouts, release inputs and pinned Git trees.

use crate::{CratePattern, crates_dir, normalize_name};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

type Result<T> = std::result::Result<T, String>;

/// The source directories of a crate. These cannot contain other crates.
pub const PARTS: [&str; 4] = ["src", "specs", "lemmas", "proofs"];

impl<Pin> crate::Root<Pin> {
    /// Source folders by module name, for compilers reading a checkout.
    pub fn crate_paths(&self, root: &Path) -> Result<BTreeMap<String, PathBuf>> {
        let patterns = CratePattern::parse_all(&self.crates)?;
        let paths = discover(root, &patterns, &self.skipped)?;
        Ok(index_crates(paths)?
            .into_iter()
            .map(|(name, path)| (name, root.join(path)))
            .collect())
    }
}

impl CratePattern {
    pub fn parse_all(patterns: &[String]) -> Result<Vec<Self>> {
        patterns.iter().map(|text| Self::parse(text)).collect()
    }

    /// Whether this path is a root or lies below one.
    pub fn contains(&self, path: &str) -> bool {
        ancestors(path).any(|candidate| self.matches(candidate))
    }

    /// Possible paths for a dependency missing from the checkout index. An
    /// exact root may be the crate itself or the directory containing it.
    pub fn candidates(&self, name: &str) -> impl Iterator<Item = String> {
        let paths = match self {
            Self::Exact(path) => [
                (normalize_name(path).as_deref() == Ok(name)).then(|| path.clone()),
                Some(join(path, name)),
            ],
            Self::Glob { parent, .. } => {
                let path = join(parent, name);
                [self.matches(&path).then_some(path), None]
            }
        };
        paths.into_iter().flatten()
    }
}

/// Whether a repository skips this folder, or one that it is in.
pub fn is_skipped(path: &str, skipped: &BTreeSet<String>) -> bool {
    ancestors(path).any(|it| skipped.contains(it))
}

fn ancestors(path: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(Some(path), |p| p.rsplit_once('/').map(|(parent, _)| parent))
}

fn join(parent: &str, name: &str) -> String {
    if parent.is_empty() {
        name.to_owned()
    } else {
        format!("{parent}/{name}")
    }
}

/// Adapt historical commits only. Keep current manifests strict.
pub fn adapt_crates(root: &mut toml::Table) -> Result<()> {
    let legacy = match (root.remove("crates-dir"), root.remove("crates_dir")) {
        (Some(_), Some(_)) => return Err("it has both `crates-dir` and `crates_dir`".into()),
        (None, None) if root.contains_key("crates") => return Ok(()),
        (None, None) => crates_dir(),
        _ if root.contains_key("crates") => {
            return Err("it has both a legacy crates key and `crates`".into());
        }
        (Some(value), None) | (None, Some(value)) => value
            .as_str()
            .ok_or("legacy crates-dir isn't a string")?
            .to_owned(),
    };
    let base = if legacy == "." {
        ""
    } else {
        if !matches!(CratePattern::parse(&legacy)?, CratePattern::Exact(_)) {
            return Err(format!("invalid legacy crates-dir {legacy:?}"));
        }
        &legacy
    };
    root.insert(
        "crates".into(),
        toml::Value::Array(vec![join(base, "*").into()]),
    );
    if let Some(skipped) = root.get_mut("skipped").and_then(toml::Value::as_array_mut) {
        for item in skipped {
            let path = item.as_str().ok_or("skipped path isn't a string")?;
            if !base.is_empty() && !path.starts_with(&format!("{base}/")) {
                *item = join(base, path).into();
            }
        }
    }
    Ok(())
}

fn visible(name: &str, in_crate: bool) -> bool {
    !name.starts_with('.') && name != "target" && !(in_crate && PARTS.contains(&name))
}

fn children(root: &Path, parent: &str, in_crate: bool) -> Result<Vec<String>> {
    let path = root.join(parent);
    let failed = |error| format!("can't read {}: {error}", path.display());
    let mut found = Vec::new();
    for entry in fs::read_dir(&path).map_err(failed)? {
        let entry = entry.map_err(failed)?;
        if entry.file_type().map_err(failed)?.is_dir()
            && let Some(name) = entry.file_name().to_str()
            && visible(name, in_crate)
        {
            found.push(join(parent, name));
        }
    }
    Ok(found)
}

/// Discover every crate once, including nested ones, in repository-relative path order.
pub fn discover(
    root: &Path,
    patterns: &[CratePattern],
    skipped: &BTreeSet<String>,
) -> Result<BTreeSet<String>> {
    let mut pending = BTreeSet::new();
    for pattern in patterns {
        match pattern {
            CratePattern::Exact(path) => {
                if !root.join(path).is_dir() {
                    return Err(format!("crate root {path:?} is not a directory"));
                }
                pending.insert(path.clone());
            }
            CratePattern::Glob { parent, .. } => {
                if !root.join(parent).is_dir() {
                    return Err(format!("crate root parent {parent:?} is not a directory"));
                }
                pending.extend(
                    children(root, parent, false)?
                        .into_iter()
                        .filter(|path| pattern.matches(path)),
                );
            }
        }
    }
    let mut found = BTreeSet::new();
    while let Some(path) = pending.pop_first() {
        if is_skipped(&path, skipped) {
            continue;
        }
        let folder = root.join(&path);
        let is_crate = folder.join("snek.toml").is_file();
        if !is_crate && folder.join("proofs").exists() {
            return Err(format!("{path} has proofs and no snek.toml"));
        }
        pending.extend(children(root, &path, is_crate)?);
        if is_crate {
            found.insert(path);
        }
    }
    Ok(found)
}

/// The same paths in a Git tree, without reading an untrusted checkout.
pub fn discover_tree<'a>(
    files: impl Iterator<Item = &'a String>,
    patterns: &[CratePattern],
    skipped: &BTreeSet<String>,
) -> Result<BTreeMap<String, String>> {
    let folders: BTreeSet<_> = files
        .filter_map(|path| path.strip_suffix("/snek.toml"))
        .collect();
    let selected = folders.iter().copied().filter(|folder| {
        for path in ancestors(folder) {
            if patterns.iter().any(|pattern| pattern.matches(path)) {
                return !is_skipped(path, skipped);
            }
            let Some((parent, name)) = path.rsplit_once('/') else {
                break;
            };
            if skipped.contains(path) || !visible(name, folders.contains(parent)) {
                break;
            }
        }
        false
    });
    index_crates(selected.map(str::to_owned))
}

/// Resolve module names without guessing which of two paths a dependency meant.
pub fn index_crates(paths: impl IntoIterator<Item = String>) -> Result<BTreeMap<String, String>> {
    let mut found = BTreeMap::new();
    for path in paths {
        let name = normalize_name(&path)?;
        if let Some(other) = found.insert(name.clone(), path.clone()) {
            return Err(format!("{other} and {path} are both `{name}`"));
        }
    }
    Ok(found)
}
