//! That each construct with no translation is refused, by name.

fn translated(mir: &str, entry: &str) -> Result<String, String> {
    mir2rs::translate(&rattle_ir::parse::parse(mir)?, &[entry.to_string()])
}

/// Puts a statement in a function with a few locals, and translates it.
fn translate(statement: &str) -> Result<String, String> {
    let mir = format!(
        "fn f(_0: usize, _1: non_null) -> usize {{ term t0 = Pair::P let _2: u32 let _3: bool let _4: t0 let _5: f32 {statement} return _0 }}
         type Pair::P {{ variant(u8, u32) }}"
    );
    translated(&mir, "f")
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
        "_2 = vector other gather",
        "no translation for `vector gather`",
    );
    refuses(
        "_2 = vector select first_lanes _2, _2, _2",
        "no translation for `vector select first_lanes`",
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
    // What no crate has gets only a number from `mirtext`.
    refuses(
        "_0 = call #7d1(_0)",
        "no translation for a call of foreign code",
    );
    refuses(
        "_1 = static_pointer #7d1",
        "no translation for a static of Rattle's runtime",
    );
}

/// Only the arm of a `with_witness` can be one that nothing reaches.
#[test]
fn a_witness_of_another_trait() {
    for body in ["call method t1.A::Named.0()", "read_constant t1.A::Named.0"] {
        let mir = format!(
            r#"fn f(_0: u32) -> u32 {{ term t0 = u32 term t1 = impl "A::other" _0 = {body} return _0 }}
            impl "A::other" {{ trait A::Other term t0 = u32 part t0 }}"#
        );
        let error = translated(&mir, "f").expect_err(body);
        assert!(error.contains("is of another trait"), "{body}: {error}");
    }
}

/// Rattle shares one body between all of its types. We would write one for each, and never end.
#[test]
fn a_function_that_calls_itself_with_ever_larger_types() {
    let mir = "
        fn f(_0: usize) -> usize { term t0 = u8 let _1: usize _1 = call g<t0>(_0) return _1 }
        fn g<t0>(_0: usize) -> usize { term t1 = A::One<t0> let _1: usize _1 = call g<t1>(_0) return _1 }
        type A::One<t0> { variant(t0) }";
    let error = translated(mir, "f").expect_err("it has no end");
    let message = "no translation for g, which needs a copy for each of endless types";
    assert!(error.contains(message), "{error}");
}

#[test]
fn vectors_that_do_not_fit() {
    let translate = |statement: &str| {
        let mir = format!(
            "fn f(_0: u64) -> u64 {{
                 term t0 = simd [u8; 8] term t1 = simd [u8; 16] term t2 = simd [i32; 8] term t3 = simd [f32; 8] term t4 = simd [u8; 128]
                 let _1: t0 let _2: t1 let _3: t2 let _4: t3 let _5: t4 let _6: u8
                 {statement} return _0
             }}"
        );
        translated(&mir, "f")
    };
    for statement in [
        "_1 = vector shuffle _2, _2, [31, 0, 1, 2, 3, 4, 5, 6]",
        "_1 = vector select top_bits _3, _1, _1",
        "_1 = vector select set_bits _6, _1, _1",
        "_1 = vector swizzle _2, _1",
        "_6 = vector fold bit_and _6, _5",
        "_0 = vector to_bitmask _3",
    ] {
        if let Err(error) = translate(statement) {
            panic!("{statement}: {error}");
        }
    }
    for (statement, message) in [
        (
            "_1 = vector shuffle _2, _2, [32, 0, 1, 2, 3, 4, 5, 6]",
            "a shuffle has no such lane",
        ),
        (
            "_1 = vector shuffle _2, _2, [0, 1, 2, 3]",
            "another number of lanes",
        ),
        (
            "_1 = vector shuffle _2, _3, [0, 1, 2, 3, 4, 5, 6, 7]",
            "i32",
        ),
        (
            "_2 = vector select top_bits _3, _2, _2",
            "a mask isn't what its kind says",
        ),
        (
            "_1 = vector select top_bits _4, _1, _1",
            "a mask's lanes aren't integers",
        ),
        (
            "_2 = vector select set_bits _6, _2, _2",
            "a mask has too few bits",
        ),
        ("_1 = vector select set_bits _6, _2, _2", "u8"),
        ("_3 = vector swizzle _3, _3", "u8"),
        ("_1 = vector swizzle _2, _2", "other numbers of lanes"),
        ("_6 = vector fold bit_and _6, _3", "i32"),
        ("_0 = vector to_bitmask _4", "too many, or have no top bit"),
        ("_0 = vector to_bitmask _5", "too many, or have no top bit"),
    ] {
        let error = translate(statement).expect_err(statement);
        assert!(error.contains(message), "{statement}: {error}");
    }
}

#[test]
fn text_that_no_compiler_would_print() {
    refuses("_2 = _0", "u32");
    refuses("_2 = 4294967296:u32", "doesn't fit");
    refuses("_9 = _0", "there is no local _9");
    refuses("_2 = extract _4.0.7", "no field");
    refuses("_0 = call g(_0)", "the function g isn't in the input");
    refuses("exit 0", "leaves the function");
    let error = rattle_ir::parse::parse("fn f(_0: usize").expect_err("half a function");
    assert!(
        error.contains("line 1:15: unexpected end of input"),
        "{error}"
    );
}

#[test]
fn layouts_without_a_rule() {
    let with = |item: &str| {
        let mir = format!(
            "fn f(_0: usize) -> usize {{ term t0 = T::T let _1: t0 return _0 }} type T::T {{ {item} }}"
        );
        translated(&mir, "f").expect_err(item)
    };
    let error = with("variant(u8, u8) order [0, 0]");
    assert!(error.contains("each field once"), "{error}");
    let error = with("term t0 = [t0; 4] variant(t0)");
    assert!(error.contains("there is no term t0"), "{error}");

    // The runtime has bytes for an alignment of up to 4096, and a struct needs none of these.
    let aligned = |variants: &str, align: u32| {
        let mir = format!(
            "fn f(_0: usize) -> usize {{ term t0 = T::T let _1: t0 _1 = construct t0.0(1:u8) return _0 }} type T::T {{ {variants} align {align} }}"
        );
        translated(&mir, "f")
    };
    let both = "variant(u8) variant()";
    aligned(both, 4096).expect("the most that there is");
    let error = aligned(both, 8192).expect_err("one more");
    assert!(error.contains("which is more than 4096"), "{error}");
    aligned("variant(u8)", 8192).expect("rustc aligns it");
}

// ---- What safe Rust can call

/// Writes a crate with one function `c::f` whose source and MIR are these.
fn export(interface: &str, mir: &str, extra: &str) -> Result<String, String> {
    let files = export_all(interface, mir, extra)?;
    let (_, text) = files
        .into_iter()
        .find(|(name, _)| *name == "api.rs")
        .expect("the safe functions");
    Ok(text)
}

fn export_all(
    interface: &str,
    mir: &str,
    extra: &str,
) -> Result<[(&'static str, String); 6], String> {
    let folder = tempfile::tempdir().expect("a folder");
    let write = |name: &str, text: &str| {
        std::fs::write(folder.path().join(name), text).expect("a file");
    };
    write("snek.toml", &format!("[rs]\nexports = [\"c::f\"]\n{extra}"));
    let package = rattle_fixtures::package("c", interface, mir)?;
    mir2rs::generate(folder.path(), package, mir2rs::Goal::Speed, None)
}

/// Each thread of Rattle's walks this list as it ends, and so does a whole program. Rust's threads don't know of it.
#[test]
fn a_thread_local_that_is_dropped() {
    let mir = |path: &str| {
        format!(
            "fn c::f(_0: u32) -> u32 {{ let _1: non_null _1 = thread_local_pointer {path} return _0 }}
             thread_local {path}: usize {{ }}"
        )
    };
    let interface = function("parameter x \"u32\"\nresult \"u32\"");
    let (kept, dropped) = (mir("c::KEPT"), mir("os::thread_local::REGISTERED"));
    if let Err(error) = export(&interface, &kept, "") {
        panic!("{error}");
    }
    let error = export(&interface, &dropped, "").expect_err("it is never dropped");
    assert!(error.contains("a thread local with a drop"), "{error}");
    if let Err(error) = translated(&dropped, "c::f") {
        panic!("{error}");
    }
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
    let plain = "parameter x \"u32\"\nresult \"u32\"";
    let with = |line: &str| function(&format!("{plain}\n{line}"));
    let api = export(&with("clause \"ensures\""), IDENTITY, "").expect("a safe function");
    assert!(api.contains("pub fn f(x: u32) -> u32"), "{api}");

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
    let takes = |ty: &str| function(&format!("parameter x \"{ty}\"\nresult \"u32\""));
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
    cannot_export(
        &function("parameter x \"Vec<u8>\" \"alloc::vec::Vec\"\nresult \"u32\""),
        &mir("u32"),
        "`Vec<u8>` in the source is u32 in its MIR",
    );
    cannot_export(
        &takes("&[u8; 4]"),
        &mir("non_null"),
        "a reference to an array should be to a slice",
    );
    cannot_export(
        &takes("[u8; KEY]"),
        &mir("u32"),
        "no rule for the length `KEY`",
    );
    cannot_export(
        &takes("(u8,)"),
        &mir("u32"),
        "no safe Rust type for `(u8,)`: it has a tuple of one",
    );
    cannot_export(
        &takes("(u8, u8)"),
        &mir("u32"),
        "`(u8, u8)` in the source is u32 in its MIR",
    );
    cannot_export(
        &takes("Box<u8>"),
        &mir("non_null"),
        "`alloc::boxed::Box` isn't the name of a public type",
    );
    cannot_export(
        &takes("fn(u8)"),
        &mir("non_null"),
        "no safe Rust type for `a function pointer`",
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
        "parameter x \"&mut (dyn FnMut(u8) + Unconditional)\"\nresult \"Option<Hook<'_>>\" \"c::Hook\"",
    );
    cannot_export(&keeps, dynamic, "its result could keep the callback");
}

#[test]
fn types_whose_invariant_safe_rust_could_break() {
    let mir = "fn c::f(_0: t0) -> u32 { term t0 = c::T return 0:u32 } type c::T { variant(u32) }";
    let with = |lines: &str| {
        let takes = function("parameter x \"T\" \"c::T\"\nresult \"u32\"");
        format!("{takes}public_type c::T {{\n{lines}\n}}\n")
    };
    let api = export(
        &with("derive \"Copy\"\nfield \"n\" \"u32\" public"),
        mir,
        "",
    );
    assert!(api.expect("a plain type").contains("pub struct T(mir::"));

    let takes = function("parameter x \"T\" \"c::T\"\nresult \"u32\"");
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
    // `d` is another crate, and `m` a module.
    let mir = format!("{mir}\nfn d::g(_0: u32) -> u32 {{ return _0 }}");
    let of = |path: &str| {
        with("derive \"Copy\"") + &format!("public_impl c \"From<{path}>\" for \"T\"\n")
    };
    let api = export(&of("d::Error"), &mir, "").expect("a type that Rust doesn't have");
    assert!(!api.contains("Error"), "{api}");
    cannot_export(
        &of("m::Error"),
        &mir,
        "its `From<Error> for T`: its MIR has 0 functions for it",
    );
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
    let associated = "on \"T\" \"c::T\"\nparameter x \"u32\"\nresult \"u32\"";
    let mir = IDENTITY.to_string() + OWNED.split_once("return _0 }").expect("its rest").1;
    let api = export(&owned(associated, "drop \"c::drop\""), &mir, "").expect("a function");
    assert!(
        api.contains("pub fn f(x: u32)") && api.contains("pub struct T("),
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
    for (receiver, why) in [
        ("&pin mut self", "no rule for its `&pin mut T`"),
        (
            "self: Box<Self>",
            "`alloc::boxed::Box` isn't the name of a public type",
        ),
    ] {
        let text = method(&format!(
            "receiver \"{receiver}\" \"c::T\"\nresult \"&'a T\" \"c::T\""
        ));
        cannot_export(&text, OWNED, why);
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
    let takes = |ty: &str| owned(&format!("parameter x {ty}\nresult \"&T\" \"c::T\""), drop);
    assert!(export(&takes("\"&T\" \"c::T\""), OWNED, "").is_ok());
    cannot_export(
        &takes("\"&T\" \"c::Other\""),
        OWNED,
        "`Other` in the source is c::Other in its MIR",
    );
    cannot_export(
        &takes("\"&T\" \"c::m::T\""),
        OWNED,
        "`T` in the source is c::m::T",
    );
    cannot_export(
        &owned(
            "parameter x \"&'a &'a T\" \"c::T\"\nresult \"&'a T\" \"c::T\"",
            drop,
        ),
        OWNED,
        "no rule for what its reference leads to",
    );
    cannot_export(
        &owned(
            "parameter x \"T\" \"c::T\"\nresult \"&'static T\" \"c::T\"",
            drop,
        ),
        OWNED,
        "`T` in the source is non_null",
    );

    let linear = owned(
        "parameter x \"&T\" \"c::T\"\nresult \"&T\" \"c::T\"",
        "send",
    );
    cannot_export(&linear, OWNED, "it is linear");
    let exposed = owned(
        "parameter x \"&T\" \"c::T\"\nresult \"&T\" \"c::T\"",
        &format!("field \"n\" \"u32\" public invariant\n{drop}"),
    );
    cannot_export(
        &exposed,
        OWNED,
        "its invariant mentions its public field `n`",
    );
    let converted = owned("parameter x \"&T\" \"c::T\"\nresult \"&T\" \"c::T\"", drop)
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
            "on \"T\" \"c::T\"\nreceiver \"&self\" \"c::T\"\nparameter x \"{callback}\"\nresult \"&T\" \"c::T\""
        );
        owned(&lines, "drop \"c::drop\"")
    };
    let keeps = with("&mut (dyn FnMut(u8) + Unconditional)");
    cannot_export(&keeps, dynamic, "its result could keep the callback");

    // MIR doesn't say where these lead.
    for callback in [
        "&mut (dyn FnMut(&T) + Unconditional)",
        "&mut (dyn FnMut(Option<&Self>) + Unconditional)",
        "&(dyn Fn(&T) -> &T + Unconditional)",
        "&mut (dyn FnMut(&mut Vec<u8>) + Unconditional)",
        "&mut (dyn FnMut((u8, &mut String)) + Unconditional)",
    ] {
        cannot_export(&with(callback), dynamic, "a `String` only by value");
    }
}

#[test]
fn callbacks_with_types_of_the_crate() {
    let mir = "fn c::f(_0: t1) -> unit { term t0 = unit term t1 = core::object::MutDyn<t0> return 0:unit }
        type core::object::MutDyn<t0> { variant(non_null, non_null) }
        type c::T { variant(u32) }";
    let with = |paths: &str, lines: &str| {
        let ty = "&mut (dyn FnMut(T) + Unconditional)";
        function(&format!("parameter x \"{ty}\" {paths}"))
            + &format!("public_type c::T {{\n{lines}\n}}\n")
    };
    let api = export(&with("\"c::T\"", "derive \"Copy\""), mir, "").expect("a plain callback");
    assert!(
        api.contains("x: &mut dyn FnMut(T)") && api.contains("pub struct T("),
        "{api}"
    );
    // Rust's closure could forget it.
    let linear = "can't export the type T: it is linear";
    cannot_export(&with("\"c::T\"", "send"), mir, linear);
}

/// Only a call in MIR shows what a callback takes, and none may be left to abort.
#[test]
fn callbacks_with_types_that_rust_cannot_have() {
    let with = |ty: &str, path: &str, own: &str| {
        let interface = function(&format!(
            "parameter x \"&mut (dyn FnMut({ty}) + Unconditional)\" \"{path}\""
        )) + "public_type c::E {\nderive \"Copy\"\nsend\nsync\nenum\nvariant \"A\" unit\nvariant \"B\" unit\n}\n";
        let mir = format!(
            "fn c::f(_0: t5) -> unit {{ {BYTES} term t4 = unit term t5 = core::object::MutDyn<t4>
                 term t6 = c::E term t7 = u128 term t8 = {own} term t9 = generated_1<t8>
                 let _1: t8 let _2: t9 let _3: non_null let _4: non_null let _5: unit
                 _2 = construct t9.0(_1) _3 = extract _0.0.0 _4 = extract _0.0.1
                 _5 = call method table(_4).2.{FN_MUT}.0(_3, _2) return 0:unit }}
             type core::object::MutDyn<t0> {{ variant(non_null, non_null) }} type c::E {{ variant() variant() }}
             type generated_1<t0> {{ variant(t0) }} type core::slice::RefSlice<t0> {{ variant(non_null, usize) }} {VEC}"
        );
        export(&interface, &mir, "")
    };
    let api = with("E", "c::E", "c::E").expect("an enum by value");
    assert!(api.contains("unsafe fn call0("), "{api}");
    // This is another closure's.
    let api = with("&[E]", "c::E", "core::slice::RefSlice<t0>").expect("nothing calls it");
    assert!(!api.contains("unsafe fn call0("), "{api}");
    for (ty, path, own, message) in [
        (
            "&[E]",
            "c::E",
            "core::slice::RefSlice<t6>",
            "a callback's `&[E]`: a slice of `E` would need a copy",
        ),
        (
            "Vec<u128>",
            "alloc::vec::Vec",
            "alloc::vec::Vec<t7, t1, t2>",
            "a callback's `Vec<u128>`: no translation for a `Vec` of `u128`",
        ),
        (
            "Vec<()>",
            "alloc::vec::Vec",
            "alloc::vec::Vec<t4, t1, t2>",
            "a callback's `Vec<()>`: no translation for a `Vec` of `()`",
        ),
    ] {
        let error = with(ty, path, own).expect_err(message);
        assert!(error.contains(message), "{ty}: {error}");
    }
}

/// `FnMut`, as MIR names it.
const FN_MUT: &str = "#3021f60df3e50959";

/// Rattle drops fields in the order of the source, and Rust in the order that it declares them.
#[test]
fn a_struct_drops_its_fields_in_order() {
    let lines =
        |b: &str| format!("{DERIVED}field \"a\" \"Cell\" public\nfield \"b\" \"{b}\" public");
    let api = takes_struct("&T", &lines("u64"), "variant(t4, u64) order [1, 0]");
    let api = api.expect("only one that has a destructor");
    assert!(
        api.contains("pub struct T {\n    pub b: u64,\n    pub a: Cell,\n}"),
        "{api}"
    );
    let two = lines("[Cell; 4]");
    let api = takes_struct("T", &two, "term t9 = [t4; 4] variant(t4, t9) order [1, 0]");
    let api = api.expect("Rust lays it out itself");
    assert!(
        api.contains("pub struct T {\n    pub a: Cell,\n    pub b: [Cell; 4],\n}")
            && !api.contains("repr(C)"),
        "{api}"
    );
    let api = takes_struct("&T", &two, "term t9 = [t4; 4] variant(t4, t9)");
    let api = api.expect("both have the same order");
    assert!(api.contains("#[repr(C)]\npub struct T"), "{api}");
}

/// A type `c::T` with these lines and this MIR, which `c::f` takes by a `parameter` of this kind.
fn takes_struct(ty: &str, lines: &str, variant: &str) -> Result<String, String> {
    let (paths, parameter) = match ty {
        "&mut Vec<T>" => ("\"alloc::vec::Vec\" \"c::T\"", "non_null"),
        "&[T]" => ("\"c::T\"", "t5"),
        "T" => ("\"c::T\"", "t4"),
        _ => ("\"c::T\"", "non_null"),
    };
    let interface = function(&format!("parameter x \"{ty}\" {paths}\nresult \"u32\""))
        + &format!("public_type c::T {{\n{lines}\n}}\n")
        + "public_type c::Cell {\nfield \"n\" \"u32\" private\ndrop \"c::drop\"\nsend\nsync\n}\n"
        + "public_type c::Few {\nderive \"Copy\"\nenum\nvariant \"A\" tuple\nfield \"n\" \"u8\" private\nghost \"g\"\nsend\nsync\n}\n";
    let mir = format!(
        "fn c::f(_0: {parameter}) -> u32 {{ {BYTES} term t4 = c::T term t5 = core::slice::RefSlice<t4> return 0:u32 }}
         fn c::drop(_0: non_null) -> unit {{ return 0:unit }}
         type c::T {{ {BYTES} term t4 = c::Cell term t5 = c::Few term t6 = std::string::String
             term t7 = alloc::vec::Vec<t6, t1, t2> term t8 = [t0; 4] {variant} }}
         type c::Cell {{ variant(u32) }} type c::Few {{ variant(u8) }}
         type std::string::String {{ {BYTES} variant(t3) }}
         type core::slice::RefSlice<t0> {{ variant(non_null, usize) }} {VEC}"
    );
    export(&interface, &mir, "")
}

const DERIVED: &str = "drop \"c::T::impl-Drop::drop\"\nsend\nsync\n";

#[test]
fn structs_with_nothing_to_hide() {
    let copy = "derive \"Copy\"\nsend\nsync\n";
    let two = "field \"a\" \"u8\" public\nfield \"b\" \"u32\" public";
    let ordered = "variant(u8, u32) order [1, 0]";
    let api = takes_struct("&[T]", &format!("{copy}{two}"), ordered).expect("a plain struct");
    for part in [
        "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\n#[repr(C)]\n",
        "pub struct T {\n    pub b: u32,\n    pub a: u8,\n}",
        "offset_of!(T, a) == 4",
    ] {
        assert!(api.contains(part), "{part}: {api}");
    }
    // Fields that have numbers can't move, so Rust has no such slice.
    let numbered = two.replace("\"a\"", "\"0\"").replace("\"b\"", "\"1\"");
    let numbered = format!("{copy}{numbered}");
    let api = takes_struct("&T", &numbered, ordered).expect("one for the call");
    assert!(
        api.contains("pub struct T(\n    pub u8,\n    pub u32,\n);"),
        "{api}"
    );
    let error = takes_struct("&[T]", &numbered, ordered).expect_err("another layout");
    assert!(
        error.contains("a slice of `T` would need a copy"),
        "{error}"
    );

    // Each of these stays opaque, and says why if someone may wonder.
    for (lines, variant, message) in [
        (
            "field \"a\" \"u8\" public\nfield \"b\" \"u8\" private",
            "variant(u8, u8)",
            "proved.\n",
        ),
        (
            "field \"a\" \"u8\" public\nghost \"even\"",
            "variant(u8)",
            "it has the invariant `even`",
        ),
        (
            "field \"a\" \"u8\" public\nowns",
            "variant(u8)",
            "its own `Owns`",
        ),
        (
            "field \"a\" \"*const u8\" public",
            "variant(raw_pointer)",
            "its field `a`: no safe Rust type",
        ),
        (
            "field \"a\" \"&'static Cell\" public",
            "variant(non_null)",
            "in a struct",
        ),
        (
            "field \"a\" \"Few\" public",
            "variant(t5)",
            "its field `a`: its variant `A` has the invariant `g`",
        ),
    ] {
        let api = takes_struct("T", &format!("{copy}{lines}"), variant).expect(message);
        assert!(
            api.contains("pub struct T(mir::") && api.contains(message),
            "{message}: {api}"
        );
    }
    let unmarked = "derive \"Copy\"\nfield \"a\" \"u8\" public";
    let api = takes_struct("T", unmarked, "variant(u8)").expect("an opaque struct");
    assert!(api.contains("pub struct T(mir::") && api.contains("Rust would make it `Send`"));
    let own = "field \"a\" \"u8\" public\ndrop \"c::drop\"";
    let api = takes_struct("T", own, "variant(u8)").expect("an opaque struct");
    assert!(
        api.contains("pub struct T(core::cell::UnsafeCell<")
            && api.contains("a destructor of its own")
    );
    let linear = takes_struct("T", "field \"a\" \"u8\" public", "variant(u8)");
    assert!(linear.expect_err("no `Drop`").contains("it is linear"));
    let error = takes_struct("T", &format!("{copy}{two}"), "variant(u8)");
    assert!(
        error
            .expect("only one")
            .contains("it has 1 fields in its MIR")
    );
}

#[test]
fn what_a_type_derives() {
    let derives = |lines: &str, variant: &str| {
        let interface = function("parameter x \"T\" \"c::T\"\nresult \"u32\"")
            + &format!("public_type c::T {{\n{DERIVED}{lines}\n}}\n");
        let mir = format!(
            "fn c::f(_0: t0) -> u32 {{ term t0 = c::T return 0:u32 }} type c::T {{ {variant} }}"
        );
        let api = export(&interface, &mir, "").expect(lines);
        let start = api.find("#[derive(").map_or("", |it| &api[it + 9..]);
        start.split(')').next().unwrap_or("").to_string()
    };
    let byte = "field \"a\" \"u8\" public";
    let all = "Clone, Debug, PartialEq, Eq, Hash";
    assert_eq!(derives(byte, "variant(u8)"), all);
    let float = "field \"a\" \"f32\" public";
    let no_eq = "Clone, Debug, PartialEq";
    assert_eq!(derives(float, "variant(f32)"), no_eq);
    // What the crate says itself may differ from what Rust would derive.
    for (name, left) in [
        ("PartialEq", "Clone, Debug"),
        ("Eq", "Clone, Debug, PartialEq"),
        ("Debug", "Clone, PartialEq, Eq, Hash"),
        ("Clone", "Debug, PartialEq, Eq, Hash"),
        ("Hash", "Clone, Debug, PartialEq, Eq"),
    ] {
        let own = format!("{byte}\nimplements \"{name}\"");
        assert_eq!(derives(&own, "variant(u8)"), left);
        let derived = format!("{own}\nderive \"{name}\"");
        assert_eq!(derives(&derived, "variant(u8)"), all);
    }
}

/// Rust can't derive a hash for a type if a part has none.
#[test]
fn a_part_that_the_crate_hashes_itself() {
    let derives = |marks: &str, name: &str| {
        let interface = function("parameter x \"T\" \"c::T\"\nresult \"u32\"")
            + &format!("public_type c::T {{\n{DERIVED}field \"a\" \"Part\" public\n}}\n")
            + &format!(
                "public_type c::Part {{\nderive \"Copy\"\nsend\nsync\n{marks}field \"a\" \"u8\" public\n}}\n"
            );
        let mir = "fn c::f(_0: t0) -> u32 { term t0 = c::T return 0:u32 }
            type c::T { term t0 = c::Part variant(t0) } type c::Part { variant(u8) }";
        let api = export(&interface, mir, "").expect(marks);
        let at = api.find(&format!("pub struct {name} ")).expect(name);
        let start = api[..at].rfind("#[derive(").expect("it derives some");
        api[start..at].contains("Hash")
    };
    assert!(derives("", "Part") && derives("", "T"));
    let own = "implements \"Hash\"\n";
    assert!(!derives(own, "Part") && !derives(own, "T"));
}

/// A type that hides its numbers has the `==` that Rattle derives, one number at a time, as its padding has no value.
#[test]
fn what_an_opaque_type_compares() {
    let equal = |marks: &str, second: &str, variant: &str| {
        let lines = format!(
            "derive \"Copy\"\n{marks}field \"a\" \"u8\" private\nfield \"b\" \"{second}\" private\nsend\nsync"
        );
        let api = takes_struct("T", &lines, variant).expect("an opaque struct");
        assert!(api.contains("pub struct T(mir::"), "{api}");
        let at = api.find("impl PartialEq for T ")?;
        assert!(api.contains("impl Eq for T {}") && api.contains("core::hash::Hash for T "));
        let body = api[at..].split_once("-> bool {")?.1;
        Some(body.split_once('}')?.0.trim().to_string())
    };
    let both = "derive \"PartialEq\"\nderive \"Eq\"\n";
    let numbers = "variant(u8, u64)";
    assert_eq!(
        equal(both, "u64", numbers).as_deref(),
        Some("self.0.f0 == other.0.f0 && self.0.f1 == other.0.f1")
    );
    // Rattle derives neither, or only one of them, or the crate wrote its own.
    let own = "implements \"PartialEq\"\nimplements \"Eq\"\n";
    for marks in ["", "derive \"PartialEq\"\n", own] {
        assert_eq!(equal(marks, "u64", numbers), None, "{marks}");
    }
    assert_eq!(equal(both, "f64", "variant(u8, f64)"), None);
}

/// It has a hash of what its `==` compares, unless the crate writes one for it or for a part.
#[test]
fn what_an_opaque_type_hashes() {
    let hashed = |marks: &str, of_part: &str| {
        let own = "derive \"Copy\"\nderive \"PartialEq\"\nderive \"Eq\"\nsend\nsync\n";
        let interface = function("parameter x \"T\" \"c::T\"\nresult \"u32\"")
            + &format!("public_type c::T {{\n{own}{marks}field \"a\" \"Part\" private\n}}\n")
            + &format!("public_type c::Part {{\n{own}{of_part}field \"a\" \"u8\" private\n}}\n");
        let mir = "fn c::f(_0: t0) -> u32 { term t0 = c::T return 0:u32 }
            type c::T { term t0 = c::Part variant(t0) } type c::Part { variant(u8) }";
        let api = export(&interface, mir, "").expect(marks);
        assert!(api.contains("impl Eq for T {}"), "{api}");
        api.contains("core::hash::Hash for T ")
    };
    let own = "implements \"Hash\"\n";
    let derived = "derive \"Hash\"\nimplements \"Hash\"\n";
    assert!(hashed("", "") && hashed(derived, derived));
    assert!(!hashed(own, "") && !hashed("", own) && !hashed(derived, own));
}

#[test]
fn references_to_structs_that_rust_lays_out_itself() {
    let field =
        |ty: &str| format!("{DERIVED}field \"a\" \"{ty}\" public\nfield \"b\" \"Vec<u8>\" public");
    let api = takes_struct("&T", &field("String"), "variant(t6, t3)").expect("one for the call");
    assert!(
        api.contains("T__ref_into_mir(a0)") && !api.contains("core::ptr::"),
        "{api}"
    );
    let api = takes_struct("&mut T", &field("Cell"), "variant(t4, t3)").expect("one for the call");
    assert!(api.contains("core::ptr::write(a0"), "{api}");
    let refused = |ty: &str, lines: &str, variant: &str, message: &str| {
        let error = takes_struct(ty, lines, variant).expect_err(message);
        assert!(error.contains(message), "{error}");
    };
    // It might change through the `&`, in only one of the two.
    refused(
        "&T",
        &field("Cell"),
        "variant(t4, t3)",
        "an opaque type that isn't `Copy`",
    );
    refused(
        "&mut T",
        &field("Vec<String>"),
        "variant(t7, t3)",
        "would convert every element",
    );
    refused(
        "&T",
        &field("Vec<String>"),
        "variant(t7, t3)",
        "would convert every element",
    );
    refused(
        "&'a T",
        &field("String"),
        "variant(t6, t3)",
        "could be kept after the call",
    );
    let strings = format!("{DERIVED}field \"a\" \"String\" public");
    refused(
        "&mut Vec<T>",
        &strings,
        "variant(t6)",
        "would convert every element",
    );
}

/// What Rattle's compiler found of types in `rattle/boundary`, so that each of these is refused for what it really is.
#[test]
fn real_types_that_safe_rust_cannot_have() {
    let folder = std::path::Path::new("../rattle/boundary");
    let refused = |path: &str, own: &str, message: &str| {
        let mut package = rattle_ir::proof::package(folder).expect("its package");
        let name = path.rsplit("::").next().expect("its name");
        let one = format!("public_fn c::f {{\nparameter x \"{name}\" \"{path}\"\n}}\n");
        let one = rattle_fixtures::interface("boundary", &one).expect("a function");
        let mir = format!(
            "fn boundary::f(_0: t0) -> unit {{ term t0 = {path} return 0:unit }}
             type {path} {{ {own} }}"
        );
        let mir = rattle_ir::parse::parse(&mir).expect("a function");
        package
            .program
            .join(mir)
            .expect("nothing else is called so");
        let function = one.functions.into_values().next().expect("a function");
        let export = "boundary::f".to_string();
        package.interface.functions.insert(export.clone(), function);
        let error = mir2rs::generate(folder, package, mir2rs::Goal::Speed, Some(&[export]));
        let error = error.expect_err(message);
        assert!(error.contains(message), "{error}");
    };
    refused("boundary::owned::Ticket", "variant(u32)", "it is linear");
    let small = "its variant `Below` has the invariant `below`";
    refused("boundary::crossing::Small", "variant(u32) variant()", small);
    let loud = format!("{BYTES} variant() variant(t3)");
    let own_drop = "it has a destructor of its own";
    refused("boundary::crossing::Loud", &loud, own_drop);
}

/// `Vec` as Rattle has it.
const VEC: &str =
    "type alloc::vec::Vec<t0, t1, t2> { term t3 = alloc::vec::Header<t0> variant(t3, t1) }
    type alloc::vec::Header<t0> { variant(non_null, usize, usize) }
    type alloc::alloc::Global { variant() }";

/// The terms t0 to t3, of which the last is `Vec<u8>`.
const BYTES: &str = "term t0 = u8 term t1 = alloc::alloc::Global
    term t2 = impl \"alloc::alloc::impl-Allocator-for-Global\" term t3 = alloc::vec::Vec<t0, t1, t2>";

#[test]
fn enums_that_rust_cannot_have() {
    // `E` is what a function takes, with these lines in its interface and these variants in its MIR.
    let with = |lines: &str, variants: &str| {
        let interface = function("parameter x \"E\" \"c::E\"\nresult \"u32\"")
            + &format!("public_type c::E {{\n{lines}\n}}\n")
            + "public_type c::T {\nderive \"Copy\"\nfield \"n\" \"u32\" private\n}\n";
        let mir = format!(
            "fn c::f(_0: t0) -> u32 {{ term t0 = c::E return 0:u32 }}
             type c::E {{ term t0 = u8 term t1 = c::T term t2 = core::slice::RefSlice<t0> term t3 = [t0; 5]
                 term t4 = c::Pair {variants} }}
             type c::T {{ variant(u32) }} type c::Pair {{ variant(u8, u32) }}
             type core::slice::RefSlice<t0> {{ variant(non_null, usize) }}
             type core::object::MutDyn<t0> {{ variant(non_null, non_null) }}"
        );
        export(&interface, &mir, "")
    };
    #[track_caller]
    fn refused(api: Result<String, String>, message: &str) {
        let error = api.expect_err(message);
        assert!(error.contains(message), "{error}");
    }
    let copy = "derive \"Copy\"\nsend\nsync\nenum\n";
    let field = |ty: &str| format!("{copy}variant \"A\" tuple\nfield \"0\" \"{ty}\" private");

    let two = format!(
        "{}\nvariant \"B\" named\nfield \"n\" \"u8\" private",
        field("u32")
    );
    let api = with(&two, "variant(u32) variant(u8)").expect("a plain enum");
    assert!(
        api.contains("pub enum E {\n    A(u32),\n    B { n: u8 },\n}"),
        "{api}"
    );

    let ghost = format!("{two}\nghost \"even\"");
    refused(
        with(&ghost, "variant(u32) variant(u8)"),
        "can't export the type E: its variant `B` has the invariant `even`",
    );
    let owns = format!("{two}\nowns");
    refused(with(&owns, "variant(u32) variant(u8)"), "its own `Owns`");
    let generic = format!("generic \"T\"\n{two}");
    let message = "generic parameter or bound `T`";
    refused(with(&generic, "variant(u32) variant(u8)"), message);
    let linear = two.replace("derive \"Copy\"\n", "");
    refused(with(&linear, "variant(u32) variant(u8)"), "it is linear");
    for (drop, message) in [
        ("c::impl-Drop-for-E::drop", "a destructor of its own"),
        ("c::T::impl-Drop::drop", "a destructor of its own"),
    ] {
        let lines = format!("{linear}\ndrop \"{drop}\"");
        refused(with(&lines, "variant(u32) variant(u8)"), message);
    }
    let derived = format!("{linear}\ndrop \"c::E::impl-Drop::drop\"");
    let api = with(&derived, "variant(u32) variant(u8)").expect("a derived `Drop`");
    assert!(!api.contains("derive(Clone, Copy)]\npub enum E"), "{api}");

    // What its MIR has has to be the same.
    refused(with(&two, "variant(u32)"), "its MIR has 1 variants");
    refused(with(copy.trim_end(), ""), "its MIR has 0 variants");
    refused(
        with(&two, "variant(u32, u8) variant(u8)"),
        "its variant `A` has 2 fields in its MIR",
    );
    refused(
        with(&two, "variant(u32) variant(u16)"),
        "its field `B.n`: `u8` in the source is u16 in its MIR",
    );

    for (ty, mir, message) in [
        ("&'a T", "non_null", "no translation for `&'a T` in an enum"),
        ("&'a mut Vec<u8>", "non_null", "in an enum"),
        ("Option<&'a T>", "non_null", "in an enum"),
        (
            "&'_ mut (dyn FnMut() + Unconditional)",
            "non_null",
            "in an enum",
        ),
        (
            "&'a Vec<u8>",
            "non_null",
            "a `&Vec<u8>` should be a `&[u8]`",
        ),
        ("Vec<u32>", "u32", "`Vec<u32>` in the source is u32"),
        ("Box<T>", "non_null", "`alloc::boxed::Box` isn't the name"),
        ("(u8, u8)", "u32", "`(u8, u8)` in the source is u32"),
        ("[u8; 4]", "u32", "`[u8; 4]` in the source is u32"),
        ("[u8; 4]", "t3", "`[u8; 4]` in the source is [u8; 5]"),
        ("(u8, u32)", "t4", "in the source is c::Pair"),
        ("Hidden", "t1", "`Hidden` in the source is c::T in its MIR"),
    ] {
        let error = with(&field(ty), &format!("variant({mir})")).expect_err(ty);
        let start = "can't export the type E: its field `A.0`: ";
        assert!(
            error.contains(start) && error.contains(message),
            "{ty}: {error}"
        );
    }

    // `T` has neither marker, and a `u8` has both.
    let unmarked = |ty: &str| field(ty).replace("send\nsync\n", "");
    assert!(with(&unmarked("T"), "variant(t1)").is_ok());
    refused(
        with(&unmarked("u8"), "variant(u8)"),
        "Rust would make it `Send`, and Rattle doesn't",
    );
    let sent = unmarked("u8") + "\nsend";
    refused(with(&sent, "variant(u8)"), "Rust would make it `Sync`");
}

#[test]
fn references_to_what_rust_lays_out_itself() {
    let vec = |ty: &str, result: &str, more: &str| {
        let path = if ty.contains("Vec") {
            "\"alloc::vec::Vec\""
        } else {
            ""
        };
        let interface = function(&format!("parameter x \"{ty}\" {path}\nresult {result}"))
            + "public_type c::R {\nlifetime \"'a\"\nderive \"Copy\"\n}\n"
            + "public_type c::T {\nderive \"Copy\"\n}\n";
        let mir = format!(
            "fn c::f(_0: non_null) -> {more} {{ {BYTES} term t4 = c::R term t5 = c::T let _1: {more} return _1 }}
             type c::R {{ variant(u32) }} type c::T {{ variant(u32) }} {VEC}"
        );
        export(&interface, &mir, "")
    };
    let api = vec("&mut Vec<u8>", "\"T\" \"c::T\"", "t5").expect("nothing keeps it");
    assert!(api.contains("x: &mut Vec<u8>"), "{api}");
    let kept = "its result could keep a value that MIR only has for the call";
    // The source may leave out that `R` has a lifetime.
    for (ty, result, mir, message) in [
        ("&mut Vec<u8>", "\"R\" \"c::R\"", "t4", kept),
        ("&mut Vec<u8>", "\"R<'_>\" \"c::R\"", "t4", kept),
        (
            "&'a mut Vec<u8>",
            "\"T\" \"c::T\"",
            "t5",
            "could be kept after the call",
        ),
        (
            "&'static mut Vec<u8>",
            "\"T\" \"c::T\"",
            "t5",
            "could be kept after the call",
        ),
        (
            "&Vec<u8>",
            "\"T\" \"c::T\"",
            "t5",
            "a `&Vec<u8>` should be a `&[u8]`",
        ),
        (
            "u32",
            "\"&'static mut Vec<u8>\"",
            "non_null",
            "`u32` in the source is non_null",
        ),
    ] {
        let error = vec(ty, result, mir).expect_err(ty);
        assert!(error.contains(message), "{ty}, {result}: {error}");
    }
    let given = function("result \"&'static mut Vec<u8>\" \"alloc::vec::Vec\"");
    let mir = "fn c::f() -> non_null { let _0: non_null return _0 }";
    cannot_export(&given, mir, "has to be a function's own parameter");
    let optional = function("parameter x \"Option<&mut Vec<u8>>\" \"alloc::vec::Vec\"");
    let mir = "fn c::f(_0: t1) -> unit { term t0 = non_null term t1 = core::option::Option<t0> return 0:unit }
        type core::option::Option<t0> { variant() variant(t0) }";
    cannot_export(&optional, mir, "has to be a function's own parameter");
    let callback = function("parameter x \"&mut (dyn FnMut(&mut Vec<u8>) + Unconditional)\"");
    let mir = "fn c::f(_0: t1) -> unit { term t0 = unit term t1 = core::object::MutDyn<t0> return 0:unit }
        type core::object::MutDyn<t0> { variant(non_null, non_null) }";
    cannot_export(&callback, mir, "a `String` only by value");

    // Another allocator could have made the block.
    let other = function("parameter x \"Vec<u8>\" \"alloc::vec::Vec\"");
    let mir = format!(
        "fn c::f(_0: t3) -> unit {{ {} return 0:unit }} {VEC} type c::Mine {{ variant() }}",
        BYTES.replace("t1 = alloc::alloc::Global", "t1 = c::Mine")
    );
    cannot_export(
        &other,
        &mir,
        "`Vec<u8>` in the source is alloc::vec::Vec<u8, c::Mine",
    );
    let mir = format!("fn c::f(_0: t3) -> unit {{ {BYTES} return 0:unit }} {VEC}");
    assert!(export(&other, &mir, "").is_ok());
    // So could the crate's own `#[global_allocator]`, even one that calls Rattle's heap.
    let heap = |name: &str, body: &str| {
        let body = body.replace("HEAP::", "heap::alloc::impl-Allocator-for-Heap::");
        format!(
            "{mir} fn \"global::extern-{name}\"(_0: usize, _1: usize) -> unit {{
                 let _2: unit let _3: non_null let _4: non_null _4 = static_pointer c::HEAP _3 = address_of *(_4: unit) {body}
             }}"
        )
    };
    for (name, body) in [
        (
            "allocate",
            "_2 = call \"HEAP::allocate\"(_3, _0, _1) return _2",
        ),
        (
            "deallocate",
            "_2 = call \"HEAP::deallocate\"(_3, _0, _1) return 0:unit",
        ),
    ] {
        assert!(export(&other, &heap(name, body), "").is_ok(), "{body}");
    }
    for (name, body) in [
        ("allocate", "_2 = call c::allocate(_3, _0, _1) return _2"),
        (
            "allocate",
            "_2 = call \"HEAP::allocate\"(_3, 8:usize, _1) return _2",
        ),
        (
            "allocate",
            "_2 = call \"HEAP::allocate\"(_3, _1, _0) return _2",
        ),
        (
            "allocate",
            "_0 = add usize _0, 8:usize _2 = call \"HEAP::allocate\"(_3, _0, _1) return _2",
        ),
        (
            "allocate_zeroed",
            "_2 = call \"HEAP::allocate\"(_3, _0, _1) return _2",
        ),
        (
            "reallocate",
            "_2 = call c::reallocate(_3, _0, _1) return _2",
        ),
        ("reallocate", "_2 = vector other gather return _2"),
    ] {
        cannot_export(
            &other,
            &heap(name, body),
            "the crate has a `#[global_allocator]`",
        );
    }
    let mir = mir.replace(
        "variant(non_null, usize, usize)",
        "variant(usize, non_null, usize)",
    );
    cannot_export(&other, &mir, "its `Vec` isn't the one that mir2rs knows");

    // An enum, by reference and in a slice.
    let on_enum = |ty: &str, lines: &str, mir: &str| {
        let ty = format!("parameter x \"{ty}\" \"c::E\"\nresult \"u32\"");
        let interface = function(&ty)
            + &format!(
                "public_type c::E {{\n{lines}\nsend\nsync\nenum\nvariant \"A\" unit\nvariant \"B\" unit\n}}\n"
            );
        let mir = format!(
            "fn c::f(_0: {mir}) -> u32 {{ term t0 = c::E term t1 = core::slice::RefSlice<t0> return 0:u32 }}
             type c::E {{ variant() variant() }} type core::slice::RefSlice<t0> {{ variant(non_null, usize) }}"
        );
        export(&interface, &mir, "")
    };
    let (copy, owned) = ("derive \"Copy\"", "drop \"c::E::impl-Drop::drop\"");
    assert!(on_enum("&E", copy, "non_null").is_ok());
    assert!(on_enum("&mut E", owned, "non_null").is_ok());
    for (ty, lines, mir, message) in [
        ("&'a E", copy, "non_null", "could be kept after the call"),
        (
            "&'a mut E",
            owned,
            "non_null",
            "could be kept after the call",
        ),
        ("&[E]", copy, "t1", "a slice of `E` would need a copy"),
    ] {
        let error = on_enum(ty, lines, mir).expect_err(ty);
        assert!(error.contains(message), "{ty}: {error}");
    }
}

#[test]
fn slices_of_types_of_the_crate() {
    let takes = function("parameter x \"&mut [T]\" \"c::T\"\nresult \"u32\"");
    let mir =
        "fn c::f(_0: t1) -> u32 { term t0 = c::T term t1 = core::slice::MutSlice<t0> return 0:u32 }
        fn c::drop(_0: non_null) -> unit { return 0:unit }
        type c::T { variant(u32) } type core::slice::MutSlice<t0> { variant(non_null, usize) }";
    let with = |lines: &str| format!("{takes}public_type c::T {{\n{lines}\n}}\n");
    let api = export(&with("derive \"Copy\""), mir, "").expect("a slice of `Copy` structs");
    assert!(
        api.contains("x: &mut [T]") && api.contains("#[repr(transparent)]\npub struct T("),
        "{api}"
    );
    cannot_export(
        &with("drop \"c::drop\""),
        mir,
        "the elements of a slice of `T` aren't `Copy`",
    );
    let exposed = "derive \"Copy\"\nfield \"n\" \"u32\" public invariant";
    cannot_export(
        &with(exposed),
        mir,
        "its invariant mentions its public field `n`",
    );
    cannot_export(
        &takes,
        mir,
        "`&mut [T]` in the source is core::slice::MutSlice<c::T> in its MIR",
    );
    let nested = function("parameter x \"&[&[u8]]\"\nresult \"u32\"");
    cannot_export(
        &nested,
        mir,
        "a slice's elements have to be numbers, `bool`, arrays or a `Copy` struct",
    );
}

#[test]
fn other_crates() {
    let mir = "fn c::f(_0: u32) -> u32 { let _1: u32 _1 = call d::g(_0) return _1 }
        fn d::g(_0: u32) -> u32 { return _0 }";
    let plain = function("parameter x \"u32\"\nresult \"u32\"");
    cannot_export(&plain, mir, "the crate d, which has no interface here");
    assert!(export(&plain, mir, "[rs.stand-ins]\nd = \"real::d\"").is_ok());
    // One that was proven with it says so, and for which targets.
    assert!(export(&format!("{plain}crate d\n"), mir, "").is_ok());

    // What `d::g` takes and gives, of the terms here.
    let with = |parameter: &str, result: &str| {
        let terms = format!(
            "{BYTES} term t4 = core::slice::RefSlice<t0> term t5 = core::slice::MutSlice<t0> term t6 = u32
             term t7 = core::slice::RefSlice<t6> term t8 = d::Error term t9 = core::result::Result<t6, t8>
             term t10 = core::option::Option<t4> term t11 = core::result::Result<t6, t0> term t12 = c::T
             term t13 = unit term t14 = alloc::vec::Vec<t13, t1, t2> term t15 = u128 term t16 = alloc::vec::Vec<t15, t1, t2>"
        );
        let mir = format!(
            "fn c::f(_0: u32) -> u32 {{ {terms} let _1: {parameter} let _2: {result} _2 = call d::g(_1) return _0 }}
             fn d::g(_0: {parameter}) -> {result} {{ {terms} let _1: {result} return _1 }}
             type core::slice::RefSlice<t0> {{ variant(non_null, usize) }}
             type core::slice::MutSlice<t0> {{ variant(non_null, usize) }}
             type core::option::Option<t0> {{ variant() variant(t0) }}
             type core::result::Result<t0, t1> {{ variant(t0) variant(t1) }}
             type d::Error {{ variant() variant(u8) }} type c::T {{ variant(u32) }} {VEC}"
        );
        let interface = format!("{plain}public_type c::T {{\nderive \"Copy\"\n}}\n");
        export_all(&interface, &mir, "[rs.stand-ins]\nd = \"real::d\"")
    };
    let files = with("t5", "t11").expect("a buffer and a status");
    let (_, mir) = files
        .iter()
        .find(|(name, _)| *name == "mir.rs")
        .expect("the translation");
    assert!(
        mir.contains("::real::d::g({ let it = a0; core::slice::from_raw_parts_mut("),
        "{mir}"
    );
    // Rust would take a `Vec` of anything here, and count its room in other elements.
    let files = with("u32", "t3").expect("a buffer");
    let given = files
        .iter()
        .any(|(_, text)| text.contains("rt::vec_parts::<u8>(result)"));
    assert!(given);
    for (parameter, result, message) in [
        (
            "non_null",
            "u32",
            "can't take its parameter 0: no safe Rust type for non_null",
        ),
        ("raw_pointer", "u32", "no safe Rust type for raw_pointer"),
        ("f32", "u32", "no safe Rust type for f32"),
        (
            "t7",
            "u32",
            "no safe Rust type for core::slice::RefSlice<u32>",
        ),
        (
            "t10",
            "u32",
            "no safe Rust type for core::slice::RefSlice<u8>",
        ),
        ("t12", "u32", "no safe Rust type for c::T"),
        (
            "t14",
            "u32",
            "can't take its parameter 0: no translation for a `Vec` of `()`",
        ),
        (
            "u32",
            "t16",
            "can't give its result: no translation for a `Vec` of `u128`",
        ),
        (
            "u32",
            "non_null",
            "can't give its result: no safe Rust type for non_null",
        ),
        (
            "t4",
            "t4",
            "can't give its result: nothing says how long its slice lives",
        ),
        (
            "u32",
            "t10",
            "no safe Rust type for core::slice::RefSlice<u8>",
        ),
        ("u32", "t9", "no safe Rust type for d::Error"),
    ] {
        let error = with(parameter, result).expect_err(message);
        assert!(error.contains(message), "{message}: {error}");
    }
}

/// Rust aligns a `u128` to only 8 bytes there, and what Rattle proved loads it from 16.
#[test]
fn a_slice_of_u128_on_armv7() {
    let builds = |element: &str, target: &str| {
        let mir = format!(
            "fn c::f(_0: t1) -> u32 {{ term t0 = {element} term t1 = core::slice::RefSlice<t0> return 1:u32 }}
             type core::slice::RefSlice<t0> {{ term t1 = non_null variant(non_null, usize) }}"
        );
        let interface = function(&format!("parameter x \"&[{element}]\"\nresult \"u32\""));
        let folder = tempfile::tempdir().expect("a folder");
        let write = |name: &str, text: &str| {
            std::fs::write(folder.path().join(name), text).expect("a file");
        };
        for (name, text) in export_all(&interface, &mir, "").expect(element) {
            write(name, &text);
        }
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

/// Rust and Rattle count the room for these differently.
#[test]
fn elements_without_room() {
    for (element, term) in [("()", "unit"), ("u128", "u128"), ("[u8; 0]", "[t9; 0]")] {
        let interface = function(&format!(
            "parameter x \"Vec<{element}>\" \"alloc::vec::Vec\""
        ));
        let mir = format!(
            "fn c::f(_0: t3) -> unit {{ {} return 0:unit }} {VEC}",
            BYTES.replace("t0 = u8", &format!("t0 = {}", term.replace("t9", "u8")))
        );
        cannot_export(
            &interface,
            &mir,
            "whose elements have no size or are of 128 bits",
        );
    }
}

/// Rattle's MIR has an `async fn` as a type for what it keeps, and a `poll` that goes on from a label.
/// `rattle/cancellation` has a real one, and its README section says why we don't translate them.
#[test]
fn coroutines() {
    let poll = |entry: &str, label: &str| {
        let mir = format!(
            "fn poll(_0: non_null) -> u32 {{
                term t0 = task::future
                {entry}
                let _1: u32
                let _2: u32
                {label}
                loop {{
                    _1 = load *(_0: t0).0.1
                    store *(_0: t0).0.0 = 1:u32
                    return _1
                }}
            }}
            type task::future {{ variant(u32, u32) hides_niche }}"
        );
        translated(&mir, "poll")
    };
    let entry = "entry resume *(_0: t0).0.0 _2 2";
    // It is the coroutine alone that has no rule.
    poll("", "").expect("a plain function");
    for (entry, label) in [(entry, "label 0"), (entry, ""), ("", "label 0")] {
        let error = poll(entry, label).expect_err("a coroutine");
        assert!(
            error.contains("no translation for `a coroutine`"),
            "{error}"
        );
    }
}
