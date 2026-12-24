//! Writes a whole crate's Rust from its `mir2rs.toml`.

use crate::emit::{self, Goal, Request};
use crate::{DOC_LINTS, LINTS, interface, parse, runtime, types::Types};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

type Result<T> = std::result::Result<T, String>;

/// `mir2rs.toml`. `snek` reads it too.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct Config {
    /// A folder with `program.mir` and `interface.txt`.
    mir: PathBuf,
    /// The functions that safe Rust can call.
    exports: Vec<String>,
    /// The functions that Rattle's interpreter runs for the tests.
    #[serde(default, rename = "interpreted")]
    _interpreted: Vec<String>,
    /// The functions in `shown.mir`.
    #[serde(default, rename = "shown")]
    _shown: Vec<String>,
    /// The Rust module that takes the place of a Rattle crate.
    #[serde(default)]
    stand_ins: BTreeMap<String, String>,
}

/// Has `build.rs` write the crate of the `mir2rs.toml` beside it to `OUT_DIR`, whose `lib.rs` the crate includes.
pub fn build() -> ExitCode {
    let variable = |name: &str| std::env::var_os(name).ok_or(format!("Cargo sets no {name}"));
    let run = || {
        let config = Path::new(&variable("CARGO_MANIFEST_DIR")?).join("mir2rs.toml");
        #[cfg(feature = "planted")]
        println!("cargo::rerun-if-env-changed={}", crate::planted::VARIABLE);
        // Cargo itself runs a build script again when the translator changes.
        println!("cargo::rerun-if-changed={}", config.display());
        for input in inputs(&config, &parse_config(&config)?)? {
            println!("cargo::rerun-if-changed={}", input.display());
        }
        // The crate's own level, not that of its build script.
        let goal = match variable("OPT_LEVEL")?.to_str() {
            Some("s" | "z") => Goal::Size,
            _ => Goal::Speed,
        };
        write(&config, Path::new(&variable("OUT_DIR")?), goal)
    };
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Writes the files of [`generate`] to this folder.
pub fn write(config: &Path, folder: &Path, goal: Goal) -> Result<()> {
    let files = generate(config, goal).map_err(|error| format!("{}: {error}", config.display()))?;
    for (name, text) in files {
        let path = folder.join(name);
        std::fs::write(&path, text)
            .map_err(|error| format!("can't write {}: {error}", path.display()))?;
    }
    Ok(())
}

fn parse_config(config: &Path) -> Result<Config> {
    toml::from_str(&read(config)?).map_err(|error| format!("{}: {error}", config.display()))
}

/// The MIR and the interface.
fn inputs(config: &Path, own: &Config) -> Result<[PathBuf; 2]> {
    let folder = config.parent().ok_or("the config has no folder")?;
    Ok(["program.mir", "interface.txt"].map(|it| folder.join(&own.mir).join(it)))
}

/// The names and the text of the files that the crate of this `mir2rs.toml` has.
pub fn generate(config: &Path, goal: Goal) -> Result<[(&'static str, String); 5]> {
    let own = parse_config(config)?;
    let [mir, interface_text] = inputs(config, &own)?.map(|it| read(&it));
    let (mir, interface_text) = (mir?, interface_text?);

    let first = own.exports.first().ok_or("the config has no exports")?;
    let (name, _) = first
        .split_once("::")
        .ok_or("an export has to be a path that starts at its crate")?;
    let interface = interface::parse(name, &interface_text)?;
    let program = parse::parse(&mir)?;
    let output = emit::emit(
        &mut Types::new(&program),
        &Request {
            interface: &interface,
            stand_ins: &own.stand_ins,
            exports: &own.exports,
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
