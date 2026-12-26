//! Runs what `mir2wasmgc` writes, in each engine.
#![allow(dead_code, reason = "no test uses all of it")]

#[path = "../../../mir2js/tests/run/engines.rs"]
pub mod engines;
#[path = "../../../mir2js/tests/run/oracle.rs"]
pub mod oracle;

use engines::{Engine, at_once};
use mir2wasmgc::Options;
use std::path::{Path, PathBuf};

/// Both kinds of a module, and each with the destructors left out that only free memory.
pub const KINDS: [Options; 4] = [
    kind(false, false),
    kind(false, true),
    kind(true, false),
    kind(true, true),
];

const fn kind(is_pure: bool, is_optimized: bool) -> Options {
    Options {
        is_pure,
        is_optimized,
        has_names: false,
    }
}

/// The folder that this file's crate is in.
pub fn here() -> PathBuf {
    std::env::var_os("CARGO_MANIFEST_DIR")
        .expect("Cargo sets it")
        .into()
}

pub fn write(folder: &Path, files: &[(String, String)]) {
    for (name, text) in files {
        std::fs::write(folder.join(name), text).expect("a file");
    }
}

/// The folder of a crate whose MIR the gate knows that these tests read, so it runs them again once that changes.
#[track_caller]
pub fn source(name: &str) -> PathBuf {
    let checks = std::fs::read_to_string(here().join("../quest.toml")).expect("a quest.toml");
    let mut parts = checks.split("\n[tests.");
    let own = parts.find(|it| it.starts_with("mir2wasmgc]"));
    let path = format!("\"rattle/{name}/mir/**\"");
    assert!(
        own.is_some_and(|it| it.contains(&path)),
        "[tests.mir2wasmgc] in quest.toml has no {path}"
    );
    here().join("../rattle").join(name)
}

/// Only local runs can opt out of Bun and Chromium.
pub fn engines() -> &'static [Engine] {
    match std::env::var_os("MIR2WASMGC_FAST") {
        None => &Engine::ALL,
        Some(it) if it == "1" => &[Engine::Node],
        Some(it) => panic!("MIR2WASMGC_FAST can only be `1`, not {it:?}"),
    }
}

/// What a script's `main` gives for this in each engine, all at once.
#[track_caller]
pub fn everywhere(script: &str, given: &str) -> Vec<serde_json::Value> {
    let script = &here().join("tests").join(script);
    let run = |engine: Engine| move || engine.main(script, &[given.to_string()]);
    at_once(engines().iter().copied().map(run).collect())
}
