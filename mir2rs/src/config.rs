//! Writes a whole crate's Rust from the `[rs]` of its `snek.toml`.

use crate::emit::Goal;
use crate::{DOC_LINTS, LINTS, runtime};
use rattle_ir::pkg::VerifiedPackage;
use rattle_ir::proof::{self, HASH, read};
use rattle_lower::library::Library;
use rattle_lower::library::LibraryModules;
use rattle_lower::stand_ins::{AXIOMS, CONDITIONAL};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[cfg(test)]
mod test;

type Result<T> = std::result::Result<T, String>;

use rattle_lower::library::config::{of, rattle, root};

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
    println!("cargo::rustc-check-cfg=cfg(mir2rs_scalar)");
    println!("cargo::rustc-check-cfg=cfg(mir2rs_test_sets)");
    let variable = |name: &str| std::env::var_os(name).ok_or(format!("Cargo sets no {name}"));
    let run = || -> Result<()> {
        let package = variable("CARGO_PKG_NAME")?;
        let package = package.to_str().ok_or("the package's name isn't UTF-8")?;
        let here = PathBuf::from(variable("CARGO_MANIFEST_DIR")?);
        let folder = find(&here, package)?;
        // It may name the folder.
        println!("cargo::rerun-if-changed={}", here.join(CARGO).display());
        // Its `crates-dir` says where that is.
        let config = root(&here)?.join("snek.toml");
        println!("cargo::rerun-if-changed={}", config.display());
        // Cargo itself runs a build script again when the translator changes.
        for input in ["snek.toml", HASH] {
            println!("cargo::rerun-if-changed={}", folder.join(input).display());
        }
        // Cargo would run it each time for one that isn't there. The build fails without one that has to be.
        let axioms = folder.join(AXIOMS);
        if axioms.exists() {
            println!("cargo::rerun-if-changed={}", axioms.display());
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
    let files = proof::load(folder).and_then(|it| generate(it, goal, exports));
    let files = files.map_err(|error| format!("{}: {error}", folder.display()))?;
    let names = files.each_ref().map(|(name, _)| *name);
    for (name, text) in files {
        let path = out.join(name);
        std::fs::write(&path, text)
            .map_err(|error| format!("can't write {}: {error}", path.display()))?;
    }
    Ok(names)
}

/// Generate from the same folder whose committed hash authenticated this package.
pub fn generate(
    package: VerifiedPackage,
    goal: Goal,
    exports: Option<&[String]>,
) -> Result<[(&'static str, String); 6]> {
    files(&Library::of_crate(package, exports)?, goal)
}
/// The names and the text of the files of a library's Rust.
pub fn files(own: &Library, goal: Goal) -> Result<[(&'static str, String); 6]> {
    let unit = own
        .lower(&[rattle_lower::mono::RuntimeHook::HasKept])?
        .finalize()?;
    let output = crate::emit::emit(
        &unit,
        &crate::emit::Request {
            interface: own.interface(),
            stand_ins: own.stand_ins(),
            modules: own.modules(),
            entries: &[],
            goal,
        },
    )?;
    // Rattle proved the MIR against its own crates, so their contracts are all that it says of the Rust in their place.
    let mut trust = String::new();
    for (of, module) in own.stand_ins() {
        trust += &format!(
            "// {CONDITIONAL}: `::{module}` runs in the place of the crate `{of}`, and only tests say that it keeps its contracts.\n"
        );
    }
    let library = format!(
        "// Written by mir2rs. Don't edit it.\n\
         // Rattle proved the MIR that this is made of, for a 64-bit `core` and `alloc`. mir2rs and rustc are only tested.\n{trust}\
         mod api;\nmod mir;\n\
         #[allow(dead_code, improper_ctypes_definitions, unused_imports, unused_macros)]\n\
         mod rt;\n\
         #[allow(dead_code, unused_unsafe)]\n\
         mod simd;\n\npub use api::*;\n"
    );
    // Each module has its own.
    let uses = match own.modules() {
        LibraryModules::Root(_) => "use crate::mir::{self, *};\nuse crate::rt;\n\n",
        _ => "",
    };
    let api = format!(
        "// Written by mir2rs. Don't edit it.\n{trust}{LINTS}{DOC_LINTS}\n{uses}{}\n",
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
