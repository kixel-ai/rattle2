//! Check source freshness separately from the width requirements in the compiler interface.

use rattle_ir::pkg::Package;
use rattle_ir::proof;
use rattle_ir::types::{Result, Types};
use snek_manifest::Aliases;
use std::path::{Path, PathBuf};

/// The file with the hash of each source of a proof, by its path from the root of the repository.
const SOURCES: &str = "mir/sources.sha256";

/// Some proven crates, joined to one program.
#[derive(Clone, Debug)]
pub struct Source {
    pub(super) package: Package,
    /// The paths of the functions that JavaScript calls.
    pub(super) exports: Vec<String>,
    /// The crates whose bodies are only for proofs, any use of which is refused.
    pub(super) model_only: Vec<String>,
    /// What JavaScript calls the modules, from the crates' manifests.
    pub(super) aliases: Aliases,
}

impl Source {
    /// Verify the source hashes of this package before translating it for the web.
    pub fn read(folder: &Path, exports: Vec<String>) -> Result<Source> {
        let all = proof::read(&folder.join(SOURCES))?;
        let folder = std::path::absolute(folder).map_err(|it| it.to_string())?;
        let commits = proof::store()?.with_file_name("git");
        for line in all.lines() {
            let (hash, path) = line
                .split_once("  ")
                .ok_or_else(|| format!("{SOURCES} has the line `{line}`"))?;
            if !path.ends_with(".rt") {
                continue;
            }
            let text = proof::read(&place(&folder, &commits, path)?)?;
            if proof::hash_of(text.as_bytes()) != hash {
                return Err(format!("{path} isn't what the proof of its MIR read"));
            }
        }
        let model_only = rattle_lower::library::config::model_only(&folder)?;
        let aliases = rattle_lower::library::config::aliases(&folder)?;
        Source::new(proof::package(&folder)?, exports, model_only, aliases)
    }

    /// The compiler records width-sensitive constructs before constant folding erases them.
    /// `model_only` has the crates whose `snek.toml` says that.
    pub fn new(
        package: Package,
        exports: Vec<String>,
        model_only: Vec<String>,
        aliases: Aliases,
    ) -> Result<Source> {
        if let Some(flag) = package
            .interface
            .width_error(rattle_ir::layout::Abi::Narrow8)
        {
            return Err(format!(
                "no translation on wasm32 for 64-bit layout-sensitive code `{flag}`"
            ));
        }
        Ok(Source {
            package,
            exports,
            model_only,
            aliases,
        })
    }

    /// One of several, whose types and functions are then the same ones.
    pub fn join(all: Vec<Source>) -> Result<Source> {
        for it in &all {
            if !Types::new(&it.package.program).has_own_heap() {
                let name = &it.package.interface.name;
                return Err(format!(
                    "no translation for {name}, with an allocator of its own"
                ));
            }
        }
        let mut all = all.into_iter();
        let mut first = all.next().ok_or("no crate for a web package")?;
        for it in all {
            first.aliases = first.aliases.join(it.aliases)?;
            first.package.program.join(it.package.program)?;
            first.package.interface.join(it.package.interface)?;
            first.exports.extend(it.exports);
            first.model_only.extend(it.model_only);
        }
        first.exports.sort();
        first.exports.dedup();
        Ok(first)
    }
}

/// The file that a line of `sources.sha256` names: in the repository around this folder, or as `COMMIT:PATH` of another one, which `snek`
/// keeps in `commits`. The caller compares its hash.
pub(super) fn place(folder: &Path, commits: &Path, path: &str) -> Result<PathBuf> {
    if let Some((commit, inside)) = path.split_once(':') {
        let file = commits.join(commit).join(inside);
        return if file.is_file() {
            Ok(file)
        } else {
            Err(format!(
                "this host lacks {path}, of another repository; `snek fetch --sources {}` gets it",
                folder.file_name().unwrap_or_default().display()
            ))
        };
    }
    let mut roots = folder.ancestors().map(|it| it.join(path));
    let file = roots.find(|it| it.is_file());
    file.ok_or_else(|| format!("there is no {path}"))
}
