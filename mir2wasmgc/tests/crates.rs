//! Calls what `mir2wasmgc` writes of whole crates as Rattle's interpreter called their MIR, and compares every answer.

mod run;

use mir2wasmgc::Source;
use run::{KINDS, source};
use serde_json::json;
use std::collections::BTreeMap;

/// Compares both kinds of a crate's module, each with and without the destructors that only free memory, with all lines in
/// `CRATE/mir`. It has no export for the functions of `refused`, each with how many lines call it.
#[track_caller]
fn agrees_with_the_interpreter(name: &str, cases: &[&str], refused: &[(&str, u64)]) {
    let mut own = Source::read(&source(name)).expect("its proof");
    let last = |path: &str| path.rsplit("::").next().unwrap_or_default().to_string();
    own.exports
        .retain(|it| !refused.iter().any(|(name, _)| last(it) == *name));
    let folder = tempfile::tempdir().expect("a folder");
    let mut given = Vec::new();
    for (at, options) in KINDS.into_iter().enumerate() {
        let (module, description) = mir2wasmgc::describe(&own, options).expect("a module");
        let file = folder.path().join(format!("{at}.wasm"));
        std::fs::write(&file, module).expect("a file");
        std::fs::write(file.with_extension("wasm.json"), description).expect("a file");
        given.push(json!({ "module": file, "crate": source(name), "cases": cases }));
    }
    let lines = |file: &str| {
        let text = std::fs::read_to_string(source(name).join("mir").join(file));
        text.map_or(0, |it| {
            it.lines().filter(|it| !it.contains("\"drop\"")).count()
        })
    };
    let skips: u64 = refused.iter().map(|it| it.1).sum();
    let skipped: BTreeMap<_, _> = refused.iter().copied().collect();
    let wanted = json!({
        "calls": lines("calls.txt") as u64 - skips, "cases": cases.len() * lines("cases.txt"), "skipped": skipped,
        "uncalled": [], "wrong": 0, "first": [],
    });
    for (engine, seen) in run::ENGINES
        .iter()
        .zip(run::everywhere("replay.mjs", &json!(given).to_string()))
    {
        let seen = seen.as_array().expect("one for each module");
        assert_eq!(seen.len(), KINDS.len());
        for (options, seen) in KINDS.iter().zip(seen) {
            let mut seen = seen.clone();
            seen.as_object_mut().expect("counts").remove("drops");
            assert_eq!(seen, wanted, "{name} with {options:?} in {engine:?}");
        }
    }
}

#[test]
fn varint() {
    agrees_with_the_interpreter("varint", &["value", "rest", "size", "written"], &[]);
}

#[test]
fn comb() {
    agrees_with_the_interpreter("comb", &[], &[]);
}

#[test]
fn moq_auth() {
    let cases = [
        "claims_cases",
        "text_cases",
        "grant_cases",
        "wire_cases",
        "lease_cases",
        "leaf_cases",
    ];
    agrees_with_the_interpreter("moq_auth", &cases, &[]);
}

#[test]
fn moq_wire() {
    let cases = [
        "lite_cases",
        "ietf_cases",
        "message_cases",
        "clock_cases",
        "ledger_cases",
        "paths_cases",
        "times_cases",
        "codes_cases",
        "objects_cases",
        "options_cases",
        "ranges_cases",
        "requests_cases",
        "adverts_cases",
        "sessions_cases",
        "announces_cases",
        "leaf_cases",
    ];
    agrees_with_the_interpreter("moq_wire", &cases, &[]);
}

/// `BTreeMap`s, in place of whose blocks of keys and values `instead.mir` has arrays.
#[test]
fn collections() {
    // Each may find itself the only owner of an `Arc`, which takes a `CompareExchange`.
    agrees_with_the_interpreter("collections", &[], &[("owners", 4), ("swapped", 1)]);
}
