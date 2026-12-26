//! Runs what `mir2wasmgc` writes, in each engine.
#![allow(dead_code, reason = "no test uses all of it")]

#[path = "../../../mir2js/tests/run/oracle.rs"]
pub mod oracle;

use mir2wasmgc::Options;
use std::path::{Path, PathBuf};
use std::process::Command;

/// How each engine runs a script's `main`: V8, JavaScriptCore, and V8 with a page around it.
pub static ENGINES: [[&str; 2]; 3] = [
    ["node", "run.mjs"],
    ["bun", "run.mjs"],
    ["node", "browser.mjs"],
];

/// All of them, or just Node where `MIR2WASMGC_FAST=1` asks for that, which is no full test. The gate unsets it.
pub fn engines() -> &'static [[&'static str; 2]] {
    match std::env::var_os("MIR2WASMGC_FAST") {
        None => &ENGINES,
        Some(it) if it == "1" => &ENGINES[..1],
        Some(it) => panic!("MIR2WASMGC_FAST can only be `1`, not {it:?}"),
    }
}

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

/// What a script's `main` gives for this in each engine, all at once.
#[track_caller]
pub fn everywhere(script: &str, given: &str) -> Vec<serde_json::Value> {
    let tests = here().join("tests");
    let run = |[engine, runner]: [&str; 2]| {
        let mut command = Command::new(engine);
        let files = [tests.join(runner), tests.join(script)];
        serde_json::from_str(&succeeds(command.args(files).arg(given))).expect("JSON")
    };
    std::thread::scope(|scope| {
        let all = engines().iter().map(|&it| scope.spawn(move || run(it)));
        // All start before it waits for one.
        let all: Vec<_> = all.collect();
        let ends = all.into_iter().map(|it| it.join().expect("it runs"));
        ends.collect()
    })
}

#[track_caller]
pub fn succeeds(command: &mut Command) -> String {
    let output = command.output().expect("it starts");
    let [printed, errors] =
        [output.stdout, output.stderr].map(|it| String::from_utf8_lossy(&it).into_owned());
    assert!(output.status.success(), "{command:?}: {printed}{errors}");
    printed
}
