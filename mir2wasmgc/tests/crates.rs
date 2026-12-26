//! Calls what `mir2wasmgc` writes of whole crates as Rattle's interpreter called their MIR, and compares every answer.

mod run;

use mir2wasmgc::{Options, Source};
use rattle_ir::parse::parse;
use run::engines::at_once;
use run::{KINDS, source};
use serde_json::json;

#[test]
fn valid_transmute_paths() {
    let mir = r#"
        fn f(_0: t0) -> t1 {
            term t0 = A::C term t1 = A::D
            let _1: t1
            _1 = intrinsic transmute<t0, t1>(_0)
            return _1
        }
        type A::C { variant(u8, u16) order [0, 1] }
        type A::D { variant(u8, u16) order [0, 1] }
    "#;
    let program = parse(mir).expect("MIR");
    mir2wasmgc::translate(&program, &["f"], Options::default()).expect("identical layouts");
}

/// The exports of a crate that the interpreter ran on lines of `cases.txt`.
#[track_caller]
fn cases(name: &str, own: &Source) -> Vec<String> {
    let text = std::fs::read_to_string(source(name).join("snek.toml")).expect("a snek.toml");
    let manifest: toml::Table = text.parse().expect("TOML");
    let interpreted = manifest.get("rs").map(|it| it["interpreted"].clone());
    let mut all: Vec<String> = interpreted.map_or(Vec::new(), |it| it.try_into().expect("paths"));
    // The interpreter's own way to `comb`, whose exports `calls.txt` has.
    all.retain(|it| it != "comb::cases::comb_cases");
    for it in &all {
        assert!(own.exports.contains(it), "{it} is tested nowhere");
    }
    let last = |it: &String| it.rsplit("::").next().unwrap_or(it).to_string();
    all.iter().map(last).collect()
}

/// Compares both kinds of a crate's module, each with and without the destructors that only free memory, with all lines in
/// `CRATE/mir`.
#[track_caller]
fn agrees_with_the_interpreter(name: &str) {
    let own = Source::read(&source(name)).expect("its proof");
    let cases = cases(name, &own);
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
    let wanted = json!({
        "calls": lines("calls.txt"), "cases": rows.lines().filter(is_ours).count(),
        "uncalled": [], "wrong": 0, "first": [],
    });
    for (engine, seen) in run::engines()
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
    agrees_with_the_interpreter("varint");
}

#[test]
fn comb() {
    agrees_with_the_interpreter("comb");
}

#[test]
fn moq_auth() {
    agrees_with_the_interpreter("moq_auth");
}

#[test]
fn moq_wire() {
    agrees_with_the_interpreter("moq_wire");
}

#[test]
fn moq_mux_core() {
    agrees_with_the_interpreter("moq_mux_core");
}

#[test]
fn collections() {
    agrees_with_the_interpreter("collections");
}
