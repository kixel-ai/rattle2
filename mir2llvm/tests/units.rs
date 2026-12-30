//! How a program is split into units, and which calls of Rust are refused. None of this needs LLVM: `tests/check.rs` runs what it
//! makes.

#[allow(dead_code, reason = "`check.rs` uses the rest")]
mod kit;

use mir2llvm::{Module, NativeOptions, NativeTarget, Request};
use rattle_ir::pkg;
use rattle_ir::syntax::Program;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroUsize;
use std::path::Path;

fn whole() -> Value {
    let json = std::fs::read("tests/shims/example.json").expect("what `rattle/hosted.sh` wrote");
    serde_json::from_slice(&json).expect("it's JSON")
}

fn program(whole: &Value) -> Program {
    pkg::hosted(whole.to_string().as_bytes()).expect("a program")
}

fn options(target: NativeTarget) -> NativeOptions {
    NativeOptions::new(target)
}

fn units(count: usize) -> Vec<Module> {
    let request = Request {
        exports: &["hosted_example::run".to_string()],
        ..Request::default()
    };
    let count = NonZeroUsize::new(count).expect("some");
    let options = options(NativeTarget::LinuxArm64);
    mir2llvm::translate_units(&program(&whole()), &request, &options, count).expect("its units")
}

/// The names that a module has in lines such as `define KIND … @NAME(` and `@NAME = KIND …`.
fn names(module: &Module, is_wanted: impl Fn(&str) -> bool) -> Vec<String> {
    let lines = module.text.lines().filter(|it| is_wanted(it));
    let name = |line: &str| {
        let (_, rest) = line.split_once('@').expect("a name");
        let end = rest.find(['(', ' ']).expect("its end");
        rest[..end].to_string()
    };
    lines.map(name).collect()
}

fn is_defined(line: &str, linkage: &str) -> bool {
    line.starts_with(&format!("define {linkage} "))
        || line.starts_with('@') && line.contains(&format!(" = {linkage} "))
}

#[test]
fn each_name_has_one_place() {
    for count in [1, 4, 64] {
        let units = units(count);
        assert_eq!(units.len(), count);
        let mut places = BTreeMap::new();
        for (index, unit) in units.iter().enumerate() {
            for it in names(unit, |it| is_defined(it, "hidden")) {
                assert_eq!(places.insert(it.clone(), index), None, "{it} has two");
            }
        }
        let mut used = BTreeSet::new();
        for (index, unit) in units.iter().enumerate() {
            let is_elsewhere = |line: &str| {
                line.starts_with("declare hidden ")
                    || is_defined(line, "external hidden")
                    || is_defined(line, "available_externally hidden")
            };
            for it in names(unit, is_elsewhere) {
                assert!(places.get(&it).is_some_and(|own| *own != index), "{it}");
                used.insert(it);
            }
        }
        // Nothing is `hidden` without a need, so that LLVM can drop it once it is inlined.
        assert!(places.keys().eq(used.iter()));
        assert_eq!(places.is_empty(), count == 1);
        for unit in &units[1..] {
            let exports = names(unit, |it| {
                it.starts_with("define ") && !it.contains("fastcc")
            });
            assert!(exports.is_empty(), "{exports:?}");
        }
    }
}

#[test]
fn units_are_alike_each_time_and_as_large() {
    let text = |all: &[Module]| -> Vec<String> { all.iter().map(|it| it.text.clone()).collect() };
    let first = units(8);
    assert_eq!(text(&first), text(&units(8)));
    // Without the copies, none has much more than its part.
    let own = |it: &Module| {
        let functions = it.text.split("\n; ");
        let functions = functions
            .filter(|it| it.contains("\ndefine internal ") || it.contains("\ndefine hidden "));
        functions.map(str::len).sum::<usize>()
    };
    let sizes: Vec<usize> = first.iter().map(own).collect();
    let total: usize = sizes.iter().sum();
    assert!(sizes.iter().all(|it| *it < total / 4), "{sizes:?}");
}

/// More units than there are items leaves some of them empty.
#[test]
fn units_can_be_empty() {
    let mir = std::fs::read_to_string("tests/local.mir").expect("a text of ours");
    let program = rattle_ir::parse::parse(&mir).expect("a program");
    let request = Request {
        exports: &["local::next".to_string()],
        ..Request::default()
    };
    let count = NonZeroUsize::new(5).expect("some");
    let options = options(NativeTarget::LinuxArm64);
    let units = mir2llvm::translate_units(&program, &request, &options, count).expect("its units");
    let has_code = units.iter().filter(|it| it.text.contains("define "));
    assert_eq!((units.len(), has_code.count()), (5, 1));
}

#[track_caller]
fn refused(whole: &Value, path: &str, target: NativeTarget, why: &str) {
    let request = Request {
        exports: &[path.to_string()],
        ..Request::default()
    };
    let program = program(whole);
    let error = mir2llvm::translate(&program, &request, options(target)).expect_err(why);
    assert!(error.contains(why), "{error}");
    let two = NonZeroUsize::new(2).expect("some");
    let other = mir2llvm::translate_units(&program, &request, &options(target), two);
    assert_eq!(other.expect_err(why), error);
}

/// The example, but with this type for the result of a function.
fn with_result(path: &str, terms: Value, result: &str) -> Value {
    let mut whole = whole();
    let items = whole["program"].as_array_mut().expect("its items");
    let found = items.iter_mut().find_map(|it| {
        let own = it.get_mut("function")?;
        (own["name"] == path).then_some(own)
    });
    let own = found.expect("the function");
    own["generics"]["terms"] = terms;
    let old = std::mem::replace(&mut own["result"], result.into());
    let locals = own["variables"].as_array_mut().expect("its locals");
    assert_eq!(locals[0], old);
    locals[0] = result.into();
    whole
}

#[test]
fn what_a_shim_cannot_take() {
    let host = NativeTarget::LinuxArm64;
    let to = "to or from an `extern \"Rust\"` function";
    refused(
        &whole(),
        "hosted_example::unsupported",
        host,
        &format!("no translation for u128 {to}"),
    );
    let result = |terms: Value, result: &str, why: &str| {
        let whole = with_result("hosted_example::live", terms, result);
        refused(&whole, "hosted_example::live", host, why);
    };
    // Neither is opaque, and nothing says how Rust has them.
    result(
        json!([{ "type": "u8" }, { "named": ["core::option::Option", [0]] }]),
        "t1",
        &format!("no translation for core::option::Option<u8> {to}"),
    );
    result(
        json!([{ "named": ["hosted_example::Triangle", []] }]),
        "t0",
        &format!("no translation for hosted_example::Triangle {to}"),
    );
    // Where a pair goes to memory of the caller's.
    refused(
        &whole(),
        "hosted_example::as_str",
        NativeTarget::WindowsX64,
        "no translation for a slice from Rust on windows-x64",
    );
}

/// The list of slices has to agree with the types, or a length would go in another's register.
#[test]
fn a_shim_whose_slices_are_others() {
    let mut whole = whole();
    let shims = whole["shims"].as_array_mut().expect("its shims");
    for it in shims {
        for slice in it["slices"].as_array_mut().expect("a list") {
            *slice = json!(slice != true);
        }
    }
    for (path, name) in [("say", "core::str::RefStr"), ("next", "u32")] {
        let why = format!("its shim doesn't take {name} as MIR has it");
        refused(
            &whole,
            &format!("hosted_example::{path}"),
            NativeTarget::LinuxArm64,
            &why,
        );
    }
}

/// Nothing of a proven crate can come with shims.
#[test]
fn a_package_has_none() {
    let package = Path::new("../rattle/spike");
    let own = kit::Crate::read(package).expect("a crate");
    assert!(own.package.program.shims.is_empty());
}
