//! Compile an app's crates together, with one copy of the standard library.

use crate::repo::Repo;
use crate::tools_bundle::ToolsBundle;
use anyhow::{Context, Result, anyhow, ensure};
use clap::Args;
use mir2llvm::Features;
use mir2llvm::web::{Built, Level, Source, TOOLS};
use rattle_ir::proof;
use rattle_lower::library::{Library, MANIFEST, config};
use snek::manifest::Manifest;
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
    /// Destination for index.wasm, index.mjs, shared.mjs, index.d.ts and index.d.mts
    #[arg(long, value_name = "FOLDER", default_value = ".tmp/js")]
    out: PathBuf,
    /// Allow compiling stale MIR for local debugging.
    #[arg(long)]
    allow_stale_mir: bool,
    /// Refuse to download external Git repositories; require cached commits.
    #[arg(long)]
    offline: bool,
}

pub(crate) fn resolve_externals(
    manifest: Manifest,
    cache: &Path,
    folders: &[String],
    offline: bool,
) -> Result<(Manifest, crate::external::Externals)> {
    let needs_external = folders
        .iter()
        .flat_map(|it| manifest.declared(it).into_iter().flatten())
        .any(|it| manifest.outside(&it).is_some());
    if !needs_external {
        return Ok((manifest, crate::external::Externals::default()));
    }
    if offline {
        crate::external::resolve_cached(manifest, cache, folders)
    } else {
        crate::external::resolve_for(manifest, cache, folders, &[])
    }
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
    let (manifest, externals) =
        resolve_externals(manifest, &crate::cache()?, &folders, task.offline)?;
    let chains: Vec<_> = folders.iter().filter_map(|it| manifest.chain(it)).collect();
    let generated = crate::glue::among(&manifest, chains.iter().flatten().map(String::as_str));
    crate::glue::write_all(&repo, &manifest, &generated)?;
    if !task.allow_stale_mir {
        crate::ensure_named_fresh(&repo, &manifest, crates)?;
    }
    let place = |folder: &str| {
        externals
            .place(folder)
            .map(Path::to_path_buf)
            .unwrap_or_else(|| repo.folder(folder))
    };
    let source = if let Some(library) = library {
        let exports = library_exports(&library);
        let aliases = library.aliases().clone();
        Source::new(
            library.into_package(),
            exports,
            manifest.model_only(),
            aliases,
        )
    } else {
        let mut sources = Vec::new();
        for folder in folders {
            let path = place(&folder);
            let exports = exports(&manifest, &folder, task.include_tests)?;
            let package = proof::package(&path).map_err(|it| anyhow!(it))?;
            let aliases = config::aliases(&path).map_err(|it| anyhow!(it))?;
            let source = Source::new(package, exports, manifest.model_only(), aliases);
            sources.push(source.map_err(|it| anyhow!(it))?);
        }
        Source::join(sources)
    };
    let source = source.map_err(|it| anyhow!(it))?;
    let level = if task.size { Level::Size } else { Level::Speed };
    let tools = ToolsBundle::of(Some(manifest.root()), crate::cache()?);
    tools.ready(&TOOLS)?;
    let work = tempfile::tempdir().context("can't create a web build folder")?;
    Built::new(&source, Features::default(), level, work.path())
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
    let mut entries = manifest.entries();
    let entry = entries.find(|(it, _)| *it == folder).map(|it| it.1);
    let exports = entry.and_then(|it| it.web_exports(include_tests));
    let path = manifest.path(folder);
    let exports = exports.with_context(|| format!("{path} has no exports in an [rs] or a [js]"))?;
    ensure!(
        include_tests || !exports.is_empty(),
        "{path} has only test exports, use --include-tests"
    );
    Ok(exports)
}
