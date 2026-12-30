//! Compile an app's crates together, with one copy of the standard library.

use crate::repo::Repo;
use anyhow::{Context, Result, anyhow, bail, ensure};
use clap::Args;
use mir2llvm::web::{Built, Level, Source};
use rattle_ir::proof;
use rattle_lower::library::{Library, MANIFEST};
use snek::manifest::Manifest;
use std::fs;
use std::path::{Path, PathBuf};

#[cfg(test)]
mod test;

#[derive(Args)]
pub struct Task {
    /// Crates whose values can pass between them without copying, or the one folder of a library of several, whose library.toml says
    /// what each exports
    #[arg(required = true, value_name = "CRATE")]
    crates: Vec<String>,
    /// Include interpreter harnesses and cases modules for replay
    #[arg(long)]
    include_tests: bool,
    /// Optimize for the smallest package instead of speed
    #[arg(long)]
    size: bool,
    /// Destination for index.wasm, index.json, index.mjs, shared.mjs, index.d.ts and index.d.mts
    #[arg(long, value_name = "FOLDER", default_value = ".tmp/js")]
    out: PathBuf,
}

pub fn run(task: Task) -> Result<()> {
    let repo = Repo::find()?;
    let manifest = repo.manifest()?;
    let library = library(&repo.root, &task)?;
    let crates = library
        .as_ref()
        .map_or(task.crates.as_slice(), |it| it.crates());
    let folders: Vec<_> = crates
        .iter()
        .map(|name| manifest.folder(name).map(str::to_owned))
        .collect::<std::result::Result<_, _>>()?;
    let needs_external = folders
        .iter()
        .flat_map(|it| manifest.chain(it).into_iter().flatten())
        .any(|it| manifest.outside(&it).is_some());
    let (manifest, externals) = if needs_external {
        crate::external::resolve(manifest, &crate::caches()?.join("snek"), &[])?
    } else {
        (manifest, crate::external::Externals::default())
    };
    let place = |folder: &str| {
        externals
            .place(folder)
            .map(Path::to_path_buf)
            .unwrap_or_else(|| repo.folder(folder))
    };
    let source = if let Some(library) = library {
        for folder in folders {
            verify_sources(&repo, &externals, &place(&folder))?;
        }
        let exports = library_exports(&library);
        Source::new(library.into_package(), exports, manifest.model_only())
    } else {
        let mut sources = Vec::new();
        for folder in folders {
            let path = place(&folder);
            let exports = exports(&manifest, &folder, task.include_tests)?;
            verify_sources(&repo, &externals, &path)?;
            let package = proof::package(&path).map_err(|it| anyhow!(it))?;
            let source = Source::new(package, exports, manifest.model_only());
            sources.push(source.map_err(|it| anyhow!(it))?);
        }
        Source::join(sources)
    };
    let source = source.map_err(|it| anyhow!(it))?;
    let level = if task.size { Level::Size } else { Level::Speed };
    let work = tempfile::tempdir().context("can't create a web build folder")?;
    Built::new(&source, "", level, work.path())
        .map_err(|it| anyhow!(it))?
        .write(&task.out)
        .map_err(|it| anyhow!(it))
}

/// The library of several crates whose folder the task names, if it names one.
fn library(root: &Path, task: &Task) -> Result<Option<Library>> {
    let is_library = |it: &&String| root.join(it).join(MANIFEST).exists();
    let Some(name) = task.crates.iter().find(is_library) else {
        return Ok(None);
    };
    ensure!(
        task.crates.len() == 1 && !task.include_tests,
        "{name} is a library, so it has to be alone and without --include-tests"
    );
    let library = Library::read(&root.join(name)).map_err(|it| anyhow!(it))?;
    Ok(Some(library))
}

/// What the library's `library.toml` picks of each crate. JavaScript has each below its crate's name, not its module's, as in Node's
/// package.
fn library_exports(library: &Library) -> Vec<String> {
    let modules = library.modules().iter();
    modules.flat_map(|it| it.exports.iter().cloned()).collect()
}

fn exports(manifest: &Manifest, folder: &str, include_tests: bool) -> Result<Vec<String>> {
    if let Some(rs) = manifest.rs(folder) {
        let mut exports = rs.exports.clone();
        if !include_tests {
            exports.retain(|path| {
                !rs.interpreted.iter().any(|it| it == path)
                    && (manifest.js(folder).is_some() || !path.contains("::cases::"))
            });
            ensure!(
                !exports.is_empty(),
                "{} has only test exports, use --include-tests",
                manifest.path(folder)
            );
        }
        return Ok(exports);
    }
    if let Some(js) = manifest.js(folder)
        && !js.exports.is_empty()
    {
        return Ok(js.exports.keys().cloned().collect());
    }
    bail!(
        "{} has no exports in an [rs] or a [js]",
        manifest.path(folder)
    )
}

/// Read and verify the .rt files named by a package's proof. The names may point at files in the
/// checkout, at a crate bundled by snek, or at a pinned external checkout.
fn verify_sources(
    repo: &Repo,
    externals: &crate::external::Externals,
    folder: &Path,
) -> Result<()> {
    let hashes = folder.join("mir/sources.sha256");
    let all =
        fs::read_to_string(&hashes).with_context(|| format!("can't read {}", hashes.display()))?;
    for line in all.lines() {
        let (hash, path) = line
            .split_once("  ")
            .with_context(|| format!("{} has the line {}", hashes.display(), line))?;
        if !path.ends_with(".rt") {
            continue;
        }
        let bytes = source_file(repo, externals, path)?;
        ensure!(
            proof::hash_of(&bytes) == hash,
            "{path} isn't what the proof of its MIR read"
        );
        std::str::from_utf8(&bytes).with_context(|| format!("{path} isn't UTF-8"))?;
    }
    Ok(())
}

fn source_file(repo: &Repo, externals: &crate::external::Externals, path: &str) -> Result<Vec<u8>> {
    if let Some((commit, inside)) = path.split_once(':')
        && commit.len() == 40
        && commit.bytes().all(|it| it.is_ascii_hexdigit())
        && let Some(bytes) = externals.source(commit, inside)?
    {
        return Ok(bytes);
    }
    let candidate = repo.root.join(path);
    if candidate.is_file() {
        return fs::read(&candidate).with_context(|| format!("can't read {}", candidate.display()));
    }
    if let Some(bytes) = crate::bundle::file(path) {
        return Ok(bytes.to_vec());
    }
    bail!("there is no {path} in the checkout, its bundle or its pinned externals")
}
