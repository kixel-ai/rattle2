//! The optimized packages, including the binding and its refusal paths.
mod run;

use mir2wasmgc::{Source, package};
use run::{Engine, everywhere, source};
use serde_json::json;
use std::fs;
use std::process::Command;

const WEB: [&str; 9] = [
    "moq_wire",
    "moq_auth",
    "moq_route",
    "moq_mux_core",
    "slab",
    "moq_track",
    "qmux",
    "moq_json",
    "moq_msf",
];

#[test]
fn package_writes_typescript_declarations() {
    let folder = tempfile::tempdir().unwrap();
    let own = Source::read(&source("moq_auth")).unwrap();
    let mux = Source::read(&source("moq_mux_core")).unwrap();
    mir2wasmgc::package(vec![own, mux], folder.path()).unwrap();
    let declarations = fs::read_to_string(folder.path().join("index.d.ts")).unwrap();
    assert!(declarations.contains("U53") && declarations.contains("U128"));
    assert!(declarations.contains("[Symbol.dispose]") && declarations.contains("reserve"));
    assert!(declarations.contains("readonly moq_auth") && declarations.contains("readonly Claims"));
    assert!(folder.path().join("index.d.mts").exists());
    fs::write(
        folder.path().join("consumer.ts"),
        r#"import type { Api } from "./index.d.mts";
declare const api: Api;
const reserved = api.reserve(4);
const copied = api.copy(new Uint8Array([1, 2]));
reserved.bytes; copied.bytes;
api.end();
const claims = api.moq_auth.Claims.make({ root: api.types.String.make("demo"), publish: api.types.Vec.make([]), subscribe: api.types.Vec.make([]) });
claims[Symbol.dispose]();
const newMethod = api.moq_mux_core.Edit["new"];
api.moq_auth.claims(reserved);
api.moq_auth["check_rate"](1n);
"#,
    )
    .unwrap();
    let status = Command::new("tsc")
        .args([
            "--strict",
            "--lib",
            "esnext,esnext.disposable,dom",
            "--noEmit",
            "consumer.ts",
        ])
        .current_dir(folder.path())
        .status()
        .unwrap();
    assert!(status.success(), "generated declarations do not type-check");
}

fn check(names: &[&str]) {
    let folder = tempfile::tempdir().unwrap();
    let mut crates = Vec::new();
    let mut wanted = json!({});
    let mut sources = Vec::new();
    for &name in names {
        let path = source(name);
        let own = Source::read(&path).unwrap();
        let manifest: toml::Table = fs::read_to_string(path.join("snek.toml"))
            .unwrap()
            .parse()
            .unwrap();
        let interpreted: Vec<String> = manifest["rs"]["interpreted"].clone().try_into().unwrap();
        let cases: Vec<_> = interpreted
            .iter()
            .map(|it| it.rsplit("::").next().unwrap())
            .collect();
        let scripts = fs::read_to_string(path.join("mir/cases.txt")).unwrap();
        // These two have whole scripts only. Each script calls the crate internally.
        let (calls, uncalled) = match name {
            "moq_json" | "moq_msf" => {
                assert!(
                    !path.join("mir/calls.txt").exists(),
                    "also check the new single calls"
                );
                (String::new(), own.exports.len() - cases.len())
            }
            _ => (fs::read_to_string(path.join("mir/calls.txt")).unwrap(), 0),
        };
        let drops = calls
            .lines()
            .filter(|line| line.starts_with("{\"drop\":"))
            .count();
        if matches!(name, "moq_route" | "moq_track") {
            // `replay` compares every calls.txt answer, so this is a stepwise
            // trace check rather than a single final hash.
            let steps = calls.lines().filter(|line| !line.starts_with("{\"drop\":"));
            assert!(
                steps.count() > 0,
                "{name} must record state after each script step"
            );
        }
        wanted[name] = json!({"calls": calls.lines().count() - drops, "drops": drops, "cases": scripts.lines().count(),
            "uncalled": uncalled, "wrong": 0, "first": []});
        crates.push(json!({"name":name,"path":path,"cases":cases,"exports":own.exports}));
        sources.push(own);
    }
    package(sources, folder.path()).unwrap();
    let given = json!({"folder":folder.path(),"crates":crates});
    for (engine, seen) in Engine::ALL
        .into_iter()
        .zip(everywhere("web.mjs", &given.to_string()))
    {
        assert_eq!(seen, wanted, "{names:?} in {engine:?}");
    }
}

#[test]
fn joined() {
    check(&WEB);
}

#[test]
fn separate() {
    for name in WEB {
        check(&[name]);
    }
}

#[test]
fn refuses_shared_mutable_reference() {
    let path = source("boundary");
    let mut counter = Source::read(&path).unwrap();
    counter
        .exports
        .retain(|path| path.ends_with("Counter::new") || path.ends_with("Counter::add"));
    let folder = tempfile::tempdir().unwrap();
    let error = package(vec![counter], folder.path()).unwrap_err();
    assert!(
        error.contains("shared reference") && error.contains("can change"),
        "{error}"
    );
}

#[test]
fn aliases() {
    let folder = tempfile::tempdir().unwrap();
    let mut journal = Source::read(&source("boundary")).unwrap();
    journal.exports.retain(|path| {
        path.contains("impl-Journal::")
            && matches!(
                path.rsplit("::").next(),
                Some("new" | "push" | "append" | "bytes" | "finish")
            )
    });
    let mut motion = Source::read(&source("h264_mc_spike")).unwrap();
    motion
        .exports
        .retain(|path| path.ends_with("::scalar_chroma"));
    package(vec![journal, motion], folder.path()).unwrap();
    let given = json!({"folder":folder.path(), "motion":source("h264_mc_spike")});
    for seen in everywhere("web.mjs", &given.to_string()) {
        assert_eq!(seen, true);
    }
}
