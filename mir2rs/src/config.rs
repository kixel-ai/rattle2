//! Writes a whole crate's Rust from the `[rs]` of its `snek.toml`.

use crate::emit::Goal;
use crate::library::Library;
use crate::modules::Module;
use crate::{DOC_LINTS, LINTS, runtime};
use rattle_ir::pkg::Package;
use rattle_ir::proof::{self, HASH, read};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[cfg(test)]
mod test;

type Result<T> = std::result::Result<T, String>;

/// A crate's `snek.toml`. `snek` has the rest of it, and refuses a key that it doesn't know.
#[derive(Debug, Deserialize)]
struct Manifest {
    rs: Option<Config>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Config {
    /// The name of its package, if that isn't its folder's.
    package: Option<String>,
    /// The functions that safe Rust can call. The first is of the crate itself, and the others may be of crates that it uses.
    pub exports: Vec<String>,
    /// Those that a file in `mir/` has the interpreter's answers of.
    #[serde(default)]
    pub interpreted: Vec<String>,
    /// The Rust module that takes the place of a Rattle crate.
    #[serde(default)]
    pub stand_ins: BTreeMap<String, String>,
    /// Whether each export that reaches a vector is compiled a second time for AVX2 and FMA, with all that it calls.
    #[serde(default)]
    pub avx2: bool,
}

const CARGO: &str = "Cargo.toml";

/// What we read of the `Cargo.toml` of a package whose build script calls [`build`].
#[derive(Deserialize)]
struct Cargo {
    package: CargoPackage,
}

#[derive(Deserialize)]
struct CargoPackage {
    #[serde(default)]
    metadata: Metadata,
}

#[derive(Default, Deserialize)]
struct Metadata {
    /// The folder in rattle/ of its crate, if that isn't the package's name.
    rattle: Option<String>,
}

/// Has the build script of a package in this repository write the crate of that name to `OUT_DIR`, whose `lib.rs` the package
/// includes. This build script owns the regular files in that directory, including any left from older translations.
pub fn build() -> ExitCode {
    let variable = |name: &str| std::env::var_os(name).ok_or(format!("Cargo sets no {name}"));
    let run = || -> Result<()> {
        let package = variable("CARGO_PKG_NAME")?;
        let package = package.to_str().ok_or("the package's name isn't UTF-8")?;
        let here = PathBuf::from(variable("CARGO_MANIFEST_DIR")?);
        let folder = find(&here, package)?;
        // It may name the folder.
        println!("cargo::rerun-if-changed={}", here.join(CARGO).display());
        // Its `crates_dir` says where that is.
        let config = root(&here)?.join("snek.toml");
        println!("cargo::rerun-if-changed={}", config.display());
        // Cargo itself runs a build script again when the translator changes.
        for input in ["snek.toml", HASH] {
            println!("cargo::rerun-if-changed={}", folder.join(input).display());
        }
        // The package isn't one of them: its hash is in `HASH`, and `snek` gives it a new time whenever it is used.
        println!("cargo::rerun-if-env-changed=XDG_CACHE_HOME");
        // The crate's own level, not that of its build script.
        let goal = match variable("OPT_LEVEL")?.to_str() {
            Some("s" | "z") => Goal::Size,
            _ => Goal::Speed,
        };
        let out = PathBuf::from(variable("OUT_DIR")?);
        let names = write_crate(&folder, &out, goal, None)?;
        // Cargo reuses OUT_DIR, and snek checks the entire directory against the translation.
        let failed = |error| format!("can't read {}: {error}", out.display());
        for entry in std::fs::read_dir(&out).map_err(failed)? {
            let entry = entry.map_err(failed)?;
            let name = entry.file_name();
            if entry.file_type().map_err(failed)?.is_file()
                && !names.iter().any(|generated| name == *generated)
            {
                std::fs::remove_file(entry.path())
                    .map_err(|error| format!("can't remove {}: {error}", entry.path().display()))?;
            }
        }
        Ok(())
    };
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

/// The `snek.toml` at a repository's root, of which `snek` has the rest.
#[derive(Debug, Deserialize)]
struct Root {
    crates_dir: Option<PathBuf>,
}

/// The root of the repository that has this folder, which isn't a proven crate's.
fn root(here: &Path) -> Result<&Path> {
    let root = here.ancestors().find(|it| it.join("snek.toml").exists());
    Ok(root.ok_or("no folder above it has a snek.toml")?)
}

/// The folder of the proven crates in the repository that has this one.
pub fn rattle(here: &Path) -> Result<PathBuf> {
    let root = root(here)?;
    let config = root.join("snek.toml");
    let own: Root = toml::from_str(&read(&config)?)
        .map_err(|error| format!("{}: {error}", config.display()))?;
    Ok(root.join(own.crates_dir.unwrap_or_else(|| "rattle".into())))
}

/// The `[rs]` of the crate in this folder.
pub fn of(folder: &Path) -> Result<Option<Config>> {
    Ok(parse_config(&folder.join("snek.toml"))?.rs)
}

/// The folders of all crates that have a `snek.toml`.
fn crates(rattle: &Path) -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    // The deepest are in a folder of another crate.
    let mut folders = subfolders(rattle)?;
    while let Some(folder) = folders.pop() {
        let config = folder.join("snek.toml");
        if !config.exists() {
            continue;
        }
        folders.extend(subfolders(&folder)?);
        found.push(folder);
    }
    Ok(found)
}

/// The folder of the crate of this name, which has to be one of ours.
pub fn named(rattle: &Path, name: &str) -> Result<PathBuf> {
    let mut found = crates(rattle)?;
    found.retain(|it| it.file_name().is_some_and(|it| it == name));
    match <[PathBuf; 1]>::try_from(found) {
        Ok([it]) => Ok(it),
        Err(found) => Err(format!("{} crates are called `{name}`", found.len())),
    }
}

/// The folder of the crate whose Rust is this package, which is in the folder `here`. It has the package's name, or the package
/// says which it is. This reads no other crate: `snek` refuses two for one package.
fn find(here: &Path, package: &str) -> Result<PathBuf> {
    let cargo = here.join(CARGO);
    let own: Cargo =
        toml::from_str(&read(&cargo)?).map_err(|error| format!("{}: {error}", cargo.display()))?;
    let name = own.package.metadata.rattle;
    let folder = rattle(here)?.join(name.as_deref().unwrap_or(package));
    let failed = |error: String| {
        format!(
            "{error}: `package.metadata.rattle` in {} has to name the folder in rattle/ whose [rs] is for `{package}`, if that isn't the package's name",
            cargo.display()
        )
    };
    let rs = of(&folder).map_err(failed)?;
    let rs = rs.ok_or_else(|| failed(format!("{} has no [rs]", folder.display())))?;
    let its = rs.package.as_deref();
    match its.or(folder.file_name().and_then(|it| it.to_str())) {
        Some(it) if it == package => Ok(folder),
        _ => Err(failed(format!(
            "{} is for another package",
            folder.display()
        ))),
    }
}

fn subfolders(folder: &Path) -> Result<Vec<PathBuf>> {
    let failed = |error| format!("can't read {}: {error}", folder.display());
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).map_err(failed)? {
        let entry = entry.map_err(failed)?;
        if entry.file_type().map_err(failed)?.is_dir() {
            found.push(entry.path());
        }
    }
    Ok(found)
}

/// Beside `mir.rs`, where each of its lines is from, as [`crate::Map`] reads it.
pub const MAP: &str = "mir.map";

/// Writes the files of [`generate`] for the crate in this folder, whose package [`proof::package`] has.
/// Leaves other files in `out` alone.
pub fn write(folder: &Path, out: &Path, goal: Goal, exports: Option<&[String]>) -> Result<()> {
    write_crate(folder, out, goal, exports).map(|_| ())
}

fn write_crate(
    folder: &Path,
    out: &Path,
    goal: Goal,
    exports: Option<&[String]>,
) -> Result<[&'static str; 6]> {
    let files = proof::package(folder).and_then(|it| generate(folder, it, goal, exports));
    let files = files.map_err(|error| format!("{}: {error}", folder.display()))?;
    let names = files.each_ref().map(|(name, _)| *name);
    for (name, text) in files {
        let path = out.join(name);
        std::fs::write(&path, text)
            .map_err(|error| format!("can't write {}: {error}", path.display()))?;
    }
    Ok(names)
}

fn parse_config(config: &Path) -> Result<Manifest> {
    toml::from_str(&read(config)?).map_err(|error| format!("{}: {error}", config.display()))
}

/// The names and the text of the files that the Rust of this folder's crate has, if this is its package. Safe Rust can call these
/// exports, or those of its `snek.toml`.
pub fn generate(
    folder: &Path,
    package: Package,
    goal: Goal,
    exports: Option<&[String]>,
) -> Result<[(&'static str, String); 6]> {
    files(&Library::of_crate(folder, package, exports)?, goal)
}

/// The names and the text of the files of a library's Rust.
pub fn files(own: &Library, goal: Goal) -> Result<[(&'static str, String); 6]> {
    let output = own.emit(goal)?;
    let library = "// Written by mir2rs. Don't edit it.\n\
         // Rattle proved the MIR that this is made of, for a 64-bit `core` and `alloc`. mir2rs and rustc are only tested.\n\
         mod api;\nmod mir;\n\
         #[allow(dead_code, improper_ctypes_definitions, unexpected_cfgs, unused_imports, unused_macros, reason = \"no crate needs all of it, and none declares `mir2rs_scalar`\")]\n\
         mod rt;\n\
         #[allow(dead_code, unexpected_cfgs, unused_unsafe, reason = \"no crate needs all of it, and none declares `mir2rs_scalar`\")]\n\
         mod simd;\n\npub use api::*;\n"
        .to_owned();
    // Each module has its own.
    let uses = match own.modules[..] {
        [Module { name: None, .. }] => "use crate::mir::{self, *};\nuse crate::rt;\n\n",
        _ => "",
    };
    // Its own tests turn this feature on, and nobody else should. It is here for the lints, as only a module around this `cfg` can
    // allow that a crate doesn't declare it.
    let sets = match own.avx2 {
        true => "\n#[cfg(feature = \"sets\")]\npub use crate::simd::allow_avx2;\n",
        false => "",
    };
    let api = format!(
        "// Written by mir2rs. Don't edit it.\n{LINTS}{DOC_LINTS}\n{uses}{}\n{sets}",
        output.library.trim_end()
    );
    let [(rt, rt_text), (simd, simd_text)] = runtime();
    Ok([
        ("api.rs", api),
        ("lib.rs", library),
        ("mir.rs", crate::module(&output.mir)),
        // The items come last.
        (
            MAP,
            output.map.after(crate::module("").lines().count()).text(),
        ),
        (rt, rt_text),
        (simd, simd_text),
    ])
}
