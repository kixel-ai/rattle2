//! Writes a whole crate's sources from the `mir2rs.toml` beside them, and hashes of what they came from.

use crate::emit::{self, Request};
use crate::{LINTS, RUNTIME, interface, parse, types::Types};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

type Result<T> = std::result::Result<T, String>;

/// `mir2rs.toml`. `rattle/mir.sh` reads it too.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct Config {
    /// A folder with `program.mir`, `interface.txt` and `sources.sha256`.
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

/// This translator's own source.
const TRANSLATOR: [&str; 12] = [
    include_str!("body.rs"),
    include_str!("boundary.rs"),
    include_str!("config.rs"),
    include_str!("emit.rs"),
    include_str!("interface.rs"),
    include_str!("layout.rs"),
    include_str!("lib.rs"),
    include_str!("ops.rs"),
    include_str!("parse.rs"),
    include_str!("surface.rs"),
    include_str!("syntax.rs"),
    include_str!("types.rs"),
];

/// The files that the crate of this `mir2rs.toml` should have.
pub fn generate(config: &Path) -> Result<Vec<(PathBuf, String)>> {
    let folder = config.parent().ok_or("the config has no folder")?;
    let own: Config =
        toml::from_str(&read(config)?).map_err(|error| format!("{}: {error}", config.display()))?;
    let source = folder.join(&own.mir);
    let sources = read(&source.join("sources.sha256"))?;
    let mir = read(&source.join("program.mir"))?;
    let interface_text = read(&source.join("interface.txt"))?;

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
        },
    )?;

    let library = format!(
        "//! `{name}`, which `mir2rs` translated from MIR that Rattle proved. Only tests check the translation.\n\n\
         #[rustfmt::skip]\nmod api;\n#[rustfmt::skip]\nmod mir;\n\
         #[allow(dead_code, improper_ctypes_definitions, unused_imports, unused_macros, reason = \"no crate needs all of it\")]\n\
         #[rustfmt::skip]\nmod rt;\n\npub use api::*;\n"
    );
    let api = format!(
        "// Written by mir2rs. Don't edit it.\n{LINTS}\nuse crate::mir::{{self, *}};\nuse crate::rt;\n\n{}",
        output.library.trim_end()
    ) + "\n";
    let files = [
        ("src/api.rs", api),
        ("src/lib.rs", library),
        ("src/mir.rs", crate::module(&output.mir)),
        ("src/rt.rs", RUNTIME.to_string()),
    ];
    let hashes = [
        ("source", hash(&[&sources])),
        ("mir", hash(&[&mir, &interface_text])),
        ("translator", hash(&TRANSLATOR)),
        ("output", hash(&files.each_ref().map(|it| it.1.as_str()))),
    ];
    let hashes: String = hashes
        .iter()
        .map(|(name, hash)| format!("{hash}  {name}\n"))
        .collect();
    let mut all: Vec<(PathBuf, String)> = Vec::new();
    for (path, text) in files.into_iter().chain([("hashes.txt", hashes)]) {
        all.push((folder.join(path), text));
    }
    Ok(all)
}

pub fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).map_err(|error| format!("can't read {}: {error}", path.display()))
}

fn hash(texts: &[&str]) -> String {
    let mut hash = Sha256::new();
    for text in texts {
        hash.update(text.len().to_le_bytes());
        hash.update(text);
    }
    hash.finalize()
        .iter()
        .map(|it| format!("{it:02x}"))
        .collect()
}
