//! Writes a whole crate's Rust from the `[rs]` of its `snek.toml`.

use crate::emit::{self, Goal, Request};
use crate::{DOC_LINTS, LINTS, interface, parse, runtime, types::Types};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

type Result<T> = std::result::Result<T, String>;

/// A crate's `snek.toml`. `snek` has the rest of it, and refuses a key that it doesn't know.
#[derive(Debug, Deserialize)]
struct Manifest {
    rs: Option<Config>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Config {
    /// The name of its package, if that isn't its folder's.
    package: Option<String>,
    /// The functions that safe Rust can call. The first is of the crate itself, and the others may be of crates that it uses.
    exports: Vec<String>,
    /// The Rust module that takes the place of a Rattle crate.
    #[serde(default)]
    stand_ins: BTreeMap<String, String>,
}

/// Has the build script of a package in this repository write the crate of that name to `OUT_DIR`, whose `lib.rs` the package
/// includes.
pub fn build() -> ExitCode {
    let variable = |name: &str| std::env::var_os(name).ok_or(format!("Cargo sets no {name}"));
    let run = || {
        let package = variable("CARGO_PKG_NAME")?;
        let package = package.to_str().ok_or("the package's name isn't UTF-8")?;
        let here = PathBuf::from(variable("CARGO_MANIFEST_DIR")?);
        let root = here.ancestors().find(|it| it.join("snek.toml").exists());
        let root = root.ok_or("no folder above the package has a snek.toml")?;
        let folder = find(&root.join("rattle"), package)?;
        #[cfg(feature = "planted")]
        println!("cargo::rerun-if-env-changed={}", crate::planted::VARIABLE);
        // Cargo itself runs a build script again when the translator changes.
        for input in ["snek.toml", HASH, INTERFACE] {
            println!("cargo::rerun-if-changed={}", folder.join(input).display());
        }
        // The MIR isn't one of them: its hash is in `HASH`, and `snek` gives it a new time whenever it is used.
        println!("cargo::rerun-if-env-changed=XDG_CACHE_HOME");
        let own = parse_config(&folder.join("snek.toml"))?.rs;
        for used in own.iter().flat_map(|it| used(&folder, &it.exports)) {
            println!("cargo::rerun-if-changed={}", used.join(HASH).display());
            println!("cargo::rerun-if-changed={}", used.join(INTERFACE).display());
        }
        // The crate's own level, not that of its build script.
        let goal = match variable("OPT_LEVEL")?.to_str() {
            Some("s" | "z") => Goal::Size,
            _ => Goal::Speed,
        };
        write(&folder, Path::new(&variable("OUT_DIR")?), goal, None)
    };
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

/// The folders of the other crates that these exports are of.
fn used(folder: &Path, exports: &[String]) -> BTreeSet<PathBuf> {
    let mut crates = exports.iter().filter_map(|it| it.split("::").next());
    let own = crates.next();
    let others = crates.filter(|it| Some(*it) != own);
    others.map(|it| folder.with_file_name(it)).collect()
}

/// The folder of the crate whose Rust is this package.
fn find(rattle: &Path, package: &str) -> Result<PathBuf> {
    let mut found = Vec::new();
    // The deepest are in a folder of another crate.
    let mut folders = subfolders(rattle)?;
    while let Some(folder) = folders.pop() {
        let config = folder.join("snek.toml");
        if !config.exists() {
            continue;
        }
        folders.extend(subfolders(&folder)?);
        if let Some(rs) = parse_config(&config)?.rs {
            let own = folder.file_name().and_then(|it| it.to_str());
            if rs.package.as_deref().or(own) == Some(package) {
                found.push(folder);
            }
        }
    }
    match <[PathBuf; 1]>::try_from(found) {
        Ok([it]) => Ok(it),
        Err(found) => Err(format!(
            "{} crates in {} have a snek.toml whose [rs] is for the package `{package}`",
            found.len(),
            rattle.display()
        )),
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

const HASH: &str = "mir/program.sha256";
const INTERFACE: &str = "mir/interface.txt";

/// Where `snek` keeps the MIR of all checkouts.
pub fn store() -> Result<PathBuf> {
    let set = std::env::var_os("XDG_CACHE_HOME").filter(|it| !it.is_empty());
    let cache = match set {
        Some(it) => PathBuf::from(it),
        None => std::env::home_dir()
            .ok_or("this user has no home folder")?
            .join(".cache"),
    };
    Ok(cache.join("snek/mir"))
}

/// The hash that the folder has of this file from its proof.
fn committed(folder: &Path, file: &str) -> Result<String> {
    let path = folder.join(HASH);
    let text = read(&path)?;
    let mut lines = text.lines().filter_map(|it| it.split_once("  "));
    let hash = lines
        .find(|it| it.1 == file)
        .map(|it| it.0)
        .filter(|it| it.len() == 64 && it.bytes().all(|it| it.is_ascii_hexdigit()));
    let hash = hash.ok_or(format!("{} has no hash of {file}", path.display()))?;
    Ok(hash.to_owned())
}

fn hash_of(bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    hash.iter().map(|it| format!("{it:02x}")).collect()
}

/// Where the MIR of the crate in this folder is on this host if it is there, and its hash.
fn stored(folder: &Path) -> Result<(PathBuf, String)> {
    let hash = committed(folder, "program.mir")?;
    Ok((store()?.join(format!("{hash}.mir")), hash))
}

/// The MIR of the crate in this folder, which has the hash that the folder says.
pub fn mir(folder: &Path) -> Result<String> {
    let (path, hash) = stored(folder)?;
    let help = "`just fetch` gets it, or on x86-64 Linux `just mir` proves it";
    let bytes =
        std::fs::read(&path).map_err(|_| format!("this host lacks the MIR {hash}; {help}"))?;
    if hash_of(&bytes) != hash {
        return Err(format!("{} is damaged; {help}", path.display()));
    }
    String::from_utf8(bytes).map_err(|_| format!("{} isn't UTF-8", path.display()))
}

/// Fails if the interface is of another proof than the MIR.
fn check_interface(folder: &Path) -> Result<()> {
    if hash_of(read(&folder.join(INTERFACE))?.as_bytes()) == committed(folder, "interface.txt")? {
        return Ok(());
    }
    Err(format!(
        "{INTERFACE} didn't come with this MIR; on x86-64 Linux `just mir` writes both"
    ))
}

/// Writes the files of [`generate`] for the crate in this folder, whose MIR [`mir`] has.
pub fn write(folder: &Path, out: &Path, goal: Goal, exports: Option<&[String]>) -> Result<()> {
    let files = check_interface(folder)
        .and_then(|()| mir(folder))
        .and_then(|it| generate(folder, &it, goal, exports));
    for (name, text) in files.map_err(|error| format!("{}: {error}", folder.display()))? {
        let path = out.join(name);
        std::fs::write(&path, text)
            .map_err(|error| format!("can't write {}: {error}", path.display()))?;
    }
    Ok(())
}

fn parse_config(config: &Path) -> Result<Manifest> {
    toml::from_str(&read(config)?).map_err(|error| format!("{}: {error}", config.display()))
}

/// The names and the text of the files that the Rust of this folder's crate has, if this is its MIR. Safe Rust can call these
/// exports, or those of its `snek.toml`.
pub fn generate(
    folder: &Path,
    mir: &str,
    goal: Goal,
    exports: Option<&[String]>,
) -> Result<[(&'static str, String); 5]> {
    let own = parse_config(&folder.join("snek.toml"))?
        .rs
        .ok_or("its snek.toml has no [rs]")?;
    let interface_text = read(&folder.join(INTERFACE))?;

    let exports = exports.unwrap_or(&own.exports);
    let first = exports.first().ok_or("the config has no exports")?;
    let (name, _) = first
        .split_once("::")
        .ok_or("an export has to be a path that starts at its crate")?;
    let mut interface = interface::parse(name, &interface_text)?;
    // A crate's own interface has the types of others, but none of their functions.
    for used in used(folder, exports) {
        check_interface(&used).map_err(|error| format!("{}: {error}", used.display()))?;
        let other = interface::parse(name, &read(&used.join(INTERFACE))?)?;
        interface.functions.extend(other.functions);
        for (path, shape) in other.types {
            interface.types.entry(path).or_insert(shape);
        }
    }
    let program = parse::parse(mir)?;
    let output = emit::emit(
        &mut Types::new(&program),
        &Request {
            interface: &interface,
            stand_ins: &own.stand_ins,
            exports,
            entries: &[],
            goal,
        },
    )?;

    let library = "// Written by mir2rs. Don't edit it.\n\
         mod api;\nmod mir;\n\
         #[allow(dead_code, improper_ctypes_definitions, unused_imports, unused_macros, reason = \"no crate needs all of it\")]\n\
         mod rt;\n\
         #[allow(dead_code, unexpected_cfgs, unused_unsafe, reason = \"no crate needs all of it, and none declares `mir2rs_scalar`\")]\n\
         mod simd;\n\npub use api::*;\n";
    let api = format!(
        "// Written by mir2rs. Don't edit it.\n{LINTS}{DOC_LINTS}\nuse crate::mir::{{self, *}};\nuse crate::rt;\n\n{}",
        output.library.trim_end()
    ) + "\n";
    let [(rt, rt_text), (simd, simd_text)] = runtime();
    Ok([
        ("api.rs", api),
        ("lib.rs", library.to_string()),
        ("mir.rs", crate::module(&output.mir)),
        (rt, rt_text),
        (simd, simd_text),
    ])
}

fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).map_err(|error| format!("can't read {}: {error}", path.display()))
}
