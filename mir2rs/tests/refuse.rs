//! That each construct with no translation is refused, by name.

use std::path::Path;

/// Puts a statement in a function with a few locals, and translates it.
fn translate(statement: &str) -> Result<String, String> {
    let mir = format!(
        "fn f(_0: usize, _1: non_null) -> usize {{ term t0 = Pair::P let _2: u32 let _3: bool let _4: t0 let _5: f32 {statement} return _0 }}
         type Pair::P {{ variant(u8, u32) }}"
    );
    mir2rs::translate(&mir, &["f".to_string()])
}

#[track_caller]
fn refuses(statement: &str, message: &str) {
    let error = translate(statement).expect_err(statement);
    assert!(error.contains(message), "{statement}: {error}");
}

#[test]
fn constructs_without_a_rule() {
    assert!(translate("_2 = load *(_1: t0).0.1").is_ok());

    refuses(
        "_2 = neg u32 _2",
        "no translation for the operator `Neg` on `u32`",
    );
    refuses(
        "_2 = vector other swizzle",
        "no translation for `vector swizzle`",
    );
    refuses(
        "_2 = intrinsic spawn(_1, _2)",
        "no translation for `intrinsic spawn`",
    );
    refuses(
        "_2 = intrinsic made_up.u32(_2)",
        "no translation for `intrinsic made_up",
    );
    refuses(
        "_3 = add.wrapping bool _3, _3",
        "no translation for the operator `Add(Wrapping)` on `bool`",
    );
    refuses("_2 = load *(_1: u32)[_0]", "isn't an array");
}

#[test]
fn text_that_no_compiler_would_print() {
    refuses("_2 = _0", "u32");
    refuses("_2 = 4294967296:u32", "doesn't fit");
    refuses("_9 = _0", "there is no local _9");
    refuses("_2 = extract _4.0.7", "no field");
    refuses("_0 = call g(_0)", "the function g isn't in the input");
    refuses("exit 0", "leaves the function");
    let error = mir2rs::translate("fn f(_0: usize", &[]).expect_err("half a function");
    assert!(error.contains("the text ends early"), "{error}");
}

#[test]
fn layouts_without_a_rule() {
    let with = |item: &str| {
        let mir = format!(
            "fn f(_0: usize) -> usize {{ term t0 = T::T let _1: t0 return _0 }} type T::T {{ {item} }}"
        );
        mir2rs::translate(&mir, &["f".to_string()]).expect_err(item)
    };
    let error = with("variant(u8, u8) order [0, 0]");
    assert!(error.contains("each field once"), "{error}");
    let error = with("term t0 = [t0; 4] variant(t0)");
    assert!(error.contains("there is no term t0"), "{error}");
}

// ---- What safe Rust can call

/// Writes a crate with one function `c::f` whose source and MIR are these.
fn export(interface: &str, mir: &str, extra: &str) -> Result<String, String> {
    let folder = tempfile::tempdir().expect("a folder");
    let write = |name: &str, text: &str| {
        std::fs::write(folder.path().join(name), text).expect("a file");
    };
    write(
        "mir2rs.toml",
        &format!("mir = \".\"\nexports = [\"c::f\"]\n{extra}"),
    );
    write("program.mir", mir);
    write("interface.txt", interface);
    write("sources.sha256", "");
    let files = mir2rs::generate(&folder.path().join("mir2rs.toml"))?;
    let (_, api) = files
        .into_iter()
        .find(|(path, _)| path.ends_with(Path::new("src/api.rs")))
        .expect("the safe functions");
    Ok(api)
}

const IDENTITY: &str = "fn c::f(_0: u32) -> u32 { return _0 }";

#[track_caller]
fn cannot_export(interface: &str, mir: &str, message: &str) {
    let error = export(interface, mir, "").expect_err(interface);
    assert!(error.contains(message), "{interface}: {error}");
}

fn function(lines: &str) -> String {
    format!("public_fn c::f {{\n{lines}\n}}\n")
}

#[test]
fn what_a_function_asks_of_a_caller() {
    let plain = "parameter \"u32\"\nresult \"u32\"";
    let with = |line: &str| function(&format!("{plain}\n{line}"));
    let api = export(&with("clause \"ensures\""), IDENTITY, "").expect("a safe function");
    assert!(api.contains("pub fn f(a0: u32) -> u32"), "{api}");

    cannot_export("", IDENTITY, "it isn't a public function");
    cannot_export(&with("unsafe"), IDENTITY, "it is `unsafe`");
    cannot_export(
        &with("clause \"requires\""),
        IDENTITY,
        "it has a `requires`",
    );
    cannot_export(
        &with("clause \"requires*\""),
        IDENTITY,
        "it has a `requires*`",
    );
    cannot_export(
        &with("clause \"ghost\""),
        IDENTITY,
        "no translation for its `ghost`",
    );
    cannot_export(
        &with("clause \"where\""),
        IDENTITY,
        "no translation for its `where`",
    );
    cannot_export(
        &with("generic \"T\""),
        IDENTITY,
        "its generic parameter or bound `T`",
    );
}

#[test]
fn types_that_safe_rust_cannot_give() {
    let takes = |ty: &str| function(&format!("parameter \"{ty}\"\nresult \"u32\""));
    let mir = |ty: &str| format!("fn c::f(_0: {ty}) -> u32 {{ return 0:u32 }}");
    let dynamic =
        "fn c::f(_0: t1) -> u32 { term t0 = unit term t1 = core::object::MutDyn<t0> return 0:u32 }
        type core::object::MutDyn<t0> { variant(non_null, non_null) }";

    cannot_export(
        &takes("u64"),
        &mir("u32"),
        "`u64` in the source is u32 in its MIR",
    );
    assert!(export(&takes("f32"), &mir("f32"), "").is_ok());
    assert!(export(&takes("MaybeNan<f32>"), &mir("maybe_nan_f32"), "").is_ok());
    cannot_export(
        &takes("&u8"),
        &mir("non_null"),
        "no rule for what its reference leads to",
    );
    cannot_export(&takes("Vec<u8>"), &mir("u32"), "it has generic arguments");
    cannot_export(
        &takes("fn(u8)"),
        &mir("non_null"),
        "no safe Rust type for `fn(u8)`",
    );
    cannot_export(
        &takes("&mut (dyn FnMut(u8) -> bool + Drop)"),
        dynamic,
        "may have a `requires`",
    );
    cannot_export(
        &takes("&mut (dyn FnMut(u8) + Unconditional + Send)"),
        dynamic,
        "Rust's closure may not be `Send`",
    );
    assert!(export(&takes("&mut (dyn FnMut(u8) + Unconditional)"), dynamic, "").is_ok());
    // Rust's wrapper only has the closure for one call.
    cannot_export(
        &takes("&'a mut (dyn FnMut(u8) + Unconditional)"),
        dynamic,
        "could be kept after the call",
    );
    let keeps =
        function("parameter \"&mut (dyn FnMut(u8) + Unconditional)\"\nresult \"Option<Hook<'_>>\"");
    cannot_export(&keeps, dynamic, "its result could keep the callback");
}

#[test]
fn types_whose_invariant_safe_rust_could_break() {
    let mir = "fn c::f(_0: t0) -> u32 { term t0 = c::T return 0:u32 } type c::T { variant(u32) }";
    let with = |lines: &str| {
        let takes = function("parameter \"T\"\nresult \"u32\"");
        format!("{takes}public_type c::T {{\n{lines}\n}}\n")
    };
    let api = export(
        &with("derive \"Copy\"\nfield \"n\" \"u32\" public"),
        mir,
        "",
    );
    assert!(api.expect("a plain type").contains("pub struct T(mir::"));

    let takes = function("parameter \"T\"\nresult \"u32\"");
    cannot_export(&takes, mir, "`T` in the source is c::T in its MIR");
    cannot_export(
        &with("derive \"Copy\"\nfield \"n\" \"u32\" public invariant"),
        mir,
        "its invariant mentions its public field `n`",
    );
    cannot_export(&with("field \"n\" \"u32\" private"), mir, "it is linear");
    cannot_export(&with("derive \"Drop\""), mir, "isn't `Copy`");
    cannot_export(
        &with("generic \"T\"\nderive \"Copy\""),
        mir,
        "generic parameter or bound `T`",
    );
    let bounded = with("derive \"Copy\"") + "public_impl c \"From<u32>\" for \"T\" where\n";
    cannot_export(
        &bounded,
        mir,
        "its `From<u32> for T`: no translation for its bounds",
    );
    let missing = with("derive \"Copy\"") + "public_impl c \"From<u32>\" for \"T\"\n";
    cannot_export(&missing, mir, "its MIR has 0 functions for it");
}

#[test]
fn other_crates() {
    let mir = "fn c::f(_0: u32) -> u32 { let _1: u32 _1 = call d::g(_0) return _1 }
        fn d::g(_0: u32) -> u32 { return _0 }";
    let plain = function("parameter \"u32\"\nresult \"u32\"");
    cannot_export(&plain, mir, "the crate d, which has no interface here");
    assert!(export(&plain, mir, "[stand-ins]\nd = \"real::d\"").is_ok());

    let pointers =
        "fn c::f(_0: u32) -> u32 { term t0 = u8 let _1: non_null _1 = call d::g(_0) return _0 }
        fn d::g(_0: u32) -> non_null { let _1: non_null return _1 }";
    let error = export(&plain, pointers, "[stand-ins]\nd = \"real::d\"").expect_err("a pointer");
    assert!(
        error.contains("a stand-in takes and gives only numbers"),
        "{error}"
    );
}
