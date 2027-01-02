//! Runs the web packages of `mir2llvm` in Node, Bun and headless Chromium, with the harness of the web backend.
//!
//! It needs the LLVM shell, so `cargo test` leaves it out: `just llvm-web`, or `just ci`.

#![allow(clippy::disallowed_methods, reason = "tests pick their own programs")]

#[allow(dead_code, reason = "`check.rs` uses the rest")]
mod kit;

#[path = "run/engines.rs"]
#[allow(dead_code, reason = "the web backend uses the rest")]
mod engines;

use engines::{Engine, at_once};
use kit::Crate;
use mir2llvm::web::{self, Built, Level, Source};
use mir2llvm::{Features, Request, Wasm32Feature, Wasm32Options};
use serde_json::{Value, json};
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn own() -> PathBuf {
    let own = std::env::var_os("CARGO_MANIFEST_DIR").expect("Cargo sets it");
    own.into()
}

/// The folder that has the harness, as `engines` asks for it.
fn here() -> PathBuf {
    own()
}

/// The folder of a crate. scripts/quest_paths.py finds each name here, and so has the gate read that crate.
fn source(name: &str) -> PathBuf {
    own().join("../rattle").join(name)
}

fn build(source: &Source, level: Level, to: &Path) {
    build_with(source, Features::default(), level, to);
}

fn build_with(source: &Source, features: Features<Wasm32Feature>, level: Level, to: &Path) {
    let work = tempfile::tempdir().expect("a folder");
    let package = Built::new(source, features, level, work.path()).expect("a package");
    package.write(to).expect("its files");
}

fn optional_mut_source() -> Source {
    let interface = r#"public_type t::Own {
derive "Drop"
field "value" "u32" public
}
public_fn t::f {
lifetime "a"
parameter it "Option<&'a mut Own>" "t::Own"
result "()"
}
"#;
    let mir = r#"fn t::f(_0: t2) -> unit { term t0 = non_null term t1 = t::Own term t2 = core::option::Option<t0> return 0:unit }
type t::Own { variant(u32) }
type core::option::Option<t0> { variant() variant(t0) }
"#;
    let package = rattle_fixtures::package("t", interface, mir).expect("a package");
    Source::new(package, vec!["t::f".into()], vec![], Default::default()).expect("a source")
}

/// What this part of `web.mjs` gives in each engine.
#[track_caller]
fn everywhere(engines: &[Engine], given: &Value) -> Vec<Value> {
    let script = &own().join("tests/web.mjs");
    let run = |engine: Engine| move || engine.main(script, &[given.to_string()]);
    at_once(engines.iter().copied().map(run).collect())
}

// ---- What Rattle's interpreter recorded

/// The last name of each of these paths.
fn ends(paths: &[String]) -> Vec<&str> {
    paths.iter().map(|it| kit::end(it)).collect()
}

/// Compares each recorded call and case of these exports with what both kinds of packages give, and looks for blocks that nobody freed.
#[track_caller]
fn agrees(name: &str, exports: Option<Vec<String>>) {
    agrees_with(name, exports, Features::default());
}

#[track_caller]
fn agrees_with(name: &str, exports: Option<Vec<String>>, features: Features<Wasm32Feature>) {
    let folder = source(name);
    let own = Crate::read(&folder).expect("its MIR");
    // The calls are of all exports.
    let has_calls = exports
        .as_ref()
        .is_none_or(|it| it.iter().any(|it| it.contains("owned::joined")));
    let exports = exports.unwrap_or(own.exports.clone());
    let read = |file: &str| fs::read_to_string(folder.join("mir").join(file)).unwrap_or_default();
    let mut cases = own.recorded().expect("its cases");
    // The interpreter's own way to a crate, whose exports `calls.txt` has.
    cases.retain(|it| exports.contains(it));
    let cases = ends(&cases);
    let is_ours = |it: &&str| cases.contains(&it.split(' ').next().unwrap_or_default());
    let rows = read("cases.txt");
    let rows = rows.lines().filter(is_ours).count();
    let calls = if has_calls {
        let all = read("calls.txt");
        if exports.iter().any(|it| it.contains("owned::joined")) {
            all.lines()
                .filter(|line| {
                    line.contains("\"call\":\"joined\"") || line.starts_with("{\"drop\":")
                })
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            all
        }
    } else {
        String::new()
    };
    let drops = calls.lines().filter(|it| it.starts_with("{\"drop\":"));
    let drops = drops.count();
    let calls = calls.lines().count() - drops;
    assert!(rows + calls > 0, "{name} has no recording");
    // Those of a crate without `calls.txt` run within its cases.
    let uncalled: Vec<&str> = match calls {
        0 => ends(&exports)
            .into_iter()
            .filter(|it| !cases.contains(it))
            .collect(),
        _ => Vec::new(),
    };
    let wanted = json!({
        "calls": calls, "cases": rows, "drops": drops, "uncalled": uncalled.len(), "wrong": 0, "first": [], "left": 0,
    });
    let source = Source::read(&folder, exports).expect("its sources");
    let level = |level: Level, engines: &'static [Engine]| {
        let (source, folder, cases, wanted) = (&source, &folder, &cases, &wanted);
        move || {
            let out = tempfile::tempdir().expect("a folder");
            build_with(source, features, level, out.path());
            let given = json!({
                "run": "replay", "folder": out.path(), "crate": folder, "cases": cases, "hasCalls": has_calls,
                "makesWeights": name == "fir",
            });
            for (engine, seen) in engines.iter().zip(everywhere(engines, &given)) {
                assert_eq!(&seen, wanted, "{name} in {engine:?} with {level:?}");
            }
        }
    };
    let fast: Box<dyn FnOnce() + Send> = Box::new(level(Level::Speed, &Engine::ALL));
    let small: Box<dyn FnOnce() + Send> = Box::new(level(Level::Size, &[Engine::Node]));
    at_once(vec![fast, small]);
}

#[test]
fn runtime_steps() {
    agrees(
        "mir2llvm_wasm_rt",
        Some(vec!["mir2llvm_wasm_rt::interpreter_cases".into()]),
    );
}

/// Where `llc` miscompiles it, `simd128` is refused, and else it gives what Rattle's interpreter does. `just fuzz-mir --extremes` has the
/// shifts that it gets wrong. A build without it never asks.
#[test]
fn simd128_is_refused_or_right() {
    let features = Features::default().with(Wasm32Feature::Simd128);
    let source = Source::read(&source("varint"), vec!["varint::value".into()]);
    let source = source.expect("its sources");
    let work = tempfile::tempdir().expect("a folder");
    let new = |features| Built::new(&source, features, Level::Speed, work.path());
    new(Features::default()).expect("a package");
    assert!(!work.path().join("simd128.ll").exists());
    match web::simd128_bug(work.path()).expect("`llc` runs") {
        Some(why) => {
            let why = why.to_string();
            assert!(why.contains("issues/873"), "{why}");
            assert_eq!(new(features).expect_err("no package"), why);
        }
        None => {
            agrees_with("varint", None, features);
            agrees_with("moq_wire", None, features);
        }
    }
}

#[test]
fn varint() {
    agrees("varint", None);
}

#[test]
fn fir() {
    agrees("fir", None);
}

#[test]
fn moq_auth() {
    agrees("moq_auth", None);
}

#[test]
fn moq_wire() {
    agrees("moq_wire", None);
}

#[test]
fn moq_route() {
    agrees("moq_route", None);
}

#[test]
fn moq_track() {
    agrees("moq_track", None);
}

#[test]
fn qmux() {
    agrees("qmux", None);
}

#[test]
fn moq_json() {
    agrees("moq_json", None);
}

#[test]
fn moq_msf() {
    agrees("moq_msf", None);
}

/// Its `Jitter` rounds an `f64`, and takes slices of `usize`.
#[test]
fn moq_jitter() {
    agrees("moq_jitter", None);
}

#[test]
fn moq_mux_core() {
    agrees("moq_mux_core", None);
}

#[test]
fn slab() {
    agrees("slab", None);
}

#[test]
fn snek_zstd() {
    agrees("snek_zstd", None);
}

#[test]
fn snek_zstd_roundtrip_and_negative_controls() {
    let folder = source("snek_zstd");
    let exports = Crate::read(&folder).expect("its MIR").exports;
    let source = Source::read(&folder, exports).expect("its sources");
    let out = tempfile::tempdir().expect("a folder");
    build(&source, Level::Speed, out.path());
    let given = json!({ "run": "snekZstd", "folder": out.path() });
    for seen in everywhere(&Engine::ALL, &given) {
        assert_eq!(seen, json!(true));
    }
}

/// Reads a crate whose web exports are declared under `[js.exports]`, rather than `[rs]`.
fn js_exports(folder: &Path) -> Vec<String> {
    let text = fs::read_to_string(folder.join("snek.toml")).expect("its manifest");
    let manifest: toml::Table = text.parse().expect("its manifest syntax");
    manifest
        .get("js")
        .and_then(toml::Value::as_table)
        .and_then(|it| it.get("exports"))
        .and_then(toml::Value::as_table)
        .expect("[js.exports]")
        .keys()
        .cloned()
        .collect()
}

#[test]
fn collections() {
    let folder = source("collections");
    let exports = js_exports(&folder);
    let calls = fs::read_to_string(folder.join("mir/calls.txt")).expect("its calls");
    let drops = calls
        .lines()
        .filter(|it| it.starts_with("{\"drop\":"))
        .count();
    let calls_count = calls.lines().count() - drops;
    let wanted = json!({
        "calls": calls_count,
        "cases": 0,
        "drops": drops,
        "uncalled": 0,
        "wrong": 0,
        "first": [],
        "left": 0,
    });
    let source = Source::read(&folder, exports).expect("its sources");
    let cases = Vec::<String>::new();
    let level = |level: Level, engines: &'static [Engine]| {
        let (source, folder, cases, wanted) = (&source, &folder, &cases, &wanted);
        move || {
            let out = tempfile::tempdir().expect("a folder");
            build(source, level, out.path());
            let given = json!({
                "run": "replay", "folder": out.path(), "crate": folder, "cases": cases,
                "hasCalls": true,
            });
            for (engine, seen) in engines.iter().zip(everywhere(engines, &given)) {
                assert_eq!(&seen, wanted, "collections in {engine:?} with {level:?}");
            }
        }
    };
    let fast: Box<dyn FnOnce() + Send> = Box::new(level(Level::Speed, &Engine::ALL));
    let small: Box<dyn FnOnce() + Send> = Box::new(level(Level::Size, &[Engine::Node]));
    at_once(vec![fast, small]);
}

/// It has a `HashMap`, which the web backend lowers and replays.
#[test]
fn a_hash_map() {
    let own = Crate::read(&source("moq_model")).expect("its MIR");
    let has = |name: &str| {
        let functions = own.package.program.functions.keys();
        functions.into_iter().any(|it| it.contains(name))
    };
    assert!(has("HashMap"));
    agrees("moq_model", None);
}

/// `zoo` calls through a `Box<dyn Shape>`, and the other exports exercise callbacks, SIMD and slices of slices.
#[test]
fn a_dyn() {
    let all = [
        "cases::zoo",
        "cases::vectors",
        "cases::count_cases",
        "cases::digit_cases",
        "cases::mask_cases",
        "cases::remaining_cases",
        "cases::reverse_cases",
        "crossing::crossing_cases",
        "parcels::parcels_cases",
    ];
    let exports = all.map(|it| format!("boundary::{it}")).to_vec();
    agrees("boundary", Some(exports));
}

#[test]
fn optional_borrowed_handle_runtime() {
    let folder = source("boundary");
    let source = Source::read(
        &folder,
        vec![
            "boundary::owned::joined".into(),
            "boundary::owned::impl-Journal::new".into(),
            "boundary::owned::impl-Journal::push".into(),
        ],
    )
    .expect("its sources");
    let out = tempfile::tempdir().expect("a folder");
    build(&source, Level::Speed, out.path());
    let given = json!({ "run": "optional", "folder": out.path() });
    for seen in everywhere(&Engine::ALL, &given) {
        assert_eq!(seen, true);
    }
}

#[test]
fn optional_mut_borrowed_handle_runtime() {
    let source = optional_mut_source();
    let out = tempfile::tempdir().expect("a folder");
    build(&source, Level::Speed, out.path());
    let given = json!({ "run": "optional_mut", "folder": out.path() });
    for seen in everywhere(&Engine::ALL, &given) {
        assert_eq!(seen, true);
    }
}

// ---- What a program must not do at 32 bits

const TYPES: [&str; 12] = [
    "u8", "i8", "u16", "i16", "u32", "i32", "u64", "i64", "u128", "i128", "usize", "isize",
];

/// A crate with one function for each strict operator of each type, and each cast that has to fit.
fn operators() -> Source {
    let (mut mir, mut interface, mut exports) = (String::new(), String::new(), Vec::new());
    let mut add = |name: String, from: &[&str], to: &str, value: String| {
        let path = format!("ops::{name}");
        let parameters = from.iter().enumerate();
        let parameters = parameters.map(|(at, it)| format!("_{at}: {it}"));
        let parameters: Vec<String> = parameters.collect();
        let at = from.len();
        writeln!(
            mir,
            "fn {path}({}) -> {to} {{ let _{at}: {to} _{at} = {value} return _{at} }}",
            parameters.join(", ")
        )
        .expect("room");
        writeln!(interface, "public_fn {path} {{").expect("room");
        for (at, it) in from.iter().enumerate() {
            writeln!(interface, "parameter p{at} \"{it}\"").expect("room");
        }
        writeln!(interface, "result \"{to}\"\n}}").expect("room");
        exports.push(path);
    };
    for ty in TYPES {
        for op in ["add", "sub", "mul", "div", "rem"] {
            let value = format!("{op}.strict {ty} _0, _1");
            add(format!("{op}_{ty}"), &[ty, ty], ty, value);
        }
        for op in ["shl", "shr"] {
            let value = format!("{op}.strict {ty} _0, _1");
            add(format!("{op}_{ty}"), &[ty, "u32"], ty, value);
        }
        if ty.starts_with('i') {
            // MIR has no other way to say this.
            let value = format!("sub.strict {ty} 0:{ty}, _0");
            add(format!("neg_{ty}"), &[ty], ty, value);
        }
        for from in TYPES.into_iter().filter(|it| *it != ty) {
            let value = format!("cast {from} -> {ty} _0");
            add(format!("cast_{from}_{ty}"), &[from], ty, value);
        }
        if !ty.ends_with("128") {
            let value = format!("truncating_cast f64 -> {ty} _0");
            add(format!("whole_f64_{ty}"), &["f64"], ty, value);
        }
    }
    let package = rattle_fixtures::package("ops", &interface, &mir).expect("a package");
    Source::new(package, exports, vec![], Default::default()).expect("a source")
}

/// LLVM never gets to count on what Rattle proved for 64 bits: a number that doesn't fit in fewer traps, and so does each other mistake.
#[test]
fn what_overflows_traps() {
    let source = &operators();
    let level = |level: Level| {
        move || {
            let out = tempfile::tempdir().expect("a folder");
            build(source, level, out.path());
            let given = json!({ "run": "operators", "folder": out.path() });
            for seen in everywhere(&Engine::ALL, &given) {
                assert_eq!(seen["wrong"], json!([]), "{level:?}");
                assert_eq!(seen["functions"], json!(12 * 7 + 6 + 12 * 11 + 10));
                assert!(seen["trapped"].as_u64() > Some(1000), "{seen}");
                assert!(seen["gave"].as_u64() > Some(1000), "{seen}");
            }
            let given = json!({ "run": "trapped", "folder": out.path() });
            for seen in everywhere(&Engine::ALL, &given) {
                assert_eq!(seen, json!(true));
            }
        }
    };
    at_once(vec![level(Level::Speed), level(Level::Size)]);
}

#[test]
fn a_wrapped_zero_traps_instead_of_becoming_none() {
    let interface = "public_fn t::wrapped {
parameter value \"u32\"
result \"Option<N>\"
}
public_type t::N {
derive \"Copy\"
repr \"transparent\"
field \"value\" \"u32\" public
}";
    let mir = "fn t::wrapped(_0: u32) -> t1 {
        term t0 = t::N term t1 = core::option::Option<t0>
        let _1: t0 let _2: t1
        _1 = construct t0.0(_0)
        _2 = construct t1.1(_1)
        return _2
    }
    type t::N { variant(u32) valid 1 4294967295 }
    type core::option::Option<t0> { variant() variant(t0) }";
    let package = rattle_fixtures::package("t", interface, mir).expect("a package");
    let source = Source::new(
        package,
        vec!["t::wrapped".into()],
        vec![],
        Default::default(),
    )
    .expect("a source");
    let out = tempfile::tempdir().expect("a folder");
    build(&source, Level::Speed, out.path());
    let given = json!({ "run": "reprValid", "folder": out.path() });
    for seen in everywhere(&Engine::ALL, &given) {
        assert_eq!(seen, json!(true));
    }
}

/// `round` goes away from zero at a tie, for which WebAssembly has no instruction.
#[test]
fn a_half_goes_away_from_zero() {
    let (mut mir, mut interface) = (String::new(), String::new());
    for ty in ["f32", "f64"] {
        writeln!(mir, "fn t::{ty}(_0: {ty}) -> {ty} {{ let _1: {ty} _1 = to_whole.any_nan.ties_away {ty} _0 return _1 }}").expect("room");
        writeln!(
            interface,
            "public_fn t::{ty} {{\nparameter it \"{ty}\"\nresult \"{ty}\"\n}}"
        )
        .expect("room");
    }
    // Only this one may be given a NaN.
    mir += "fn t::maybe(_0: maybe_nan_f64) -> maybe_nan_f64 { let _1: maybe_nan_f64 _1 = to_whole.any_nan.ties_away maybe_nan_f64 _0 return _1 }";
    interface +=
        "public_fn t::maybe {\nparameter it \"MaybeNan<f64>\"\nresult \"MaybeNan<f64>\"\n}";
    passes("rounds", &interface, &mir);
}

/// The interface and the MIR of a crate that takes and gives lists of each kind of number, and slices of them.
fn lists() -> (String, String) {
    let mut interface = "public_fn t::lent {
        lifetime \"a\"
        parameter it \"&'a Vec<u8>\"
        result \"&'a [u8]\"
    }
    public_fn t::count {
        parameter it \"&Vec<u8>\"
        result \"usize\"
    }"
    .to_string();
    let vec = "term t0 = u8 term t1 = alloc::alloc::Global term t2 = impl \"alloc::alloc::impl-Allocator-for-Global\"
        term t3 = alloc::vec::Vec<t0, t1, t2>";
    let mut mir = format!(
        "fn t::lent(_0: non_null) -> t4 {{
        {vec} term t4 = core::slice::RefSlice<t0> let _1: non_null let _2: usize let _3: t4
        _1 = load *(_0: t3).0.0.0.0
        _2 = load *(_0: t3).0.0.0.2
        _3 = construct t4.0(_1, _2)
        return _3
    }}
    fn t::count(_0: non_null) -> usize {{ {vec} let _1: usize _1 = load *(_0: t3).0.0.0.2 return _1 }}
    type core::slice::RefSlice<t0> {{ variant(non_null, usize) }}
    type core::slice::MutSlice<t0> {{ variant(non_null, usize) }}
    type alloc::vec::Vec<t0, t1, t2> {{ term t3 = alloc::vec::Header<t0> variant(t3, t1) }}
    type alloc::vec::Header<t0> {{ variant(non_null, usize, usize) }}
    type alloc::alloc::Global {{ variant() }}"
    );
    let elements = [
        ("nan_f32", "MaybeNan<f32>", "maybe_nan_f32"),
        ("nan_f64", "MaybeNan<f64>", "maybe_nan_f64"),
        ("f32", "f32", "f32"),
        ("f64", "f64", "f64"),
        ("bool", "bool", "bool"),
    ];
    let elements = elements
        .into_iter()
        .chain(TYPES.into_iter().map(|it| (it, it, it)));
    for (name, written, element) in elements {
        let vec = vec.replacen("u8", element, 1);
        write!(
            interface,
            "\npublic_fn t::vec_{name} {{\nparameter it \"Vec<{written}>\"\nresult \"Vec<{written}>\"\n}}"
        )
        .expect("room");
        write!(
            mir,
            "\nfn t::vec_{name}(_0: t3) -> t3 {{ {vec} return _0 }}"
        )
        .expect("room");
        // Nobody lends a `bool` of JavaScript's.
        let is_lent = name != "bool";
        let kinds = [("shared", "", "RefSlice"), ("unique", "mut ", "MutSlice")];
        for (kind, prefix, path) in kinds.into_iter().filter(|_| is_lent) {
            let ty = format!("&'a {prefix}[{written}]");
            write!(
                interface,
                "\npublic_fn t::{kind}_{name} {{\nlifetime \"a\"\nparameter it \"{ty}\"\nresult \"{ty}\"\n}}"
            )
            .expect("room");
            write!(
                mir,
                "\nfn t::{kind}_{name}(_0: t1) -> t1 {{ term t0 = {element} term t1 = core::slice::{path}<t0> return _0 }}"
            )
            .expect("room");
        }
    }
    (interface, mir)
}

/// JavaScript can write to each view, so a list has one only where no write breaks what Rattle proved.
#[test]
fn a_view_is_only_of_what_any_write_leaves_whole() {
    let (interface, mir) = lists();
    passes("views", &interface, &mir);
}

/// JavaScript has a list of fixed-width numbers as the typed array for them, and any other as an array.
#[test]
fn numeric_lists() {
    let (interface, mir) = lists();
    let package = rattle_fixtures::package("t", &interface, &mir).expect("a package");
    let exports = package.interface.functions.keys().cloned().collect();
    let source = Source::new(package, exports, vec![], Default::default()).expect("a source");
    let level = |level: Level| {
        let source = &source;
        move || {
            let out = tempfile::tempdir().expect("a folder");
            build(source, level, out.path());
            let own = include_str!("web/lists.mts");
            fs::write(out.path().join("lists.mts"), own).expect("a file");
            engines::succeeds(
                Command::new("tsc")
                    .args(["--strict", "--module", "nodenext", "--noEmit"])
                    .args(["--lib", "esnext,esnext.disposable,dom", "lists.mts"])
                    .current_dir(out.path()),
            );
            let passes = |is_little: bool| {
                let given = json!({ "run": "lists", "folder": out.path(), "isLittle": is_little });
                for seen in everywhere(&Engine::ALL, &given) {
                    assert_eq!(seen, json!(true), "{level:?}, {is_little}");
                }
            };
            passes(true);
            // What a host with another order of bytes does is right on this one too, only slower.
            let index = out.path().join("index.mjs");
            let text = fs::read_to_string(&index).expect("a module");
            let own = "const isLittle = new Uint8Array(Uint16Array.of(1).buffer)[0] === 1;";
            assert_eq!(text.matches(own).count(), 1);
            fs::write(&index, text.replace(own, "const isLittle = false;")).expect("a file");
            passes(false);
        }
    };
    at_once(vec![level(Level::Speed), level(Level::Size)]);
}

/// A lent `&[usize]` or `&mut [isize]` has four bytes for each, in both directions.
#[test]
fn a_slice_of_words_has_four_bytes_for_each() {
    let interface = "public_fn t::second {
        parameter it \"&[usize]\"
        result \"usize\"
    }
    public_fn t::count {
        parameter it \"&[usize]\"
        result \"usize\"
    }
    public_fn t::negate {
        parameter it \"&mut [isize]\"
        result \"()\"
    }";
    let mir = "fn t::second(_0: t1) -> usize {
        term t0 = usize term t1 = core::slice::RefSlice<t0> let _1: non_null let _2: usize let _3: usize let _4: isize
        _1 = extract _0.0.0
        _3 = size_of t0
        _4 = cast usize -> isize _3
        _1 = intrinsic offset(_1, _4)
        _2 = load *(_1: usize)
        return _2
    }
    fn t::count(_0: t1) -> usize { term t0 = usize term t1 = core::slice::RefSlice<t0> let _1: usize _1 = extract _0.0.1 return _1 }
    fn t::negate(_0: t1) -> unit {
        term t0 = isize term t1 = core::slice::MutSlice<t0> let _1: non_null let _2: isize let _3: usize let _4: isize
        _1 = extract _0.0.0
        _3 = size_of t0
        _4 = cast usize -> isize _3
        _1 = intrinsic offset(_1, _4)
        _2 = load *(_1: isize)
        _2 = sub.strict isize 0:isize, _2
        store *(_1: isize) = _2
        return 0:unit
    }
    type core::slice::RefSlice<t0> { variant(non_null, usize) }
    type core::slice::MutSlice<t0> { variant(non_null, usize) }";
    passes("words", interface, mir);
}

// ---- The runtime

/// The runtime links without imports, so the function indices in disassembly
/// start at zero. Check even paths through helpers outlined for size.
fn check_runtime_calls(module: &Path, helpers: &[&str]) {
    let dump = engines::succeeds(
        Command::new("llvm-objdump")
            .args(["-d", "--no-show-raw-insn"])
            .arg(module),
    );
    let mut functions: Vec<(&str, Vec<usize>)> = Vec::new();
    for line in dump.lines() {
        if let Some((_, label)) = line.split_once(" <")
            && let Some(name) = label.strip_suffix(">:")
            && name != "CODE"
        {
            functions.push((name, vec![]));
        }
        let mut words = line.split_whitespace();
        match words.nth(1) {
            Some("call" | "return_call") => {
                let to = words
                    .next()
                    .unwrap()
                    .parse()
                    .expect("direct function index");
                functions.last_mut().unwrap().1.push(to);
            }
            Some(op) if op.contains("call") => panic!("unexpected call: {line}"),
            _ => {}
        }
    }
    // There is no reason for a runtime function to recurse, even indirectly.
    fn visit(i: usize, functions: &[(&str, Vec<usize>)], path: &mut Vec<usize>) {
        let (name, calls) = &functions[i];
        assert!(!path.contains(&i), "recursive call to {name} via {path:?}");
        path.push(i);
        for &j in calls {
            let target = functions[j].0;
            if target.starts_with("__") || matches!(target, "memcmp" | "bcmp") {
                panic!("unexpected libcall from {name} to {target}");
            }
            visit(j, functions, path);
        }
        path.pop();
    }
    for name in helpers {
        assert!(functions.iter().any(|(it, _)| it == name), "missing {name}");
    }
    for i in 0..functions.len() {
        visit(i, &functions, &mut Vec::new());
    }
}

/// The allocator does what a list of its blocks says, and the functions for 128 bits what `BigInt` does.
#[test]
fn the_runtime() {
    let helpers = [
        "mir2llvm_reallocate",
        "mir2llvm_allocate_zeroed",
        "mir2llvm_compare_bytes",
        "memcmp",
        "bcmp",
        "__multi3",
        "__muloti4",
        "__ashlti3",
        "__lshrti3",
        "__ashrti3",
    ];
    for level in [Level::Speed, Level::Size] {
        let work = tempfile::tempdir().expect("a folder");
        let out = work.path().join("runtime.wasm");
        let mut linker = web::linker(work.path(), level, &[]).expect("the runtime");
        for it in helpers {
            linker.arg(format!("--export={it}"));
        }
        let linked = work.path().join("linked.wasm");
        engines::succeeds(linker.arg("-o").arg(&linked));
        fs::rename(&linked, &out).expect("save the unconstrained runtime");
        check_runtime_calls(&out, &helpers);
        // Start with a 1 MiB stack and just under 1 MiB of heap. One
        // more page will fit a 1 MiB allocation, but not the preferred four.
        linker.args(["--initial-memory=2097152", "--max-memory=2162688"]);
        engines::succeeds(&mut linker);
        let given = json!({ "run": "runtime", "module": out, "limited": linked });
        for seen in everywhere(&Engine::ALL, &given) {
            assert_eq!(seen, json!(true));
        }
    }
}

// ---- The binding

/// The harness of the web backend calls both bindings the same way, and `consumer.mts` has the types of both.
#[test]
fn the_binding() {
    let ours: [(&str, &[&str]); 5] = [
        ("moq_auth", &[""]),
        ("moq_wire", &["::join_paths"]),
        ("moq_mux_core", &["impl-Defaults::new", "annexb::rbsp"]),
        ("moq_msf", &["tracks::renditions_fit"]),
        ("slab", &["impl-StreamSlab::"]),
    ];
    let mut sources = Vec::new();
    for (name, parts) in ours {
        let folder = source(name);
        let mut exports = Crate::read(&folder).expect("its MIR").exports;
        exports.retain(|it| parts.iter().any(|part| it.contains(part)));
        assert!(!exports.is_empty(), "{name}");
        sources.push(Source::read(&folder, exports).expect("its sources"));
    }
    let source = Source::join(sources).expect("one program");
    let out = tempfile::tempdir().expect("a folder");
    build(&source, Level::Speed, out.path());
    let own = include_str!("consumer.mts");
    fs::write(out.path().join("consumer.mts"), own).expect("a file");
    fs::write(out.path().join("own.mts"), include_str!("web/consumer.mts")).expect("a file");
    engines::succeeds(
        Command::new("tsc")
            .args(["--strict", "--module", "nodenext", "--noEmitOnError"])
            .args(["--lib", "esnext,esnext.disposable,dom"])
            .args(["consumer.mts", "own.mts"])
            .current_dir(out.path()),
    );
    let given = json!({ "run": "binding", "folder": out.path() });
    for seen in everywhere(&Engine::ALL, &given) {
        assert_eq!(seen, json!(true));
    }
}

/// Nothing reads memory that its owner freed: not what borrows a region, nor what came out of a slice of another's values.
#[test]
fn a_borrow_ends_with_its_memory() {
    let interface = "public_fn t::same {
        lifetime \"a\"
        parameter it \"&'a [u8]\"
        result \"&'a [u8]\"
    }
    public_fn t::all {
        lifetime \"a\"
        parameter it \"&'a [Set]\" \"t::Set\"
        result \"&'a [Set]\" \"t::Set\"
    }
    public_fn t::nothing {
        lifetime \"a\"
        parameter it \"&'a [Nothing]\" \"t::Nothing\"
        result \"&'a [Nothing]\" \"t::Nothing\"
    }
    public_type t::Nothing {
        derive \"Copy\"
    }
    public_type t::Set {
        derive \"Drop\"
        drop \"t::impl-Drop-for-Set::drop\"
        field \"bytes\" \"Vec<u8>\" public
    }";
    let mir = "fn t::same(_0: t1) -> t1 { term t0 = u8 term t1 = core::slice::RefSlice<t0> return _0 }
    fn t::all(_0: t1) -> t1 { term t0 = t::Set term t1 = core::slice::RefSlice<t0> return _0 }
    fn t::nothing(_0: t1) -> t1 { term t0 = t::Nothing term t1 = core::slice::RefSlice<t0> return _0 }
    fn \"t::impl-Drop-for-Set::drop\"(_0: non_null) -> unit {
        term t0 = t::Set let _1: raw_pointer let _2: usize let _3: unit
        _1 = load *(_0: t0).0.0.0.0.0.0
        _2 = load *(_0: t0).0.0.0.0.0.1
        _3 = call \"heap::alloc::impl-Allocator-for-Heap::deallocate\"(_0, _1, _2, 1:usize)
        return _3
    }
    fn \"heap::alloc::impl-Allocator-for-Heap::deallocate\"(_0: non_null, _1: raw_pointer, _2: usize, _3: usize) -> unit { return 0:unit }
    type t::Nothing { variant() }
    type t::Set {
        term t0 = u8 term t1 = alloc::alloc::Global term t2 = impl \"alloc::alloc::impl-Allocator-for-Global\"
        term t3 = alloc::vec::Vec<t0, t1, t2> variant(t3)
    }
    type core::slice::RefSlice<t0> { variant(non_null, usize) }
    type alloc::vec::Vec<t0, t1, t2> { term t3 = alloc::vec::Header<t0> variant(t3, t1) }
    type alloc::vec::Header<t0> { variant(non_null, usize, usize) }
    type alloc::alloc::Global { variant() }";
    let package = rattle_fixtures::package("t", interface, mir).expect("a package");
    let exports = vec!["t::same".into(), "t::all".into(), "t::nothing".into()];
    let source = Source::new(package, exports, vec![], Default::default()).expect("a source");
    let out = tempfile::tempdir().expect("a folder");
    build(&source, Level::Speed, out.path());
    let given = json!({ "run": "borrows", "folder": out.path() });
    for seen in everywhere(&Engine::ALL, &given) {
        assert_eq!(seen, json!(true));
    }
}

/// A package of one crate `t`, and what this part of `web.mjs` gives with it.
#[track_caller]
fn passes(run: &str, interface: &str, mir: &str) {
    let package = rattle_fixtures::package("t", interface, mir).expect("a package");
    let exports = package.interface.functions.keys().cloned().collect();
    let source = Source::new(package, exports, vec![], Default::default()).expect("a source");
    let out = tempfile::tempdir().expect("a folder");
    build(&source, Level::Speed, out.path());
    let given = json!({ "run": run, "folder": out.path() });
    for seen in everywhere(&Engine::ALL, &given) {
        assert_eq!(seen, json!(true));
    }
}

/// A region that a call may write to is lent to nobody else, whichever token or handle has its bytes.
#[test]
fn a_change_ends_each_borrow_of_a_region() {
    let interface = "public_fn t::same {
        lifetime \"a\"
        parameter it \"&'a [u8]\"
        result \"&'a [u8]\"
    }
    public_fn t::text {
        lifetime \"a\"
        parameter it \"&'a str\"
        result \"&'a str\"
    }
    public_fn t::open {
        lifetime \"a\"
        parameter it \"&'a mut [u8]\"
        result \"&'a mut [u8]\"
    }
    public_fn t::count {
        parameter it \"&[u8]\"
        result \"usize\"
    }
    public_fn t::spoil {
        parameter it \"&mut [u8]\"
        result \"()\"
    }
    public_fn t::both {
        lifetime \"a\"
        parameter it \"&mut [u8]\"
        parameter other \"View<'a>\" \"t::View\"
        result \"usize\"
    }
    public_type t::View {
        lifetime \"a\"
        derive \"Drop\"
        field \"bytes\" \"&'a [u8]\" public
    }";
    let mir = "fn t::same(_0: t1) -> t1 { term t0 = u8 term t1 = core::slice::RefSlice<t0> return _0 }
    fn t::text(_0: t0) -> t0 { term t0 = core::str::RefStr return _0 }
    fn t::open(_0: t1) -> t1 { term t0 = u8 term t1 = core::slice::MutSlice<t0> return _0 }
    fn t::count(_0: t1) -> usize { term t0 = u8 term t1 = core::slice::RefSlice<t0> let _1: usize _1 = extract _0.0.1 return _1 }
    fn t::spoil(_0: t1) -> unit {
        term t0 = u8 term t1 = core::slice::MutSlice<t0> let _1: non_null
        _1 = extract _0.0.0
        store *(_1: u8) = 255:u8
        return 0:unit
    }
    fn t::both(_0: t1, _1: t2) -> usize {
        term t0 = u8 term t1 = core::slice::MutSlice<t0> term t2 = t::View term t3 = core::slice::RefSlice<t0>
        let _2: non_null let _3: t3 let _4: usize
        _2 = extract _0.0.0
        store *(_2: u8) = 255:u8
        _3 = extract _1.0.0
        _4 = extract _3.0.1
        return _4
    }
    type t::View { term t0 = u8 term t1 = core::slice::RefSlice<t0> variant(t1) }
    type core::str::RefStr { variant(non_null, usize) }
    type core::slice::RefSlice<t0> { variant(non_null, usize) }
    type core::slice::MutSlice<t0> { variant(non_null, usize) }";
    passes("lends", interface, mir);
}

/// The interface and the MIR of a crate that takes and gives each kind of array, and one whose private fields have the other kinds.
fn arrays() -> (String, String) {
    let mut interface = "public_fn t::none {
        parameter it \"[u8; 0]\"
        result \"[u8; 0]\"
    }
    public_fn t::maybe {
        parameter it \"Option<[u8; 4]>\"
        result \"Option<[u8; 4]>\"
    }
    public_fn t::all {
        parameter it \"Vec<[u16; 2]>\"
        result \"Vec<[u16; 2]>\"
    }
    public_fn t::block {
        parameter it \"Block\" \"t::Block\"
        result \"Block\" \"t::Block\"
    }
    public_fn t::open {
        parameter hash \"[u8; 32]\"
        parameter body \"Vec<u8>\"
        result \"Footer\" \"t::Footer\"
    }
    public_fn t::passed {
        parameter it \"Footer\" \"t::Footer\"
        result \"Footer\" \"t::Footer\"
    }
    public_fn t::kept {
        parameter it \"Option<Footer>\" \"t::Footer\"
        result \"Option<Footer>\" \"t::Footer\"
    }
    public_fn t::hash {
        parameter it \"&Footer\" \"t::Footer\"
        result \"[u8; 32]\"
    }
    public_type t::Block {
        derive \"Copy\"
        field \"small\" \"u8\" public
        field \"parts\" \"[u64; 2]\" public
        field \"hash\" \"[u8; 32]\" public
    }
    public_type t::Hash {
        derive \"Copy\"
        field \"bytes\" \"[u8; 32]\" private
    }
    public_type t::Footer {
        derive \"Drop\"
        drop \"t::impl-Drop-for-Footer::drop\"
        field \"hashes\" \"[Hash; 2]\" private
        field \"flags\" \"[bool; 3]\" private
        field \"words\" \"[usize; 2]\" private
        field \"body\" \"Vec<u8>\" private
    }
"
    .to_string();
    let mut mir = "fn t::none(_0: t0) -> t0 { term t0 = [u8; 0] return _0 }
    fn t::maybe(_0: t1) -> t1 { term t0 = [u8; 4] term t1 = core::option::Option<t0> return _0 }
    fn t::all(_0: t3) -> t3 {
        term t0 = [u16; 2] term t1 = alloc::alloc::Global term t2 = impl \"alloc::alloc::impl-Allocator-for-Global\"
        term t3 = alloc::vec::Vec<t0, t1, t2> return _0
    }
    fn t::block(_0: t0) -> t0 { term t0 = t::Block return _0 }
    fn t::open(_0: t0, _1: t4) -> t5 {
        term t0 = [u8; 32] term t1 = u8 term t2 = alloc::alloc::Global term t3 = impl \"alloc::alloc::impl-Allocator-for-Global\"
        term t4 = alloc::vec::Vec<t1, t2, t3> term t5 = t::Footer term t6 = t::Hash term t7 = [t6; 2] term t8 = [bool; 3] term t9 = [usize; 2]
        let _2: t6 let _3: t7 let _4: t8 let _5: t9 let _6: t5
        _2 = construct t6.0(_0)
        _3 = construct t7.0(_2, _2)
        _4 = construct t8.0(1:bool, 0:bool, 1:bool)
        _5 = construct t9.0(7:usize, 8:usize)
        _6 = construct t5.0(_3, _4, _5, _1)
        return _6
    }
    fn t::passed(_0: t0) -> t0 { term t0 = t::Footer return _0 }
    fn t::kept(_0: t1) -> t1 { term t0 = t::Footer term t1 = core::option::Option<t0> return _0 }
    fn t::hash(_0: non_null) -> t1 {
        term t0 = t::Footer term t1 = [u8; 32] let _1: t1
        _1 = load *(_0: t0).0.0[1:usize].0.0
        return _1
    }
    fn \"t::impl-Drop-for-Footer::drop\"(_0: non_null) -> unit {
        term t0 = t::Footer let _1: raw_pointer let _2: usize let _3: unit
        _1 = load *(_0: t0).0.3.0.0.0.0
        _2 = load *(_0: t0).0.3.0.0.0.1
        _3 = call \"heap::alloc::impl-Allocator-for-Heap::deallocate\"(_0, _1, _2, 1:usize)
        return _3
    }
    fn \"heap::alloc::impl-Allocator-for-Heap::deallocate\"(_0: non_null, _1: raw_pointer, _2: usize, _3: usize) -> unit { return 0:unit }
    type t::Block { term t0 = [u64; 2] term t1 = [u8; 32] variant(u8, t0, t1) }
    type t::Hash { term t0 = [u8; 32] variant(t0) }
    type t::Footer {
        term t0 = t::Hash term t1 = [t0; 2] term t2 = [bool; 3] term t3 = [usize; 2]
        term t4 = u8 term t5 = alloc::alloc::Global term t6 = impl \"alloc::alloc::impl-Allocator-for-Global\"
        term t7 = alloc::vec::Vec<t4, t5, t6> variant(t1, t2, t3, t7)
    }
    type core::option::Option<t0> { variant() variant(t0) }
    type alloc::vec::Vec<t0, t1, t2> { term t3 = alloc::vec::Header<t0> variant(t3, t1) }
    type alloc::vec::Header<t0> { variant(non_null, usize, usize) }
    type alloc::alloc::Global { variant() }
"
    .to_string();
    for (name, own, written) in [
        ("i8", "i8", "i8"),
        ("u8", "u8", "u8"),
        ("i16", "i16", "i16"),
        ("u16", "u16", "u16"),
        ("i32", "i32", "i32"),
        ("u32", "u32", "u32"),
        ("i64", "i64", "i64"),
        ("u64", "u64", "u64"),
        ("f32", "f32", "f32"),
        ("f64", "f64", "f64"),
        ("nan_f32", "maybe_nan_f32", "MaybeNan<f32>"),
        ("nan_f64", "maybe_nan_f64", "MaybeNan<f64>"),
    ] {
        writeln!(
            mir,
            "fn t::same_{name}(_0: t1) -> t1 {{ term t0 = {own} term t1 = [t0; 3] return _0 }}"
        )
        .expect("room");
        writeln!(interface, "public_fn t::same_{name} {{\nparameter it \"[{written}; 3]\"\nresult \"[{written}; 3]\"\n}}").expect("room");
    }
    (interface, mir)
}

/// JavaScript has each array of numbers as a typed array of just as many, and never sees what a private field is made of.
#[test]
fn fixed_size_arrays() {
    let (interface, mir) = arrays();
    let package = rattle_fixtures::package("t", &interface, &mir).expect("a package");
    let exports = package.interface.functions.keys().cloned().collect();
    let source = Source::new(package, exports, vec![], Default::default()).expect("a source");
    let level = |level: Level| {
        let source = &source;
        move || {
            let out = tempfile::tempdir().expect("a folder");
            build(source, level, out.path());
            let own = include_str!("web/arrays.mts");
            fs::write(out.path().join("arrays.mts"), own).expect("a file");
            engines::succeeds(
                Command::new("tsc")
                    .args(["--strict", "--module", "nodenext", "--noEmit"])
                    .args(["--lib", "esnext,esnext.disposable,dom", "arrays.mts"])
                    .current_dir(out.path()),
            );
            let given = json!({ "run": "arrays", "folder": out.path() });
            for seen in everywhere(&Engine::ALL, &given) {
                assert_eq!(seen, json!(true), "{level:?}");
            }
        }
    };
    at_once(vec![level(Level::Speed), level(Level::Size)]);
}

/// What Rattle's interpreter recorded of the exports of `boundary` with an array of their own or in a public field.
#[test]
fn recorded_arrays() {
    let folder = source("boundary");
    let exports = [
        "scaled",
        "impl-Message::new",
        "impl-Message::number",
        "impl-Message::into_parts",
    ];
    let exports = exports.map(|it| format!("boundary::values::{it}")).to_vec();
    let source = Source::read(&folder, exports).expect("its sources");
    let out = tempfile::tempdir().expect("a folder");
    build(&source, Level::Speed, out.path());
    let given = json!({ "run": "recorded", "folder": out.path(), "crate": folder });
    for seen in everywhere(&Engine::ALL, &given) {
        assert!(seen["calls"].as_u64() >= Some(4), "{seen}");
        for (name, wanted) in [
            ("wrong", json!(0)),
            ("uncalled", json!([])),
            ("left", json!(0)),
        ] {
            assert_eq!(seen[name], wanted, "{seen}");
        }
    }
}

/// Replays the recorded nullable borrowed calls against every web engine.
#[test]
fn recorded_optional_borrowed_handles() {
    let folder = source("boundary");
    let exports = [
        "owned::joined",
        "owned::impl-Journal::new",
        "owned::impl-Journal::push",
        "owned::impl-Journal::take",
        "owned::impl-Journal::append",
        "owned::impl-Journal::finish",
    ];
    let exports = exports.map(|it| format!("boundary::{it}")).to_vec();
    let source = Source::read(&folder, exports).expect("its sources");
    let out = tempfile::tempdir().expect("a folder");
    build(&source, Level::Speed, out.path());
    let given = json!({ "run": "recorded", "folder": out.path(), "crate": folder });
    for seen in everywhere(&Engine::ALL, &given) {
        assert_eq!(seen["wrong"], json!(0), "{seen}");
        assert_eq!(seen["left"], json!(0), "{seen}");
    }
}

/// Memory that runs out takes nothing from the caller: each handle that a call would have consumed is as before.
#[test]
fn a_call_without_memory_changes_nothing() {
    let interface = "public_fn t::taken {
        parameter it \"Pair\" \"t::Pair\"
        parameter by \"u128\"
        result \"Pair\" \"t::Pair\"
    }
    public_fn t::all {
        lifetime \"a\"
        parameter it \"&'a [Pair]\" \"t::Pair\"
        result \"&'a [Pair]\" \"t::Pair\"
    }
    public_type t::Pair {
        derive \"Drop\"
        drop \"t::impl-Drop-for-Pair::drop\"
        field \"left\" \"Vec<u8>\" public
        field \"right\" \"Vec<u8>\" public
    }";
    let mir = "fn t::taken(_0: t0, _1: u128) -> t0 { term t0 = t::Pair return _0 }
    fn t::all(_0: t1) -> t1 { term t0 = t::Pair term t1 = core::slice::RefSlice<t0> return _0 }
    fn \"t::impl-Drop-for-Pair::drop\"(_0: non_null) -> unit {
        term t0 = t::Pair let _1: raw_pointer let _2: usize let _3: unit
        _1 = load *(_0: t0).0.0.0.0.0.0
        _2 = load *(_0: t0).0.0.0.0.0.1
        _3 = call \"heap::alloc::impl-Allocator-for-Heap::deallocate\"(_0, _1, _2, 1:usize)
        _1 = load *(_0: t0).0.1.0.0.0.0
        _2 = load *(_0: t0).0.1.0.0.0.1
        _3 = call \"heap::alloc::impl-Allocator-for-Heap::deallocate\"(_0, _1, _2, 1:usize)
        return _3
    }
    fn \"heap::alloc::impl-Allocator-for-Heap::deallocate\"(_0: non_null, _1: raw_pointer, _2: usize, _3: usize) -> unit { return 0:unit }
    type t::Pair {
        term t0 = u8 term t1 = alloc::alloc::Global term t2 = impl \"alloc::alloc::impl-Allocator-for-Global\"
        term t3 = alloc::vec::Vec<t0, t1, t2> variant(t3, t3)
    }
    type core::slice::RefSlice<t0> { variant(non_null, usize) }
    type alloc::vec::Vec<t0, t1, t2> { term t3 = alloc::vec::Header<t0> variant(t3, t1) }
    type alloc::vec::Header<t0> { variant(non_null, usize, usize) }
    type alloc::alloc::Global { variant() }";
    passes("exhausted", interface, mir);
}

/// There is one thread, whose own memory is a plain global.
#[test]
fn a_thread_local() {
    let mir = "fn t::swapped(_0: u32) -> u32 {
        let _1: non_null let _2: u32
        _1 = thread_local_pointer t::KEPT
        _2 = load *(_1: u32)
        store *(_1: u32) = _0
        return _2
    }
    thread_local t::KEPT: u32 { }";
    let options = Wasm32Options::default();
    let request = Request {
        exports: &["t::swapped".to_string()],
        ..Request::default()
    };
    let text = kit::translate(mir, &request, &options).expect("a module");
    let work = tempfile::tempdir().expect("a folder");
    let module = work.path().join("module.ll");
    fs::write(&module, &text).expect("a file");
    let mut opt = Command::new("opt");
    engines::succeeds(opt.args(["-passes=verify", "-disable-output"]).arg(&module));
    let interface = "public_fn t::swapped {\nparameter it \"u32\"\nresult \"u32\"\n}\n";
    passes("kept", interface, mir);
}

/// Two objects of one call, a borrow that ended, and slices that overlap.
#[test]
fn aliases() {
    let folder = source("boundary");
    let mut exports = Crate::read(&folder).expect("its MIR").exports;
    exports.retain(|it| {
        it.contains("impl-Journal::")
            && ["new", "push", "append", "bytes", "finish"].contains(&kit::end(it))
    });
    // No language gets this one, which borrows a slice to change and another to read.
    exports.push("boundary::cases::copied".into());
    let boundary = Source::read(&folder, exports).expect("its sources");
    let out = tempfile::tempdir().expect("a folder");
    build(&boundary, Level::Speed, out.path());
    let given = json!({ "run": "shared", "folder": out.path(), "borrows": true });
    for seen in everywhere(&Engine::ALL, &given) {
        assert_eq!(seen, json!(true));
    }
}

/// A module has one description of itself, whose schema its binding knows.
#[test]
fn the_contract() {
    let folder = source("varint");
    let exports = Crate::read(&folder).expect("its MIR").exports;
    let source = Source::read(&folder, exports).expect("its sources");
    let out = tempfile::tempdir().expect("a folder");
    build(&source, Level::Speed, out.path());
    let given = json!({ "run": "shared", "contract": out.path() });
    for seen in everywhere(&Engine::ALL, &given) {
        assert_eq!(seen, json!(true));
    }
}

/// What ships of the JavaScript is the same program as its source, by Bun's parser.
#[test]
fn stripped_javascript_is_its_source() {
    let folder = source("varint");
    let exports = Crate::read(&folder).expect("its MIR").exports;
    let source = Source::read(&folder, exports).expect("its sources");
    let out = tempfile::tempdir().expect("a folder");
    build(&source, Level::Size, out.path());
    let given = json!({ "run": "stripped", "files": [
        [own().join("web.mjs"), out.path().join("index.mjs")],
        [own().join("../snek-ts/src/shared.mjs"), out.path().join("shared.mjs")],
    ] });
    assert_eq!(everywhere(&[Engine::Bun], &given), [json!(true)]);
}

/// `load()` uses `node:fs/promises` only for `file:` URLs in Node-compatible runtimes (without
/// falling back to `fetch` on failure), uses `fetch` for non-Node `file:` realms, and bundles for
/// browsers without leaking static `node:fs` imports.
#[test]
fn load_picks_host_transport() {
    let folder = source("varint");
    let exports = Crate::read(&folder).expect("its MIR").exports;
    let source = Source::read(&folder, exports).expect("its sources");
    let out = tempfile::tempdir().expect("a folder");
    build(&source, Level::Size, out.path());
    let missing = tempfile::tempdir().expect("a folder");
    for name in ["index.mjs", "shared.mjs"] {
        fs::copy(out.path().join(name), missing.path().join(name)).expect("copied binding");
    }
    let node_given = json!({
        "run": "loadNode",
        "folder": out.path(),
        "missing": missing.path(),
    });
    assert_eq!(everywhere(&[Engine::Node], &node_given), [json!(true)]);
    let bundle_given = json!({ "run": "bundle", "folder": out.path() });
    assert_eq!(everywhere(&[Engine::Bun], &bundle_given), [json!(true)]);
}

// ---- Size

/// What a page may load for MoQ's messages, gzipped: https://github.com/kixel-ai/snek/issues/173.
const BUDGET: u64 = 40 * 1024;

/// The files of a package that a page loads, and the declarations that it doesn't.
const LOADED: [&str; 3] = ["index.wasm", "index.mjs", "shared.mjs"];
const DECLARATIONS: [&str; 2] = ["index.d.ts", "index.d.mts"];

/// The size of each loaded file by `gzip -9`, as text, or as an error if they have more bytes than this in all.
fn within(budget: u64, folder: &Path) -> Result<(u64, String), String> {
    let mut found: Vec<String> = fs::read_dir(folder)
        .expect("a package")
        .map(|it| it.expect("a file").file_name().into_string().expect("text"))
        .collect();
    found.sort();
    let mut known = [&LOADED[..], &DECLARATIONS].concat();
    known.sort_unstable();
    if found != known {
        return Err(format!(
            "the package has {found:?}, and the budget is of {known:?}"
        ));
    }
    let mut total = 0;
    let mut report = String::new();
    for name in LOADED {
        // Without the file's name and time, which would be in the output.
        let zipped = Command::new("gzip")
            .args(["-9", "-n", "-c"])
            .arg(folder.join(name))
            .output()
            .expect("gzip");
        assert!(zipped.status.success(), "{zipped:?}");
        let size = zipped.stdout.len() as u64;
        total += size;
        writeln!(report, "{name:>12} {size:>7}").expect("room");
    }
    writeln!(report, "{:>12} {total:>7} of {budget}", "total").expect("room");
    match total <= budget {
        true => Ok((total, report)),
        false => Err(format!(
            "{} bytes over the budget\n{report}",
            total - budget
        )),
    }
}

/// The smallest package of these functions of `moq_wire::messages`.
fn messages(wanted: impl Fn(&str) -> bool) -> (usize, tempfile::TempDir) {
    let folder = source("moq_wire");
    let mut exports = Crate::read(&folder).expect("its MIR").exports;
    exports.retain(|it| it.strip_prefix("moq_wire::messages::").is_some_and(&wanted));
    let count = exports.len();
    let source = Source::read(&folder, exports).expect("its sources");
    // As `snek js` does, which sorts the exports.
    let source = Source::join(vec![source]).expect("one crate");
    let out = tempfile::tempdir().expect("a folder");
    build(&source, Level::Size, out.path());
    (count, out)
}

#[test]
fn messages_fit_their_budget() {
    let (count, out) = messages(|it| {
        ["read_", "write_"]
            .iter()
            .any(|start| it.starts_with(start))
    });
    assert_eq!(
        count, 14,
        "a reader and a writer for each of seven messages"
    );
    let (total, report) = within(BUDGET, out.path()).unwrap_or_else(|it| panic!("{it}"));
    // Tests that pass show nothing that they print, but what goes to the stream itself.
    std::io::Write::write_all(&mut std::io::stderr(), report.as_bytes()).expect("stderr");

    // It is of each byte, and of each file.
    assert!(within(total, out.path()).is_ok());
    let error = within(total - 1, out.path()).expect_err("a byte too many");
    assert!(error.starts_with("1 bytes over the budget\n"), "{error}");
    fs::write(out.path().join("more.mjs"), "").expect("a file");
    let error = within(BUDGET, out.path()).expect_err("an unknown file");
    assert!(error.contains("more.mjs"), "{error}");
}

/// The generic functions have every message of each version, which is more than the budget.
#[test]
fn a_package_over_the_budget_is_refused() {
    let (count, out) = messages(|it| ["read", "write"].contains(&it));
    assert_eq!(count, 2);
    let error = within(BUDGET, out.path()).expect_err("a package over the budget");
    assert!(error.contains(" over the budget\n"), "{error}");
    for name in LOADED {
        assert!(error.contains(name), "{error}");
    }
}
