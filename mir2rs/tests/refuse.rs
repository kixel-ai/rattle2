//! That each construct with no translation is refused, by name.

use std::path::PathBuf;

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
    let api = |(path, _): &(PathBuf, String)| path.ends_with("src/api.rs");
    let files = export_all(interface, mir, extra)?;
    let (_, text) = files.into_iter().find(api).expect("the safe functions");
    Ok(text)
}

fn export_all(interface: &str, mir: &str, extra: &str) -> Result<Vec<(PathBuf, String)>, String> {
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
    mir2rs::generate(&folder.path().join("mir2rs.toml"))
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
    let keeps = function(
        "parameter \"&mut (dyn FnMut(u8) + Unconditional)\"\nresult \"Option<Hook<'_>>\" \"c::Hook\"",
    );
    cannot_export(&keeps, dynamic, "its result could keep the callback");
}

#[test]
fn types_whose_invariant_safe_rust_could_break() {
    let mir = "fn c::f(_0: t0) -> u32 { term t0 = c::T return 0:u32 } type c::T { variant(u32) }";
    let with = |lines: &str| {
        let takes = function("parameter \"T\" \"c::T\"\nresult \"u32\"");
        format!("{takes}public_type c::T {{\n{lines}\n}}\n")
    };
    let api = export(
        &with("derive \"Copy\"\nfield \"n\" \"u32\" public"),
        mir,
        "",
    );
    assert!(api.expect("a plain type").contains("pub struct T(mir::"));

    let takes = function("parameter \"T\" \"c::T\"\nresult \"u32\"");
    cannot_export(&takes, mir, "`T` in the source is c::T in its MIR");
    cannot_export(
        &with("derive \"Copy\"\nfield \"n\" \"u32\" public invariant"),
        mir,
        "its invariant mentions its public field `n`",
    );
    cannot_export(&with("field \"n\" \"u32\" private"), mir, "it is linear");
    // Only what the compiler found counts, which has the path of the destructor.
    cannot_export(&with("derive \"Drop\""), mir, "it is linear");
    cannot_export(&with("send\nsync"), mir, "it is linear");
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

/// A type with a destructor, and a function `c::f` that takes a pointer.
const OWNED: &str = "fn c::f(_0: non_null) -> non_null { term t0 = c::T return _0 }
    fn c::drop(_0: non_null) -> unit { return 0:unit }
    type c::T { variant(u32) }";

fn owned(function_lines: &str, type_lines: &str) -> String {
    let function = function(function_lines);
    format!(
        "{function}public_type c::T {{\n{}\n}}\n",
        type_lines.trim_end()
    )
}

#[test]
fn owned_types_and_their_markers() {
    let method =
        "on \"T\" \"c::T\"\nreceiver \"&mut self\" \"c::T\"\nresult \"&mut Self\" \"c::T\"";
    let api = |lines: &str| {
        let text = owned(method, &format!("drop \"c::drop\"\n{lines}"));
        export(&text, OWNED, "").expect("an owned type")
    };
    let plain = api("");
    for part in [
        "impl T {",
        "pub fn f(&mut self) -> &mut Self",
        "pub struct T(core::cell::UnsafeCell<mir::",
        "impl Drop for T {",
        "PhantomData<(*mut (),)>",
    ] {
        assert!(plain.contains(part), "{part}: {plain}");
    }
    assert!(!plain.contains("unsafe impl"), "{plain}");
    let sent = api("send");
    assert!(sent.contains("unsafe impl Send for T {}") && !sent.contains("Sync for"));
    let synced = api("sync");
    assert!(synced.contains("unsafe impl Sync for T {}") && !synced.contains("Send for"));

    // Its signature doesn't mention the type.
    let associated = "on \"T\" \"c::T\"\nparameter \"u32\"\nresult \"u32\"";
    let mir = IDENTITY.to_string() + OWNED.split_once("return _0 }").expect("its rest").1;
    let api = export(&owned(associated, "drop \"c::drop\""), &mir, "").expect("a function");
    assert!(
        api.contains("pub fn f(a0: u32)") && api.contains("pub struct T("),
        "{api}"
    );
    cannot_export(&owned(associated, "send"), &mir, "it is linear");

    let with = |drop: &str| owned(method, &format!("drop \"{drop}\""));
    cannot_export(&with("c::missing"), OWNED, "c::missing isn't in the input");
    cannot_export(&with("c::f"), OWNED, "takes more than its address");
}

#[test]
fn methods_and_references_without_a_rule() {
    let drop = "drop \"c::drop\"";
    let method = |lines: &str| owned(&format!("on \"T\" \"c::T\"\n{lines}"), drop);
    for receiver in ["&pin mut self", "self: Box<Self>"] {
        let text = method(&format!(
            "receiver \"{receiver}\" \"c::T\"\nresult \"&T\" \"c::T\""
        ));
        cannot_export(&text, OWNED, "no translation for its receiver");
    }
    let bad = |clause: &str| {
        method(&format!(
            "receiver \"&self\" \"c::T\"\nresult \"&T\" \"c::T\"\n{clause}"
        ))
    };
    cannot_export(&bad("clause \"requires\""), OWNED, "it has a `requires`");
    cannot_export(
        &bad("generic \"U\""),
        OWNED,
        "generic parameter or bound `U`",
    );

    // MIR has only an address, so where it leads has to come from the compiler.
    let takes = |ty: &str| owned(&format!("parameter {ty}\nresult \"&T\" \"c::T\""), drop);
    assert!(export(&takes("\"&T\" \"c::T\""), OWNED, "").is_ok());
    cannot_export(&takes("\"&T\""), OWNED, "isn't the name of a public type");
    cannot_export(
        &takes("\"&T\" \"c::Other\""),
        OWNED,
        "isn't the name of a public type",
    );
    cannot_export(
        &takes("\"&T\" \"c::m::T\""),
        OWNED,
        "`T` in the source is c::m::T",
    );
    cannot_export(
        &takes("\"&T\" \"c::T\" \"c::T\""),
        OWNED,
        "doesn't name c::T",
    );
    cannot_export(
        &takes("\"&Self\" \"c::T\""),
        OWNED,
        "no rule for what its reference leads to",
    );
    cannot_export(
        &takes("\"&&T\" \"c::T\""),
        OWNED,
        "no rule for what its reference leads to",
    );
    cannot_export(
        &takes("\"T\" \"c::T\""),
        OWNED,
        "`T` in the source is non_null",
    );

    let linear = owned("parameter \"&T\" \"c::T\"\nresult \"&T\" \"c::T\"", "send");
    cannot_export(&linear, OWNED, "it is linear");
    let exposed = owned(
        "parameter \"&T\" \"c::T\"\nresult \"&T\" \"c::T\"",
        &format!("field \"n\" \"u32\" public invariant\n{drop}"),
    );
    cannot_export(
        &exposed,
        OWNED,
        "its invariant mentions its public field `n`",
    );
    let converted = owned("parameter \"&T\" \"c::T\"\nresult \"&T\" \"c::T\"", drop)
        + "public_impl c \"From<&T>\" for \"u32\"\n";
    cannot_export(&converted, OWNED, "its MIR has 0 functions for it");
}

#[test]
fn a_borrow_cannot_carry_a_callback_away() {
    let dynamic = "fn c::f(_0: non_null, _1: t1) -> non_null { term t0 = unit term t1 = core::object::MutDyn<t0> return _0 }
        fn c::drop(_0: non_null) -> unit { return 0:unit }
        type core::object::MutDyn<t0> { variant(non_null, non_null) }
        type c::T { variant(u32) }";
    let with = |callback: &str| {
        let lines = format!(
            "on \"T\" \"c::T\"\nreceiver \"&self\" \"c::T\"\nparameter \"{callback}\"\nresult \"&T\" \"c::T\""
        );
        owned(&lines, "drop \"c::drop\"")
    };
    let keeps = with("&mut (dyn FnMut(u8) + Unconditional)");
    cannot_export(&keeps, dynamic, "its result could keep the callback");

    // MIR doesn't say where that leads, so nothing could check that the closure takes the same.
    for callback in [
        "&mut (dyn FnMut(&T) + Unconditional)",
        "&mut (dyn FnMut(Option<&Self>) + Unconditional)",
        "&(dyn Fn() -> &T + Unconditional)",
    ] {
        cannot_export(
            &with(callback),
            dynamic,
            "no rule for a reference to a type of the crate in a callback",
        );
    }
}

/// `Ticket` has no `Drop` in `rattle/boundary`, and what Rattle's compiler found of it says so.
#[test]
fn a_real_linear_type() {
    let interface = include_str!("../../rattle/boundary/mir/interface.txt");
    let start = interface.find("public_type boundary::owned::Ticket {");
    let ticket = &interface[start.expect("the type")..];
    let ticket = &ticket[..ticket.find("\n}").expect("its end")];
    let text = function("parameter \"Ticket\" \"c::Ticket\"\nresult \"u32\"")
        + &ticket.replace("boundary::owned", "c")
        + "\n}\n";
    let mir = "fn c::f(_0: t0) -> u32 { term t0 = c::Ticket return 0:u32 } type c::Ticket { variant(u32) }";
    cannot_export(&text, mir, "it is linear");
}

#[test]
fn other_crates() {
    let mir = "fn c::f(_0: u32) -> u32 { let _1: u32 _1 = call d::g(_0) return _1 }
        fn d::g(_0: u32) -> u32 { return _0 }";
    let plain = function("parameter \"u32\"\nresult \"u32\"");
    cannot_export(&plain, mir, "the crate d, which has no interface here");
    assert!(export(&plain, mir, "[stand-ins]\nd = \"real::d\"").is_ok());
    // One that was proven with it says so, and for which targets.
    assert!(export(&format!("{plain}crate d\n"), mir, "").is_ok());

    let pointers =
        "fn c::f(_0: u32) -> u32 { term t0 = u8 let _1: non_null _1 = call d::g(_0) return _0 }
        fn d::g(_0: u32) -> non_null { let _1: non_null return _1 }";
    let error = export(&plain, pointers, "[stand-ins]\nd = \"real::d\"").expect_err("a pointer");
    assert!(
        error.contains("a stand-in takes and gives only numbers"),
        "{error}"
    );
}

/// Rust aligns a `u128` to only 8 bytes there, and what Rattle proved loads it from 16.
#[test]
fn a_slice_of_u128_on_armv7() {
    let builds = |element: &str, target: &str| {
        let mir = format!(
            "fn c::f(_0: t1) -> u32 {{ term t0 = {element} term t1 = core::slice::RefSlice<t0> return 1:u32 }}
             type core::slice::RefSlice<t0> {{ term t1 = non_null variant(non_null, usize) }}"
        );
        let interface = function(&format!("parameter \"&[{element}]\"\nresult \"u32\""));
        let folder = tempfile::tempdir().expect("a folder");
        let write = |name: &str, text: &str| {
            std::fs::write(folder.path().join(name), text).expect("a file");
        };
        for (path, text) in export_all(&interface, &mir, "").expect(element) {
            write(
                path.file_name().and_then(|it| it.to_str()).expect("a name"),
                &text,
            );
        }
        write(
            "lib.rs",
            "mod api;\nmod mir;\n#[allow(warnings)]\nmod rt;\npub use api::*;\n",
        );
        let output = std::process::Command::new("rustc")
            .args([
                "--edition",
                "2024",
                "--crate-type",
                "lib",
                "--emit",
                "metadata",
                "--target",
                target,
                "lib.rs",
            ])
            .current_dir(folder.path())
            .output()
            .expect("it starts");
        let errors = String::from_utf8_lossy(&output.stderr).into_owned();
        match output.status.success() {
            true => Ok(()),
            false => Err(errors),
        }
    };
    let arm = "armv7-unknown-linux-gnueabihf";
    assert_eq!(builds("u64", arm), Ok(()));
    assert_eq!(builds("u128", "wasm32-wasip1"), Ok(()));
    let error = builds("u128", arm).expect_err("it has another alignment");
    assert!(error.contains("another alignment"), "{error}");
}
