//! Writes a crate's module: `translate CRATE_FOLDER OUT [pure] [opt] [names] [described] [only=PATH]...`. `described` also writes
//! `OUT.json`, and functions for a test to make each value.

use mir2wasmgc::{Options, Source, describe, generate};
use std::path::Path;

fn main() -> Result<(), String> {
    let all: Vec<String> = std::env::args().skip(1).collect();
    let [folder, out, flags @ ..] = &all[..] else {
        return Err("it takes a crate's folder and a file".into());
    };
    let has = |name: &str| flags.iter().any(|it| it == name);
    let mut source = Source::read(Path::new(folder))?;
    let only: Vec<String> = flags
        .iter()
        .filter_map(|it| it.strip_prefix("only="))
        .map(str::to_string)
        .collect();
    if !only.is_empty() {
        source.exports = only;
    }
    let options = Options {
        is_pure: has("pure"),
        is_optimized: has("opt"),
        has_names: has("names"),
    };
    let write = |name: &str, bytes: Vec<u8>| {
        std::fs::write(name, bytes).map_err(|error| format!("can't write {name}: {error}"))
    };
    if has("described") {
        let (module, json) = describe(&source, options)?;
        write(&format!("{out}.json"), json.into_bytes())?;
        return write(out, module);
    }
    write(out, generate(&source, options)?)
}
