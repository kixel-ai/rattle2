//! Calls what `mir2wasmgc` writes of whole crates as Rattle's interpreter called their MIR, and compares every answer.

mod run;

use mir2wasmgc::Source;
use run::engines::at_once;
use run::{KINDS, source};
use serde_json::json;
use std::collections::BTreeMap;

/// What `calls.txt` calls an export: its name, after its owner's if it is a method.
fn called(path: &str) -> String {
    let mut parts = path.rsplit("::");
    let last = parts.next().unwrap_or_default();
    let owner = parts.next().and_then(|it| it.strip_prefix("impl-"));
    owner.map_or(last.to_string(), |it| format!("{it}::{last}"))
}

/// The exports of a crate that the interpreter ran on lines of `cases.txt`, without those of `refused`.
#[track_caller]
fn cases(name: &str, own: &Source, refused: &[(&str, u64)]) -> Vec<String> {
    let text = std::fs::read_to_string(source(name).join("snek.toml")).expect("a snek.toml");
    let manifest: toml::Table = text.parse().expect("TOML");
    let interpreted = manifest.get("rs").map(|it| it["interpreted"].clone());
    let mut all: Vec<String> = interpreted.map_or(Vec::new(), |it| it.try_into().expect("paths"));
    // The interpreter's own way to `comb`, whose exports `calls.txt` has.
    all.retain(|it| it != "comb::cases::comb_cases");
    all.retain(|it| !refused.iter().any(|(name, _)| called(it) == *name));
    for it in &all {
        assert!(own.exports.contains(it), "{it} is tested nowhere");
    }
    let last = |it: &String| it.rsplit("::").next().unwrap_or(it).to_string();
    all.iter().map(last).collect()
}

/// Compares both kinds of a crate's module, each with and without the destructors that only free memory, with all lines in
/// `CRATE/mir`. It has no export for the functions of `refused`, each with how many lines call it. `lost` is how
/// many others take what those give.
#[track_caller]
fn agrees_with_the_interpreter(name: &str, refused: &[(&str, u64)], lost: u64) {
    let mut own = Source::read(&source(name)).expect("its proof");
    for (it, _) in refused {
        let is_there = own.exports.iter().any(|path| called(path) == *it);
        assert!(is_there, "{name} has no `{it}` to refuse");
    }
    own.exports
        .retain(|it| !refused.iter().any(|(name, _)| called(it) == *name));
    let cases = cases(name, &own, refused);
    let folder = tempfile::tempdir().expect("a folder");
    let write = |(at, options)| {
        let (module, description) = mir2wasmgc::describe(&own, options).expect("a module");
        let file = folder.path().join(format!("{at}.wasm"));
        std::fs::write(&file, module).expect("a file");
        std::fs::write(file.with_extension("wasm.json"), description).expect("a file");
        json!({ "module": file, "crate": source(name), "cases": cases })
    };
    let write = &write;
    let kinds = KINDS.into_iter().enumerate();
    let given = at_once(kinds.map(|it| move || write(it)).collect());
    let lines = |file: &str| {
        let text = std::fs::read_to_string(source(name).join("mir").join(file));
        text.map_or(0, |it| {
            it.lines().filter(|it| !it.contains("\"drop\"")).count()
        })
    };
    let rows = std::fs::read_to_string(source(name).join("mir/cases.txt")).unwrap_or_default();
    let is_ours = |it: &&str| cases.iter().any(|name| it.split(' ').next() == Some(name));
    let skips: u64 = refused.iter().map(|it| it.1).sum();
    let skipped: BTreeMap<_, _> = refused.iter().copied().filter(|it| it.1 > 0).collect();
    let wanted = json!({
        "calls": lines("calls.txt") as u64 - skips - lost, "lost": lost, "cases": rows.lines().filter(is_ours).count(), "skipped": skipped,
        "uncalled": [], "wrong": 0, "first": [],
    });
    for (engine, seen) in run::Engine::ALL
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
    agrees_with_the_interpreter("varint", &[], 0);
}

#[test]
fn comb() {
    agrees_with_the_interpreter("comb", &[], 0);
}

#[test]
fn moq_auth() {
    agrees_with_the_interpreter("moq_auth", &[], 0);
}

#[test]
fn moq_wire() {
    agrees_with_the_interpreter("moq_wire", &[], 0);
}

#[test]
fn moq_mux_core() {
    // Each multiplies an `i128`. The last two also call the second.
    let refused = [
        ("Edit::decode", 2),
        ("Offset::shift", 2),
        ("times", 1),
        ("times_cases", 0),
    ];
    agrees_with_the_interpreter("moq_mux_core", &refused, 1);
}

/// `BTreeMap`s, in place of whose blocks of keys and values `instead.mir` has arrays.
#[test]
fn collections() {
    // Each may find itself the only owner of an `Arc`, which takes a `CompareExchange`.
    agrees_with_the_interpreter("collections", &[("owners", 4), ("swapped", 1)], 0);
}
