//! That each construct with no translation is refused, by name.

#[allow(dead_code)]
mod rustc;

fn translated(mir: &str, entry: &str) -> Result<String, String> {
    mir2rs::translate_for_testing(&rattle_ir::parse::parse(mir)?, &[entry.to_string()])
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
    assert!(error.contains("the text ends early"), "{error}");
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

/// What `real::d` keeps of [`DECLARED`].
const AXIOMS: &str = "the translation to Rust holds only if the module in the place of each crate keeps these contracts and none of these functions unwinds, and nothing here is proven of Rust

axiom d::g, of `::real::d::g`
    // Why: nothing runs it.
    pub fn g()
";
const DECLARED: &str = "declared d::g {\nsource pub fn g()\n}\n";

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
    if extra.contains("stand-ins") {
        write("stand-ins.axioms", AXIOMS);
    }
    let package = rattle_fixtures::package("c", interface, mir)?;
    mir2rs::files(
        &rattle_lower::library::Library::for_testing(
            folder.path(),
            rattle_ir::pkg::UnverifiedPackage::for_testing(package),
            None,
        )?,
        mir2rs::Goal::Speed,
    )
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
    let error = translated(&dropped, "c::f").expect_err("nor in a module for tests");
    assert!(error.contains("a thread local with a drop"), "{error}");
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
        &function("parameter x \"Vec<u8>\" \"alloc::vec::Vec\"\nresult \"u32\""),
        &mir("u32"),
        "`Vec<u8>` in the source is u32 in its MIR",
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
    cannot_export(
        &missing,
        mir,
        "its method `c::impl-From-for-T::from` isn't in the MIR",
    );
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
        "its `From<Error> for T`: its method `c::impl-From-for-T::from` isn't in the MIR",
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
fn an_opaque_owner_drops_its_linear_fields() {
    let mir = "fn c::f(_0: t0) -> t0 { term t0 = c::T return _0 }
        fn c::drop(_0: non_null) -> unit { return 0:unit }
        type c::T { term t0 = c::Lease variant(t0, u32) }
        type c::Lease { variant(u32) }";
    for visibility in ["private", "public"] {
        let fields = format!(
            "field \"lease\" \"Lease\" {visibility}\nfield \"id\" \"u32\" private\ndrop \"c::drop\""
        );
        let interface = owned("parameter x \"T\" \"c::T\"\nresult \"T\" \"c::T\"", &fields)
            + "public_type c::Lease {\nfield \"id\" \"u32\" private\n}\n";
        let api = export(&interface, mir, "").expect("the owner is opaque");
        assert!(api.contains("impl Drop for T {") && !api.contains("pub struct Lease"));
    }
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
    cannot_export(
        &converted,
        OWNED,
        "its method `c::impl-From-for-u32::from` isn't in the MIR",
    );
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
        "&mut (dyn FnMut(&u8) + Unconditional)",
        "&(dyn Fn(&[u8; 4]) -> &u8 + Unconditional)",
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

/// Validate callback surfaces independently of dispatch.
#[test]
fn callbacks_with_types_that_rust_cannot_have() {
    let with = |ty: &str, path: &str, own: &str| {
        let interface = function(&format!(
            "parameter x \"&mut (dyn FnMut({ty}) + Unconditional)\" \"{path}\""
        )) + "public_type c::E {\nderive \"Copy\"\nsend\nsync\nenum\nvariant \"A\" tuple\nfield \"0\" \"bool\" private\nvariant \"B\" unit\n}\n";
        let mir = format!(
            "fn c::f(_0: t5) -> unit {{ {BYTES} term t4 = unit term t5 = core::object::MutDyn<t4>
                 term t6 = c::E term t7 = u128 term t8 = {own} term t9 = generated_1<t8>
                 let _1: t8 let _2: t9 let _3: non_null let _4: non_null let _5: unit
                 _2 = construct t9.0(_1) _3 = extract _0.0.0 _4 = extract _0.0.1
                 _5 = call method table(_4).2.{FN_MUT}.0(_3, _2) return 0:unit }}
             type core::object::MutDyn<t0> {{ variant(non_null, non_null) }} type c::E {{ variant(bool) variant() }}
             type generated_1<t0> {{ variant(t0) }} type core::slice::RefSlice<t0> {{ variant(non_null, usize) }} {VEC}"
        );
        export(&interface, &mir, "")
    };
    let api = with("E", "c::E", "c::E").expect("an enum by value");
    assert!(api.contains("unsafe fn call0("), "{api}");
    // Even when only another closure is called, this one must be translatable.
    let error = with("&[E]", "c::E", "core::slice::RefSlice<t0>").expect_err("unsupported slice");
    assert!(error.contains("would need a copy"), "{error}");
    for (ty, path, own, message) in [
        (
            "&[E]",
            "c::E",
            "core::slice::RefSlice<t6>",
            "a callback's `&[E]`: a reference to elements of `E` would need a copy",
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

/// Rust's closure only has a direct call of `Fn` or `FnMut`, so whatever else MIR does with its table is refused.
#[test]
fn what_a_callback_of_rust_has_no_code_for() {
    let with = |body: &str| {
        let interface =
            function("parameter x \"&mut (dyn FnMut(u32) + Unconditional)\"\nresult \"()\"");
        let mir = format!(
            "fn c::f(_0: t1) -> unit {{ term t0 = unit term t1 = core::object::MutDyn<t0> term t2 = u32 term t3 = generated_1<t2>
                 let _1: non_null let _2: non_null let _3: t3 let _4: unit let _5: non_null let _6: u32
                 _1 = extract _0.0.0 _2 = extract _0.0.1 _3 = construct t3.0(_6) {body} return 0:unit }}
             fn c::inner(_0: non_null, _1: non_null) -> unit {{ let _2: unit _2 = call method table(_1).0.#bb6fbcc5043d0a1c.0(_0) return 0:unit }}
             type core::object::MutDyn<t0> {{ variant(non_null, non_null) }} type generated_1<t0> {{ variant(t0) }}"
        );
        export(&interface, &mir, "")
    };
    let api = with(&format!("_4 = call method table(_2).2.{FN_MUT}.0(_1, _3)")).expect("a call");
    assert!(api.contains("unsafe fn call0("), "{api}");
    for (body, message) in [
        (
            format!("with_witness _2: {FN_MUT} as t4 {{ }}"),
            "WithWitness reachable by an external callback",
        ),
        (
            format!("_5 = function_pointer method table(_2).2.{FN_MUT}.0"),
            "external callback Pointer",
        ),
        (
            "_4 = call method table(_2).0.#bb6fbcc5043d0a1c.0(_1)".into(),
            "Drop or compound dispatch `#bb6fbcc5043d0a1c`",
        ),
        (
            "_4 = call c::inner(_1, _2)".into(),
            "Drop or compound dispatch `#bb6fbcc5043d0a1c`",
        ),
        (
            format!("_4 = call method table(_2).2.{FN_MUT}.1(_1, _3)"),
            "external callback method 1",
        ),
    ] {
        let error = with(&body).expect_err(&body);
        assert!(error.contains(message), "{body}: {error}");
    }
}

/// Only the program's own tables can be of these, so a callback beside them changes nothing.
#[test]
fn a_callback_beside_other_tables() {
    let interface =
        function("parameter x \"&mut (dyn FnMut(u32) + Unconditional)\"\nresult \"()\"");
    for call in [
        "_4 = call method table(_5).0.#7d2.0(_1)".to_owned(),
        // Another closure's, as its argument shows.
        format!("_4 = call method table(_5).2.{FN_MUT}.0(_1, _7)"),
    ] {
        let mir = format!(
            "fn c::f(_0: t1) -> unit {{ term t0 = unit term t1 = core::object::MutDyn<t0> term t2 = u32 term t3 = generated_1<t2>
                 term t4 = u64 term t5 = generated_1<t4>
                 let _1: non_null let _2: non_null let _3: t3 let _4: unit let _5: non_null let _6: u32 let _7: t5
                 _1 = extract _0.0.0 _2 = extract _0.0.1 _3 = construct t3.0(_6)
                 _4 = call method table(_2).2.{FN_MUT}.0(_1, _3) {call} return 0:unit }}
             type core::object::MutDyn<t0> {{ variant(non_null, non_null) }} type generated_1<t0> {{ variant(t0) }}"
        );
        let api = export(&interface, &mir, "").unwrap_or_else(|error| panic!("{call}: {error}"));
        assert_eq!(api.matches("unsafe fn call0(").count(), 1, "{api}");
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
        error.contains("a reference to elements of `T` would need a copy"),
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

#[test]
fn opaque_types_debug_by_their_exported_name() {
    let interface = function("parameter x \"T\" \"c::T\"\nresult \"u32\"")
        + "public_type c::T {\nlifetime \"'a\"\nderive \"Copy\"\nfield \"value\" \"u8\" private\nsend\nsync\n}\n";
    let mir = "fn c::f(_0: t0) -> u32 { term t0 = c::T return 0:u32 } type c::T { variant(u8) }";
    let api =
        export(&interface, mir, "[rs.types]\n\"c::T\" = \"Alias\"\n").expect("an opaque handle");
    assert!(
        api.contains("impl<'a> core::fmt::Debug for Alias<'a>")
            && api.contains("f.write_str(\"Alias\")"),
        "{api}"
    );
}

#[test]
fn values_with_opaque_fields_derive_debug_without_leaking_them() {
    let interface = function("parameter x \"Value\" \"c::Value\"\nresult \"u32\"")
        + "public_type c::Numbers {\nderive \"Copy\"\nfield \"numbers\" \"(u64, Option<u64>)\" private\nsend\nsync\n}\n"
        + "public_type c::Text {\ndrop \"c::Text::impl-Drop::drop\"\nfield \"text\" \"String\" private\nfield \"tag\" \"u8\" private\nsend\nsync\n}\n"
        + "public_type c::Value {\n"
        + "drop \"c::Value::impl-Drop::drop\"\n"
        + "field \"numbers\" \"Numbers\" public\nfield \"text\" \"Text\" public\nsend\nsync\n}\n";
    let mir = format!(
        "fn c::f(_0: t4) -> u32 {{ {BYTES} term t4 = c::Value return 0:u32 }}\n\
         fn \"c::Text::impl-Drop::drop\"(_0: non_null) -> unit {{ return 0:unit }}\n\
         fn \"c::Value::impl-Drop::drop\"(_0: non_null) -> unit {{ return 0:unit }}\n\
         type c::Value {{ term t0 = c::Numbers term t1 = c::Text variant(t0, t1) }}\n\
         type c::Numbers {{ term t0 = u64 term t1 = core::option::Option<t0> variant(t0, t1) }}\n\
         type c::Text {{ term t0 = std::string::String variant(t0, u8) }}\n\
         type core::option::Option<t0> {{ variant() variant(t0) }}\n\
         type std::string::String {{ {BYTES} variant(t3) }} {VEC}"
    );
    let api = export(&interface, &mir, "").expect("opaque fields in a value");
    assert!(
        api.contains("#[derive(Debug)]") || api.contains("Debug, "),
        "{api}"
    );
    assert!(
        api.contains("core::fmt::Debug for Numbers") && api.contains("core::fmt::Debug for Text"),
        "{api}"
    );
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
    let api = takes_struct("&T", &field("Vec<String>"), "variant(t7, t3)")
        .expect("a borrowed view avoids converting each nested element");
    assert!(
        api.contains("x: TRef<'_>")
            && api.contains("a0.0.as_ptr().cast::<u8>()")
            && !api.contains("would convert every element"),
        "{api}"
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

const STRICT: &str = "no-boundary-alloc = true\n";
const STRINGS: &str = "term t0 = std::string::String term t1 = alloc::alloc::Global
    term t2 = impl \"alloc::alloc::impl-Allocator-for-Global\" term t3 = alloc::vec::Vec<t0, t1, t2>";

#[track_caller]
fn refuses_copy(interface: &str, mir: &str, details: &[&str]) {
    export(interface, mir, "").expect("by-value conversion is opt-in strict");
    let error = export(interface, mir, STRICT).expect_err("allocating boundary conversion");
    for part in details.iter().copied().chain([
        "no-boundary-alloc",
        "String",
        "opaque",
        "#[repr(C)]",
        "TRef",
    ]) {
        assert!(error.contains(part), "missing {part}: {error}");
    }
}

#[test]
fn no_boundary_alloc_checks_both_directions() {
    let types = format!("type std::string::String {{ {BYTES} variant(t3) }} {VEC}");
    refuses_copy(
        &function("parameter list \"Vec<String>\"\nresult \"u32\""),
        &format!("fn c::f(_0: t3) -> u32 {{ {STRINGS} return 0:u32 }} {types}"),
        &["c::f", "parameter `list`", "vec_incoming"],
    );
    refuses_copy(
        &function("result \"Vec<String>\""),
        &format!("fn c::f() -> t3 {{ {STRINGS} let _0: t3 return _0 }} {types}"),
        &["c::f", "return", "vec_outgoing"],
    );
    export(
        &function("parameter bytes \"Vec<u8>\"\nresult \"Vec<u8>\""),
        &format!("fn c::f(_0: t3) -> t3 {{ {BYTES} return _0 }} {VEC}"),
        STRICT,
    )
    .expect("exact Vec transfers its allocation");
    export(
        &(function("parameter handle \"T\" \"c::T\"\nresult \"T\" \"c::T\"")
          + "public_type c::T {\ndrop \"c::T::impl-Drop::drop\"\nfield \"items\" \"Vec<String>\" private\n}\n"),
        &format!("fn c::f(_0: t0) -> t0 {{ term t0 = c::T return _0 }}
        fn \"c::T::impl-Drop::drop\"(_0: non_null) -> unit {{ return 0:unit }}
        type c::T {{ {STRINGS} variant(t3) }} {types}"),
        STRICT,
    ).expect("opaque handle keeps MIR ownership");
}

#[test]
fn no_boundary_alloc_follows_value_fields_and_impls_but_not_views() {
    let structure =
        format!("public_type c::T {{\n{DERIVED}field \"items\" \"Vec<String>\" public\n}}\n");
    let types = format!(
        "type c::T {{ {STRINGS} variant(t3) }}
        type std::string::String {{ {BYTES} variant(t3) }} {VEC}"
    );
    refuses_copy(
        &(function("parameter x \"T\" \"c::T\"\nresult \"u32\"") + &structure),
        &format!("fn c::f(_0: t0) -> u32 {{ term t0 = c::T return 0:u32 }} {types}"),
        &["c::f", "parameter `x`", "T.items", "vec_incoming"],
    );
    let result = "type core::result::Result<t0, t1> { variant(t0) variant(t1) }";
    refuses_copy(
        &(function("result \"Result<E, u8>\"") + &structure
          + "public_type c::E {\ndrop \"c::E::impl-Drop::drop\"\nsend\nsync\nenum\nvariant \"Data\" named\nfield \"entry\" \"T\" private\nvariant \"None\" unit\n}\n"),
        &format!("fn c::f() -> t2 {{ term t0 = c::E term t1 = u8 term t2 = core::result::Result<t0, t1> let _0: t2 return _0 }}
        type c::E {{ term t0 = c::T variant(t0) variant() }} {result} {types}"),
        &["c::f", "return", "E::Data.entry", "T.items", "vec_outgoing"],
    );

    let interface = function("parameter x \"&T\" \"c::T\"\nresult \"u32\"") + &structure;
    let mir = format!("fn c::f(_0: non_null) -> u32 {{ return 0:u32 }} {types}");
    let api = export(&interface, &mir, STRICT).expect("borrowed view");
    assert!(
        api.contains("pub struct TRef") && api.contains("pub fn try_to_owned"),
        "{api}"
    );
    assert!(
        !api.contains("T__into_mir") && !api.contains("T__from_mir"),
        "{api}"
    );
    refuses_copy(
        &format!("{interface}public_impl c \"From<u32>\" for \"T\"\n"),
        &format!(
            "{mir} fn \"c::impl-From-for-T::from\"(_0: u32) -> t0 {{ term t0 = c::T let _1: t0 return _1 }}"
        ),
        &["impl From", "return", "T.items", "vec_outgoing"],
    );
    refuses_copy(
        &format!(
            "{interface}public_impl c \"TryFrom<Vec<String>>\" for \"T\" \"c::impl-TryFrom-for-T::try_from\" error \"u8\"\n"
        ),
        &format!(
            "{mir} {result} fn \"c::impl-TryFrom-for-T::try_from\"(_0: t3) -> t6 {{ {STRINGS} term t4 = c::T term t5 = u8 term t6 = core::result::Result<t4, t5> let _1: t6 return _1 }}"
        ),
        &["impl TryFrom", "parameter", "vec_incoming"],
    );
}

#[test]
fn deep_borrowed_enum_inputs_are_refused() {
    let interface = function("parameter x \"&E\" \"c::E\"\nresult \"u32\"")
        + "public_type c::E {\nderive \"Copy\"\nsend\nsync\nenum\nvariant \"A\" tuple\nfield \"items\" \"Vec<String>\" private\nvariant \"B\" unit\n}\n";
    let mir = format!(
        "fn c::f(_0: non_null) -> u32 {{ term t0 = c::E return 0:u32 }}
         type c::E {{ {BYTES} term t4 = std::string::String term t5 = alloc::vec::Vec<t4, t1, t2> variant(t5) variant() }}
         type std::string::String {{ {BYTES} variant(t3) }}
         type core::slice::RefSlice<t0> {{ variant(non_null, usize) }} {VEC}"
    );
    let error = export(&interface, &mir, "").expect_err("an enum view is unsupported");
    assert!(error.contains("deep borrowed view of enum"), "{error}");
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
        let mut mir = rattle_ir::parse::parse(&mir).expect("a function");
        // Use the compiler's definition whenever a conversion root already brought it in.
        if package.program.definitions.contains_key(path) {
            mir.definitions.remove(path);
        }
        package
            .program
            .join(mir)
            .expect("nothing else is called so");
        let function = one.functions.into_values().next().expect("a function");
        let export = "boundary::f".to_string();
        package.interface.functions.insert(export.clone(), function);
        let error = mir2rs::files(
            &rattle_lower::library::Library::for_testing(
                folder,
                rattle_ir::pkg::UnverifiedPackage::for_testing(package),
                Some(&[export]),
            )
            .expect("valid test library"),
            mir2rs::Goal::Speed,
        );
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

/// An export that only borrows one of these has its definition now, and the rules of borrowed views still refuse it. Without the
/// definition none is made up.
#[test]
fn real_types_that_are_borrowed_and_never_read() {
    let folder = std::path::Path::new("../rattle/boundary");
    // Its own has more about the other exports.
    let config = tempfile::tempdir().expect("a folder");
    std::fs::write(config.path().join("snek.toml"), "[rs]\nexports = []\n").expect("a file");
    let export = |path: &str, is_there: bool| {
        let mut package = rattle_ir::proof::package(folder).expect("its package");
        let name = path.rsplit("::").next().expect("its name");
        let one = format!("public_fn c::f {{\nparameter x \"&{name}\" \"{path}\"\n}}\n");
        let one = rattle_fixtures::interface("boundary", &one).expect("a function");
        let mir = "fn boundary::f(_0: non_null) -> unit { return 0:unit }";
        let mir = rattle_ir::parse::parse(mir).expect("a function");
        package
            .program
            .join(mir)
            .expect("nothing else is called so");
        if !is_there {
            let own = package.program.definitions.remove(path);
            own.expect("the definition that `mirtext` writes");
        }
        let function = one.functions.into_values().next().expect("a function");
        let export = "boundary::f".to_string();
        package.interface.functions.insert(export.clone(), function);
        let package = rattle_ir::pkg::UnverifiedPackage::for_testing(package);
        let library =
            rattle_lower::library::Library::for_testing(config.path(), package, Some(&[export]));
        mir2rs::files(&library.expect("valid test library"), mir2rs::Goal::Speed).map(|_| ())
    };
    for name in ["Sole", "Sash", "Drawer"] {
        let path = format!("boundary::unread::{name}");
        export(&path, true).unwrap_or_else(|error| panic!("{name}: {error}"));
        let error = export(&path, false).expect_err(name);
        let message = format!("the type {path} isn't in the input");
        assert!(error.contains(&message), "{error}");
    }
    for (path, message) in [
        ("boundary::crossing::Event", "leads to an opaque type"),
        ("boundary::crossing::Small", "has the invariant `below`"),
        ("boundary::crossing::Loud", "it has a destructor of its own"),
    ] {
        let error = export(path, true).expect_err(message);
        assert!(error.contains(message), "{error}");
    }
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
                "public_type c::E {{\n{lines}\nsend\nsync\nenum\nvariant \"A\" tuple\nfield \"0\" \"bool\" private\nvariant \"B\" unit\n}}\n"
            );
        let mir = format!(
            "fn c::f(_0: {mir}) -> u32 {{ term t0 = c::E term t1 = core::slice::RefSlice<t0> return 0:u32 }}
             type c::E {{ variant(bool) variant() }} type core::slice::RefSlice<t0> {{ variant(non_null, usize) }}"
        );
        export(&interface, &mir, "")
    };
    let (copy, owned) = ("derive \"Copy\"", "drop \"c::E::impl-Drop::drop\"");
    assert!(on_enum("&E", copy, "non_null").is_ok());
    assert!(on_enum("&mut E", owned, "non_null").is_ok());
    let non_exhaustive = format!("{copy}\nnon_exhaustive");
    let api = on_enum("&E", &non_exhaustive, "non_null").expect("a non-exhaustive view");
    assert!(api.contains("#[non_exhaustive]\n#[derive"), "{api}");
    for (ty, lines, mir, message) in [
        ("&'a E", copy, "non_null", "could be kept after the call"),
        (
            "&'a mut E",
            owned,
            "non_null",
            "could be kept after the call",
        ),
        (
            "&[E]",
            copy,
            "t1",
            "a reference to elements of `E` would need a copy",
        ),
    ] {
        let error = on_enum(ty, lines, mir).expect_err(ty);
        assert!(error.contains(message), "{ty}: {error}");
    }
}

#[test]
fn a_non_exhaustive_enum_view_keeps_its_attribute() {
    let interface = function("result \"&'static E\" \"c::E\"")
        + "public_type c::E {\nnon_exhaustive\nderive \"Drop\"\ndrop \"c::E::impl-Drop::drop\"\nsend\nsync\nenum\nvariant \"Message\" tuple\nfield \"0\" \"Vec<u8>\" private\nvariant \"Closed\" unit\n}\n";
    let mir = r#"fn c::f() -> non_null { let _0: non_null _0 = static_pointer c::S return _0 }
        fn "c::E::impl-Drop::drop"(_0: non_null) -> unit { return 0:unit }
        type c::E { term t0 = u8 term t1 = alloc::alloc::Global term t2 = impl "alloc::alloc::impl-Allocator-for-Global" term t3 = alloc::vec::Vec<t0, t1, t2> variant(t3) variant() }
        type alloc::vec::Vec<t0, t1, t2> { term t3 = alloc::vec::Header<t0> variant(t3, t1) }
        type alloc::vec::Header<t0> { variant(non_null, usize, usize) }
        type alloc::alloc::Global { variant() }
        static c::S: u32 { initial 0:u32 }"#;
    let api = export(interface.as_str(), mir, "").expect("a borrowed enum view");
    let view = api.find("pub enum ERef").unwrap_or_else(|| panic!("{api}"));
    let prefix = &api[..view];
    assert!(
        prefix.contains("#[non_exhaustive]\n#[derive(Clone, Copy)]"),
        "{prefix}"
    );
}

#[test]
fn a_downstream_exhaustive_match_on_the_view_fails_to_compile() {
    let interface = function("result \"&'static E\" \"c::E\"")
        + "public_type c::E {\nnon_exhaustive\nderive \"Drop\"\ndrop \"c::E::impl-Drop::drop\"\nsend\nsync\nenum\nvariant \"Message\" tuple\nfield \"0\" \"Vec<u8>\" private\nvariant \"Closed\" unit\n}\n";
    let mir = r#"fn c::f() -> non_null { let _0: non_null _0 = static_pointer c::S return _0 }
        fn "c::E::impl-Drop::drop"(_0: non_null) -> unit { return 0:unit }
        type c::E { term t0 = u8 term t1 = alloc::alloc::Global term t2 = impl "alloc::alloc::impl-Allocator-for-Global" term t3 = alloc::vec::Vec<t0, t1, t2> variant(t3) variant() }
        type alloc::vec::Vec<t0, t1, t2> { term t3 = alloc::vec::Header<t0> variant(t3, t1) }
        type alloc::vec::Header<t0> { variant(non_null, usize, usize) }
        type alloc::alloc::Global { variant() }
        static c::S: u32 { initial 0:u32 }"#;
    let package = rattle_fixtures::package("c", &interface, mir).expect("the package");
    let lines = [
        "fn downstream(view: ERef<'static>) { match view { ERef::Message(_) => {}, ERef::Closed => {} } }"
            .to_string(),
    ];
    let files = rustc::generate(package, &["c::f".to_string()]).expect("the translation");
    let folder = tempfile::tempdir().expect("a folder");
    for (name, text) in files {
        let name = if name == "lib.rs" {
            "api_root.rs"
        } else {
            name
        };
        std::fs::write(folder.path().join(name), text).expect("a generated file");
    }
    std::fs::write(
        folder.path().join("lib.rs"),
        "mod api; mod mir; mod rt; mod simd; pub use api::*;\n",
    )
    .expect("a crate root");
    let library = folder.path().join("libgenerated.rlib");
    let output = std::process::Command::new("rustc")
        .args([
            "--edition=2024",
            "--crate-name",
            "generated",
            "--crate-type=rlib",
            "lib.rs",
            "-o",
        ])
        .arg(&library)
        .current_dir(folder.path())
        .output()
        .expect("rustc starts");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    std::fs::write(
        folder.path().join("main.rs"),
        format!(
            "extern crate generated; use generated::*;\n{}",
            lines.join("\n")
        ),
    )
    .expect("a downstream file");
    let output = std::process::Command::new("rustc")
        .args(["--edition=2024", "--crate-type=lib", "main.rs", "--extern"])
        .arg(format!("generated={}", library.display()))
        .current_dir(folder.path())
        .output()
        .expect("rustc starts");
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success() && errors.contains("non-exhaustive patterns"),
        "{errors}"
    );
}

/// An enum of names is one number in both, so a reference to one or to a list of them needs no conversion.
#[test]
fn enums_that_are_only_a_number() {
    let on = |ty: &str, lines: &str, variants: &str, own: &str| {
        let interface = function(&format!("parameter x \"{ty}\" \"c::E\"\nresult \"u32\""))
            + &format!("public_type c::E {{\n{lines}\nsend\nsync\nenum\n{variants}\n}}\n");
        let parameter = if ty.contains('[') { "t1" } else { "non_null" };
        let mir = format!(
            "fn c::f(_0: {parameter}) -> u32 {{ term t0 = c::E term t1 = core::slice::RefSlice<t0> return 0:u32 }}
             type c::E {{ {own} }} type core::slice::RefSlice<t0> {{ variant(non_null, usize) }}"
        );
        export(&interface, &mir, "")
    };
    let (copy, owned) = ("derive \"Copy\"", "drop \"c::E::impl-Drop::drop\"");
    let names = "variant \"A\" unit\nvariant \"B\" unit";
    let two = "variant() variant()";
    for (ty, lines) in [
        ("&E", copy),
        ("&'static E", copy),
        ("&mut E", owned),
        ("&[E]", copy),
    ] {
        let api = on(ty, lines, names, two).unwrap_or_else(|error| panic!("{ty}: {error}"));
        assert!(
            api.contains("#[repr(u8)]\npub enum E") && !api.contains("lent_a0"),
            "{ty}: {api}"
        );
    }
    let error = on("&[E]", owned, names, two).expect_err("it isn't `Copy`");
    assert!(error.contains("aren't `Copy`"), "{error}");

    for (numbers, repr) in [
        ([3, 200], "u8"),
        ([-1, 5], "i8"),
        ([-1, 200], "i16"),
        ([0, 65536], "u32"),
    ] {
        let own = format!("{two} discriminants {numbers:?}");
        let api = on("&[E]", copy, names, &own).unwrap_or_else(|error| panic!("{own}: {error}"));
        let [a, b] = numbers;
        assert!(
            api.contains(&format!(
                "#[repr({repr})]\npub enum E {{\n    A = {a},\n    B = {b},\n}}"
            )),
            "{api}"
        );
    }
    // One variant alone takes no room, so there is no number.
    let error = on("&[E]", copy, "variant \"A\" unit", "variant()").expect_err("no tag");
    assert!(
        error.contains("elements of `E` would need a copy"),
        "{error}"
    );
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
        "the elements of type `T` behind a reference aren't `Copy`",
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
        "the elements behind a reference have to be numbers, `bool`, arrays or a `Copy` struct",
    );
}

#[test]
fn other_crates() {
    let mir = "fn c::f(_0: u32) -> u32 { let _1: u32 _1 = call d::g(_0) return _1 }
        fn d::g(_0: u32) -> u32 { return _0 }";
    let plain = function("parameter x \"u32\"\nresult \"u32\"");
    cannot_export(&plain, mir, "the crate d, which has no interface here");
    let declared = format!("{plain}{DECLARED}");
    let stands = "[rs.stand-ins]\nd = \"real::d\"";
    let api = export(&declared, mir, stands).expect("a stand-in");
    assert!(api.contains(
        "// conditional (stand-ins.axioms): `::real::d` runs in the place of the crate `d`"
    ));
    assert!(api.contains("whatever the arguments. This Rust is conditional (stand-ins.axioms)."));
    // Another contract than the one that someone read.
    let changed = declared.replace("fn g()", "fn g()\nsource     ensures { result ≡ 1 }");
    let error = export(&changed, mir, stands).expect_err("another contract");
    assert!(error.contains("other contracts as given"), "{error}");
    for (entry, why) in [
        ("core = \"real::d\"", "nothing can stand in for `core`"),
        ("c = \"real::d\"", "nothing can stand in for `c`"),
        ("d = \"real::d(); x\"", "isn't the path of a module"),
        ("d = \"real::d\"\ne = \"real::e\"", "calls `e`"),
    ] {
        let error = export(&declared, mir, &format!("[rs.stand-ins]\n{entry}")).expect_err(why);
        assert!(error.contains(why), "{error}");
    }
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
        let interface = format!("{declared}public_type c::T {{\nderive \"Copy\"\n}}\n");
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
fn a_reference_to_u128_on_armv7() {
    let builds = |written: &str, target: &str| {
        let element = written.trim_matches(|it: char| !it.is_ascii_alphanumeric());
        let (element, _) = element.split_once(';').unwrap_or((element, ""));
        let element = element.trim_start_matches("mut ").trim_start_matches('[');
        let ty = if written == format!("&[{element}]") {
            "t1"
        } else {
            "non_null"
        };
        let mir = format!(
            "fn c::f(_0: {ty}) -> u32 {{ term t0 = {element} term t1 = core::slice::RefSlice<t0> return 1:u32 }}
             type core::slice::RefSlice<t0> {{ term t1 = non_null variant(non_null, usize) }}"
        );
        let interface = function(&format!("parameter x \"{written}\"\nresult \"u32\""));
        let folder = tempfile::tempdir().expect("a folder");
        let write = |name: &str, text: &str| {
            std::fs::write(folder.path().join(name), text).expect("a file");
        };
        for (name, text) in export_all(&interface, &mir, "").expect(written) {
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
    for (narrow, wide) in [
        ("&[u64]", "&[u128]"),
        ("&u64", "&u128"),
        ("&mut i64", "&mut i128"),
        ("&[u64; 3]", "&[u128; 3]"),
        ("&mut [u64; 3]", "&mut [u128; 3]"),
    ] {
        assert_eq!(builds(narrow, arm), Ok(()), "{narrow}");
        assert_eq!(builds(wide, "wasm32-wasip1"), Ok(()), "{wide}");
        let error = builds(wide, arm).expect_err("it has another alignment");
        assert!(error.contains("another alignment"), "{wide}: {error}");
    }
}

/// `NonZero` and `Range` as MIR has them.
const DIRECT: &str = r#"
    type core::num::nonzero::NonZero<t0, t1> { term t2 = part t1.1 variant(t2) }
    type core::num::nonzero::InnerU32 { variant(u32) valid 1 18446744073709551615 }
    impl "core::num::nonzero::impl-Integer-for-u32" { trait core::num::nonzero::Integer
        term t0 = u32 term t1 = core::num::nonzero::InnerU32 part t0 part t1 }
    type core::ops::range::Range<t0> { variant(t0, t0) }"#;
const NON_ZERO: &str = "\"core::num::nonzero::NonZero\"";
const RANGE: &str = "\"core::ops::range::Range\"";

/// References that need no copy, and the types of `core` that rustc checks.
#[test]
fn numbers_and_arrays_behind_a_reference() {
    let takes = |ty: &str| function(&format!("parameter x \"{ty}\"\nresult \"u32\""));
    let mir = "fn c::f(_0: non_null) -> u32 { term t0 = u8 term t1 = [t0; 4] term t2 = i16 term t3 = [t2; 4] term t4 = [t3; 2] return 0:u32 }";
    for (ty, rust, layout) in [
        ("&u8", "&u8", "<u8>(1, 1)"),
        ("&mut bool", "&mut bool", "<bool>(1, 1)"),
        ("&mut MaybeNan<f64>", "&mut f64", "<f64>(8, "),
        ("&mut u128", "&mut u128", "<u128>(16, 16)"),
        ("&'static [u8; 4]", "&'static [u8; 4]", "<[u8; 4]>(4, 1)"),
        (
            "&mut [[i16; 4]; 2]",
            "&mut [[i16; 4]; 2]",
            "<[[i16; 4]; 2]>(16, 2)",
        ),
    ] {
        let api = export(&takes(ty), mir, "").unwrap_or_else(|error| panic!("{ty}: {error}"));
        assert!(api.contains(&format!("x: {rust})")), "{ty}: {api}");
        let is_checked = api.contains(&format!("rt::check_layout::{layout}"));
        assert!(is_checked, "{ty}: {api}");
    }
    let elements = "the elements behind a reference have to be numbers";
    let leads = "no rule for what its reference leads to";
    for (ty, message) in [
        ("&[String; 2]", elements),
        ("&mut [(u8, u8); 2]", elements),
        ("&[Option<u8>; 2]", elements),
        ("&[&u8; 2]", elements),
        // A constant is a number by now, so a name is one of a `const` parameter.
        ("&[u8; KEY]", "no rule for the length `KEY`"),
        ("&[char; 2]", "no rule for its `char`"),
        ("&char", leads),
        ("&&u8", leads),
        ("&(u8, u8)", leads),
        (
            "&[[u128; 2]; 2]",
            "elements of `[u128; 2]` would need a copy",
        ),
    ] {
        cannot_export(&takes(ty), mir, message);
    }
    cannot_export(
        &takes("&u8"),
        IDENTITY,
        "`&u8` in the source is u32 in its MIR",
    );

    // An array of a type of the crate, which Rust has to lay out as MIR does and be free to copy.
    let of = |ty: &str, lines: &str| {
        let mir = "fn c::f(_0: non_null) -> u32 { term t0 = c::T term t1 = [t0; 2] return 0:u32 }
            fn c::drop(_0: non_null) -> unit { return 0:unit } type c::T { variant(u32) }";
        let takes = function(&format!("parameter x \"{ty}\" \"c::T\"\nresult \"u32\""));
        export(
            &format!("{takes}public_type c::T {{\n{lines}\n}}\n"),
            mir,
            "",
        )
    };
    let api = of("&mut [T; 2]", "derive \"Copy\"").expect("a `Copy` struct");
    assert!(api.contains("x: &mut [T; 2]"), "{api}");
    let error = of("&[T; 2]", "drop \"c::drop\"").expect_err("it isn't `Copy`");
    assert!(error.contains("aren't `Copy`"), "{error}");
    let mir = "fn c::f(_0: non_null) -> u32 { term t0 = c::E term t1 = [t0; 4] return 0:u32 } type c::E { variant(bool) variant() }";
    let on_enum = function("parameter x \"&[E; 4]\" \"c::E\"\nresult \"u32\"")
        + "public_type c::E {\nderive \"Copy\"\nsend\nsync\nenum\nvariant \"A\" tuple\nfield \"0\" \"bool\" private\nvariant \"B\" unit\n}\n";
    cannot_export(&on_enum, mir, "elements of `E` would need a copy");
}

/// What a result borrows has to be the caller's.
#[test]
fn a_borrowed_number_cannot_escape() {
    let gives = |lines: &str, mir: &str| {
        let interface = function(lines)
            + "public_type c::E {\nderive \"Copy\"\nsend\nsync\nenum\nvariant \"A\" tuple\nfield \"0\" \"bool\" private\nvariant \"B\" unit\n}\n";
        let mir = format!(
            "fn c::f({mir}) -> non_null {{ term t0 = u8 term t1 = [t0; 4] term t2 = c::E term t3 = unit term t4 = core::object::MutDyn<t3> return _0 }}
             type c::E {{ variant(bool) variant() }} type core::object::MutDyn<t0> {{ variant(non_null, non_null) }}"
        );
        export(&interface, &mir, "")
    };
    let part = "lifetime 'a\nparameter x \"&'a [u8; 4]\"\nresult \"&'a u8\"";
    let api = gives(part, "_0: non_null").expect("a part of what the caller has");
    assert!(
        api.contains("pub fn f<'a>(x: &'a [u8; 4]) -> &'a u8"),
        "{api}"
    );
    let block = "parameter x \"&mut u8\"\nresult \"&mut [u8; 4]\"";
    let api = gives(block, "_0: non_null").expect("only one lifetime");
    assert!(
        api.contains("pub fn f(x: &mut u8) -> &mut [u8; 4]"),
        "{api}"
    );

    for (lines, mir, message) in [
        // MIR has the enum only for the call, and no other argument has the `'a`.
        (
            "lifetime 'a\nparameter x \"&u8\"\nparameter y \"&E\" \"c::E\"\nresult \"&'a u8\"",
            "_0: non_null, _1: non_null",
            "its result could keep a value that MIR only has for the call",
        ),
        (
            "lifetime 'a\nparameter x \"&'a u8\"\nparameter y \"&mut (dyn FnMut(u8) + Unconditional)\"\nresult \"&'a [u8; 4]\"",
            "_0: non_null, _1: t4",
            "its result could keep the callback",
        ),
        (
            "parameter x \"&u8\"\nparameter y \"&u8\"\nresult \"&'_ u8\"",
            "_0: non_null, _1: non_null",
            "has a lifetime without a name",
        ),
    ] {
        let error = gives(lines, mir).expect_err(message);
        assert!(error.contains(message), "{message}: {error}");
    }
}

/// `Holder<'a>` that MIR has as Rust does, `Event<'a>` and `T` that Rust lays out in its own way, and a function of these.
fn with_lent(lines: &str, mir: &str, result: &str) -> Result<String, String> {
    let interface = function(lines)
        + "public_type c::Holder {\nlifetime \"'a\"\ndrop \"c::drop\"\nfield \"0\" \"&'a [u8]\" private\n}\n"
        + "public_type c::Event {\nlifetime \"'a\"\nderive \"Copy\"\nsend\nsync\nenum\nvariant \"A\" tuple\nfield \"0\" \"&'a [u8]\" private\nvariant \"B\" unit\n}\n"
        + "public_type c::T {\ndrop \"c::T::impl-Drop::drop\"\nsend\nsync\nfield \"a\" \"String\" public\nfield \"b\" \"Vec<u8>\" public\n}\n";
    let local = mir.split(", ").count();
    let mir = format!(
        "fn c::f({mir}) -> {result} {{ {BYTES} term t4 = core::slice::RefSlice<t0> term t5 = c::Event term t6 = bool
             term t7 = core::result::Result<t5, t6> term t8 = c::Holder term t9 = c::T term t10 = core::option::Option<t9>
             let _{local}: {result} return _{local} }}
         fn c::drop(_0: non_null) -> unit {{ return 0:unit }}
         type c::Holder {{ term t0 = u8 term t1 = core::slice::RefSlice<t0> variant(t1) }}
         type c::Event {{ term t0 = u8 term t1 = core::slice::RefSlice<t0> variant(t1) variant() }}
         type c::T {{ {BYTES} term t4 = std::string::String variant(t4, t3) }}
         type std::string::String {{ {BYTES} variant(t3) }}
         type core::result::Result<t0, t1> {{ variant(t0) variant(t1) }}
         type core::option::Option<t0> {{ variant() variant(t0) }}
         type core::slice::RefSlice<t0> {{ variant(non_null, usize) }} {VEC}"
    );
    export(&interface, &mir, "")
}

const OUT: &str = "parameter out \"&mut Vec<u8>\" \"alloc::vec::Vec\"\n";
const KEPT: &str = "could be kept after the call";
const HELD: &str = "its result could keep a value that MIR only has for the call";

/// A deep `T` whose borrowed input can be the source of a named borrowed result.
fn deep_borrowed_result(lines: &str, parameters: &str) -> Result<String, String> {
    let interface = function(lines)
        + "public_type c::T {\n"
        + DERIVED
        + "field \"items\" \"Vec<String>\" public\n}\n";
    let mir = format!(
        "fn c::f({parameters}) -> non_null {{ return _0 }}
         fn c::drop(_0: non_null) -> unit {{ return 0:unit }}
         type c::T {{ term t0 = std::string::String term t1 = alloc::alloc::Global
             term t2 = impl \"alloc::alloc::impl-Allocator-for-Global\" term t3 = alloc::vec::Vec<t0, t1, t2> variant(t3) }}
         type std::string::String {{ {BYTES} variant(t3) }} {VEC}"
    );
    export(&interface, &mir, "")
}

/// Its names say that a result borrows from another argument than the one that MIR only has for the call.
#[test]
fn a_result_beside_what_is_lent() {
    let data = "parameter data \"&'a [u8]\"\n";
    let event = "result \"Result<Event<'a>, bool>\" \"c::Event\"";
    let api = with_lent(
        &format!("lifetime 'a\n{data}{OUT}{event}"),
        "_0: t4, _1: non_null",
        "t7",
    )
    .expect("it only borrows `data`");
    assert!(
        api.contains("pub fn f<'a>(data: &'a [u8], out: &mut Vec<u8>) -> Result<Event<'a>, bool>"),
        "{api}"
    );
    assert!(api.contains("core::ptr::write(a1, "), "{api}");
    // So it is beside a `&` to a struct that Rust lays out in its own way, and to an `Option` of one.
    for (ty, value, writes) in [
        ("&T", "T__ref_into_mir(a1)", false),
        ("&Option<T>", "Some(it) =>", false),
        ("&mut Option<T>", "core::ptr::read(a1)", true),
    ] {
        let lines = format!("lifetime 'a\n{data}parameter x \"{ty}\" \"c::T\"\n{event}");
        let api = with_lent(&lines, "_0: t4, _1: non_null", "t7");
        let api = api.unwrap_or_else(|error| panic!("{ty}: {error}"));
        assert!(api.contains(value), "{ty}: {api}");
        assert_eq!(api.contains("core::ptr::write(a1, "), writes, "{ty}: {api}");
    }

    for (lines, message) in [
        // The source leaves the lifetime out, or an argument that is lent has it too.
        (
            format!("lifetime 'a\n{data}{OUT}result \"Result<Event, bool>\" \"c::Event\""),
            "has a lifetime without a name",
        ),
        (
            format!("lifetime 'a\n{data}parameter x \"&mut Event<'a>\" \"c::Event\"\n{event}"),
            HELD,
        ),
        // Nothing that is passed has it.
        (
            format!("lifetime 'a\nparameter data \"&[u8]\"\n{OUT}{event}"),
            HELD,
        ),
        (
            format!(
                "parameter data \"&[u8]\"\n{OUT}result \"Result<Event<'static>, bool>\" \"c::Event\""
            ),
            HELD,
        ),
    ] {
        let error = with_lent(&lines, "_0: t4, _1: non_null", "t7").expect_err(&lines);
        assert!(error.contains(message), "{lines}: {error}");
    }
}

#[test]
fn a_named_result_may_borrow_from_a_deep_view_input() {
    for parameters in ["_0: non_null", "_0: non_null, _1: non_null"] {
        let lines = if parameters.contains(",") {
            "lifetime 'a\nparameter x \"&'a T\" \"c::T\"\nparameter out \"&mut Vec<u8>\" \"alloc::vec::Vec\"\nresult \"&'a u8\""
        } else {
            "lifetime 'a\nparameter x \"&'a T\" \"c::T\"\nresult \"&'a u8\""
        };
        let api = deep_borrowed_result(lines, parameters).expect("a deep view keeps MIR's value");
        assert!(api.contains("x: TRef<'a>"), "{api}");
    }
}

/// What MIR only has for the call can't leave by the receiver, by another argument, by the result or for `'static`.
#[test]
fn what_is_lent_cannot_escape() {
    let holder = "parameter out \"&mut Holder<'a>\" \"c::Holder\"\n";
    for (name, lines, mir, result, message) in [
        (
            "by the receiver",
            "on \"Holder<'a>\" \"c::Holder\"\non_lifetime 'a\nreceiver \"&mut self\"\nparameter x \"&'a T\" \"c::T\"".to_string(),
            "_0: non_null, _1: non_null",
            "unit",
            KEPT,
        ),
        // Rust gives the result the receiver's lifetime, if it has no other.
        (
            "by the result, from the receiver",
            "on \"T\" \"c::T\"\nreceiver \"&self\"\nresult \"&[u8]\"".to_string(),
            "_0: non_null",
            "t4",
            HELD,
        ),
        (
            "by the result, from the receiver and with a name",
            "on \"T\" \"c::T\"\nlifetime 'a\nreceiver \"&self\"\nparameter data \"&'a [u8]\"\nresult \"&'a [u8]\"".to_string(),
            "_0: non_null, _1: t4",
            "t4",
            HELD,
        ),
        (
            "by another argument",
            format!("lifetime 'a\n{holder}parameter x \"&'a T\" \"c::T\""),
            "_0: non_null, _1: non_null",
            "unit",
            KEPT,
        ),
        (
            "for `'static`",
            "parameter x \"&'static T\" \"c::T\"".to_string(),
            "_0: non_null",
            "unit",
            KEPT,
        ),
        (
            "for `'static`, to change",
            OUT.replace("&mut", "&'static mut"),
            "_0: non_null",
            "unit",
            KEPT,
        ),
        (
            "for `'static`, in an `Option`",
            "parameter x \"&'static Option<T>\" \"c::T\"".to_string(),
            "_0: non_null",
            "unit",
            KEPT,
        ),
        (
            "for `'static`, to change an `Option`",
            "parameter x \"&'static mut Option<T>\" \"c::T\"".to_string(),
            "_0: non_null",
            "unit",
            KEPT,
        ),
        (
            "by the result, from a `&mut Option` with a name",
            "lifetime 'a\nparameter x \"&'a mut Option<u64>\"\nresult \"&'a u64\"".to_string(),
            "_0: non_null",
            "non_null",
            KEPT,
        ),
        (
            "by the result, from a `&mut Option` without a name",
            "parameter x \"&mut Option<u64>\"\nresult \"&u64\"".to_string(),
            "_0: non_null",
            "non_null",
            HELD,
        ),
        (
            "by the result",
            format!(
                "lifetime 'a\n{}result \"&'a [u8]\"",
                OUT.replace("&mut", "&'a mut")
            ),
            "_0: non_null",
            "t4",
            KEPT,
        ),
        (
            "by the result, without a name",
            format!("{OUT}result \"&[u8]\""),
            "_0: non_null",
            "t4",
            HELD,
        ),
    ] {
        let error = with_lent(&lines, mir, result).expect_err(name);
        assert!(error.contains(message), "{name}: {error}");
    }
}

/// What a `&` or `&mut` to an `Option` can lead to: shared borrows need a shallow read; `&mut` moves in and writes back.
#[test]
fn an_option_behind_a_reference() {
    let takes = |ty: &str, paths: &str| {
        with_lent(
            &format!("parameter x \"{ty}\" {paths}"),
            "_0: non_null",
            "unit",
        )
    };
    for (ty, paths, value) in [
        ("&Option<T>", "\"c::T\"", "T__ref_into_mir(it)"),
        (
            "&Option<Vec<u8>>",
            "\"alloc::vec::Vec\"",
            "rt::vec_ref_parts::<u8>(it)",
        ),
        ("&Option<bool>", "", "match (*a0)"),
    ] {
        let api = takes(ty, paths).unwrap_or_else(|error| panic!("{ty}: {error}"));
        assert!(api.contains(&format!("x: {ty})")), "{ty}: {api}");
        assert!(
            api.contains(value) && !api.contains("ptr::read"),
            "{ty}: {api}"
        );
    }
    for (ty, paths, value) in [
        ("&mut Option<bool>", "", "core::ptr::read(a0)"),
        ("&mut Option<T>", "\"c::T\"", "T__into_mir(it)"),
        (
            "&mut Option<Vec<u8>>",
            "\"alloc::vec::Vec\"",
            "rt::vec_parts::<u8>(it)",
        ),
        (
            "&mut Option<Holder<'_>>",
            "\"c::Holder\"",
            "ManuallyDrop::new(it)",
        ),
    ] {
        let api = takes(ty, paths).unwrap_or_else(|error| panic!("{ty}: {error}"));
        assert!(api.contains(&format!("x: {ty})")), "{ty}: {api}");
        assert!(
            api.contains(value)
                && api.contains("core::ptr::read(a0)")
                && api.contains("core::ptr::write(a0, "),
            "{ty}: {api}"
        );
    }
    let second = "of which MIR can't have a second one";
    for (ty, paths, message) in [
        ("&Option<Holder<'_>>", "\"c::Holder\"", second),
        (
            "&Option<&mut u8>",
            "",
            "no rule for a reference to `&mut u8`",
        ),
        (
            "&mut Option<&mut u8>",
            "",
            "no rule for a reference to `&mut u8`",
        ),
        ("&Option<&mut [u8]>", "", second),
        (
            "&Option<Vec<T>>",
            "\"alloc::vec::Vec\" \"c::T\"",
            "would convert every element",
        ),
        (
            "&mut Option<Vec<T>>",
            "\"alloc::vec::Vec\" \"c::T\"",
            "would convert every element",
        ),
        ("&'static Option<bool>", "", KEPT),
        ("&'static mut Option<bool>", "", KEPT),
    ] {
        let error = takes(ty, paths).expect_err(ty);
        assert!(error.contains(message), "{ty}: {error}");
    }
    let returned = with_lent(
        "lifetime 'a\nparameter x \"&'a mut Holder<'a>\" \"c::Holder\"\nresult \"&'a mut Option<bool>\"",
        "_0: non_null",
        "non_null",
    )
    .expect_err("returning `&mut Option<bool>`");
    assert!(
        returned.contains("which has to be a function's own parameter"),
        "{returned}"
    );
    let callback_mir = "fn c::f(_0: t1) -> unit { term t0 = unit term t1 = core::object::MutDyn<t0> return 0:unit }
        type core::object::MutDyn<t0> { variant(non_null, non_null) }";
    let callback = export(
        &function(
            "parameter f \"&mut (dyn FnMut(&mut Option<bool>) + Unconditional)\"\nresult \"()\"",
        ),
        callback_mir,
        "",
    )
    .expect_err("callback taking `&mut Option<bool>`");
    assert!(callback.contains("only by value"), "{callback}");
}

#[test]
fn nonzero_and_ranges() {
    let with = |ty: &str, paths: &str, mir: &str| {
        let own = function(&format!("parameter x \"{ty}\" {paths}\nresult \"u32\""));
        let mir = format!(
            "fn c::f(_0: {mir}) -> u32 {{ term t0 = u32 term t1 = impl \"core::num::nonzero::impl-Integer-for-u32\"
                 term t2 = core::num::nonzero::NonZero<t0, t1> term t3 = core::ops::range::Range<t0> term t4 = [t2; 2]
                 term t5 = core::option::Option<t3> return 0:u32 }}
             type core::option::Option<t0> {{ variant() variant(t0) }} {DIRECT}"
        );
        (own, mir)
    };
    for (ty, paths, mir, rust, value) in [
        (
            "NonZero<u32>",
            NON_ZERO,
            "t2",
            "core::num::NonZero<u32>",
            "a0.get()",
        ),
        (
            "&mut [NonZero<u32>; 2]",
            NON_ZERO,
            "non_null",
            "&mut [core::num::NonZero<u32>; 2]",
            "core::ptr::from_mut(a0)",
        ),
        (
            "Range<u32>",
            RANGE,
            "t3",
            "core::ops::Range<u32>",
            "f0: it.start",
        ),
        (
            "Option<Range<u32>>",
            RANGE,
            "t5",
            "Option<core::ops::Range<u32>>",
            "f0: it.start",
        ),
        (
            "&mut Option<Range<u32>>",
            RANGE,
            "non_null",
            "&mut Option<core::ops::Range<u32>>",
            "core::ptr::write(a0, ",
        ),
    ] {
        let (interface, mir) = with(ty, paths, mir);
        let api = export(&interface, &mir, "").unwrap_or_else(|error| panic!("{ty}: {error}"));
        let is_there = api.contains(&format!("x: {rust})")) && api.contains(value);
        assert!(is_there, "{ty}: {api}");
    }
    let leads = "no rule for what its reference leads to";
    for (ty, paths, mir, message) in [
        (
            "Range<String>",
            RANGE,
            "t3",
            "a `Range` has to be of numbers",
        ),
        (
            "Range<(u8, u8)>",
            RANGE,
            "t3",
            "a `Range` has to be of numbers",
        ),
        ("&Range<u32>", RANGE, "non_null", leads),
        ("&NonZero<u32>", NON_ZERO, "non_null", leads),
        (
            "Range<u64>",
            RANGE,
            "t3",
            "`core::ops::Range<u64>` in the source is",
        ),
        (
            "NonZero<u64>",
            NON_ZERO,
            "t2",
            "`core::num::NonZero<u64>` in the source is",
        ),
        (
            "NonZero<u32>",
            NON_ZERO,
            "u32",
            "`core::num::NonZero<u32>` in the source is u32",
        ),
        (
            "RangeInclusive<u32>",
            "\"core::ops::range::RangeInclusive\"",
            "t3",
            "isn't the name of a public type",
        ),
    ] {
        let (interface, mir) = with(ty, paths, mir);
        cannot_export(&interface, &mir, message);
    }
    // A pin with another layout.
    let (interface, mir) = with("NonZero<u32>", NON_ZERO, "t2");
    let wider = mir.replace("InnerU32 { variant(u32)", "InnerU32 { variant(u32, u32)");
    cannot_export(
        &interface,
        &wider,
        "`core::num::NonZero<u32>` in the source is",
    );
    let other = mir.replace("InnerU32 { variant(u32)", "InnerU32 { variant(i32)");
    cannot_export(
        &interface,
        &other,
        "its `NonZero` isn't the one that mir2rs knows",
    );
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
/// `rattle/cancellation` has a real one, and its README says why we don't translate them.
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

/// The interpreter can identify these on 64 bits. A single Rust translation has to work on 32 bits too.
#[test]
fn a_call_must_also_match_on_narrow_targets() {
    for (a, b) in [("usize", "u64"), ("i64", "isize")] {
        let mir = format!(
            "fn f(_0: {a}) -> unit {{ let _1: unit _1 = call g(_0) return _1 }}
                           fn g(_0: {b}) -> unit {{ return 0:unit }}"
        );
        let error = translated(&mir, "f").expect_err("target-dependent signature");
        assert!(
            error.contains("call of g") && error.contains(a) && error.contains(b),
            "{error}"
        );
    }
}

/// No function takes the array or the number here, so only the conversions say what their references lead to.
/// MIR has the same type for each reference, so only the path of its method tells one conversion from another.
#[test]
fn a_conversion_is_its_own_method() {
    let interface = function("parameter x \"T\" \"c::T\"\nresult \"u32\"")
        + "public_type c::T {\nderive \"Copy\"\nfield \"n\" \"u32\" private\n}
           public_impl c \"From<&u8>\" for \"T\" \"c::impl-From-Small-for-T::from\"
           public_impl c \"From<&u64>\" for \"T\" \"c::impl-From-Big-for-T::from\"\n";
    let one = |name: &str, number: u32| {
        format!(
            "fn \"c::impl-From-{name}-for-T::from\"(_0: non_null) -> t0 {{ term t0 = c::T let _1: t0 _1 = construct t0.0({number}:u32) return _1 }}\n"
        )
    };
    let mir = "fn c::f(_0: t0) -> u32 { term t0 = c::T return 0:u32 } type c::T { variant(u32) }\n";
    // The one that is there must never stand in for the other.
    cannot_export(
        &interface,
        &format!("{mir}{}", one("Big", 902)),
        "its method `c::impl-From-Small-for-T::from` isn't in the MIR",
    );
    let both = format!("{mir}{}{}", one("Small", 901), one("Big", 902));
    let files = export_all(&interface, &both, "").expect("both");
    let text = |name: &str| &files.iter().find(|it| it.0 == name).expect("a file").1;
    let (api, code) = (text("api.rs"), text("mir.rs"));
    for (from, number) in [("u8", "901"), ("u64", "902")] {
        let (_, own) = api
            .split_once(&format!("From<&{from}> for T"))
            .expect("its impl");
        let (_, call) = own.split_once("mir::").expect("its call");
        let (name, _) = call.split_once('(').expect("its method");
        let (_, body) = code.split_once(&format!("fn {name}(")).expect("the method");
        let (body, _) = body.split_once("\n}").expect("its end");
        assert!(body.contains(number), "{from}: {body}");
    }
}

/// The generated Rust fails to compile on 32 bits, whichever function has the construct.
#[test]
fn recorded_layout_requirements_block_32_bits() {
    let folder = tempfile::tempdir().expect("a folder");
    std::fs::write(
        folder.path().join("snek.toml"),
        "[rs]\nexports = [\"c::f\"]\n",
    )
    .expect("a file");
    let interface = function("parameter x \"u32\"\nresult \"u32\"");
    let guard = |flags: &[&str]| {
        let mut package = rattle_fixtures::package("c", &interface, IDENTITY).expect("a package");
        package.interface.needs_64bit = flags.iter().map(|it| it.to_string()).collect();
        let package = rattle_ir::pkg::UnverifiedPackage::for_testing(package);
        let library = rattle_lower::library::Library::for_testing(folder.path(), package, None);
        let files = mir2rs::files(&library.expect("a library"), mir2rs::Goal::Speed);
        let files = files.expect("Rust for 64 bits");
        files.map(|(_, text)| text).join("\n")
    };
    let recorded = "Rattle recorded 64-bit layout-sensitive code";
    assert!(!guard(&[]).contains(recorded));
    for what in [
        "c: usize::BITS",
        "c: size_of::<usize>",
        "core::num::impl-usize::to_le_bytes",
    ] {
        let text = guard(&[what]);
        let message = format!(
            "#[cfg(target_pointer_width = \"32\")]\ncompile_error!(\"{recorded}: {what}\");"
        );
        assert!(text.contains(&message), "{text}");
    }
}

#[test]
fn conversions_from_what_only_they_take() {
    let interface = function("parameter x \"T\" \"c::T\"\nresult \"u32\"")
        + "public_type c::T {\nderive \"Copy\"\nfield \"n\" \"u32\" private\n}
           public_impl c \"From<&[u8; 4]>\" for \"T\"\npublic_impl c \"TryFrom<&u32>\" for \"T\" \"c::impl-TryFrom-for-T::try_from\" error \"core::ops::range::Range<u32>\"\n";
    let mir = format!(
        "fn c::f(_0: t0) -> u32 {{ term t0 = c::T return 0:u32 }}
         fn \"c::impl-From-for-T::from\"(_0: non_null) -> t0 {{ term t0 = c::T let _1: t0 return _1 }}
         fn \"c::impl-TryFrom-for-T::try_from\"(_0: non_null) -> t3 {{
             term t0 = c::T term t1 = u32 term t2 = core::ops::range::Range<t1>
             term t3 = core::result::Result<t0, t2> let _1: t3 return _1 }}
         type c::T {{ variant(u32) }} type core::result::Result<t0, t1> {{ variant(t0) variant(t1) }} {DIRECT}"
    );
    let api = export(&interface, &mir, "").expect("two conversions");
    for part in [
        "From<&[u8; 4]> for T",
        "TryFrom<&u32> for T",
        "type Error = core::ops::Range<u32>;",
        "<[u8; 4]>(4, 1)",
        "<u32>(4, 4)",
    ] {
        assert!(api.contains(part), "{part}: {api}");
    }
    // The MIR error must agree with the declared associated type.
    let pairs = mir
        .replace("(_0: non_null) -> t3", "(_0: non_null) -> t4")
        .replace(
            "term t2 = core::ops::range::Range<t1>",
            "term t2 = [t1; 2] term t3 = core::ops::range::Range<t2>",
        )
        .replace(
            "term t3 = core::result::Result<t0, t2> let _1: t3",
            "term t4 = core::result::Result<t0, t3> let _1: t4",
        );
    cannot_export(&interface, &pairs, "its TryFrom::Error is wrong");
}

#[test]
fn targets_of_crates_reached_without_a_call() {
    let plain = function("parameter x \"u32\"\nresult \"u32\"");
    for mir in [
        "fn c::f(_0: u32) -> u32 { let _1: non_null _1 = static_pointer d::S return _0 } static d::S: u32 { initial 0:u32 }",
        "fn c::f(_0: u32) -> u32 { let _1: non_null _1 = thread_local_pointer d::S return _0 } thread_local d::S: u32 {}",
        "fn c::f(_0: u32) -> u32 { term t0 = d::T let _1: t0 return _0 } type d::T { variant(u32) }",
    ] {
        cannot_export(
            &format!("{plain}crate d x86_64-linux unknown-os\n"),
            mir,
            "unknown target `unknown-os`",
        );
        let files = export_all(&format!("{plain}crate d x86_64-linux\n"), mir, "").unwrap();
        assert!(
            files
                .iter()
                .any(|(_, text)| text.contains("Rattle proved `d` only for x86_64-linux"))
        );
    }
    cannot_export(
        &format!("{plain}crate c x86_64-other\n"),
        IDENTITY,
        "unknown target `x86_64-other`",
    );
    refuses(
        "switch _0 { 18446744073709551616 => {} otherwise => {} }",
        "doesn't fit in `usize`",
    );
}

// ---- What a view can't have

/// A `c::T` with a `Vec<u8>` and an `Option<u32>`, whose fields and lifetimes are these, and a method that lends one.
fn lends(method: &str, lifetimes: &str, fields: &str, own: &str) -> Result<String, String> {
    let interface = function(method)
        + &format!("public_type c::T {{\n{lifetimes}{DERIVED}{fields}\n}}\n")
        + "public_type c::TRef {\nderive \"Copy\"\nsend\nsync\nfield \"n\" \"u32\" public\n}\n";
    let mir = format!(
        "fn c::f(_0: non_null) -> non_null {{ return _0 }}
         type c::T {{ {BYTES} term t4 = u32 term t5 = core::option::Option<t4> term t6 = core::slice::MutSlice<t0> {own} }}
         type c::TRef {{ variant(u32) }} type core::option::Option<t0> {{ variant() variant(t0) }}
         type core::slice::MutSlice<t0> {{ variant(non_null, usize) }} {VEC}"
    );
    export(&interface, &mir, "")
}

const LENDS: &str = "on \"T\" \"c::T\"\nreceiver \"&self\" \"c::T\"\nresult \"&T\" \"c::T\"";
const LENT: &str = "field \"a\" \"Vec<u8>\" public\nfield \"b\" \"Option<u32>\" public";

#[test]
fn owned_and_borrowed_vector_receivers() {
    let mut package =
        rattle_ir::proof::package(std::path::Path::new("../rattle/boundary")).unwrap();
    // Give the real Message a view as well. Only the view can return a borrow
    // of itself: the owned receiver's MIR header dies at the end of the call.
    let identity = rattle_fixtures::package(
        "boundary",
        r#"public_fn boundary::impl-Message::same {
            on "Message" "boundary::values::Message"
            receiver "&self" "boundary::values::Message"
            result "&Message" "boundary::values::Message"
        }"#,
        "fn \"boundary::impl-Message::same\"(_0: non_null) -> non_null { return _0 }",
    )
    .unwrap();
    package
        .interface
        .functions
        .extend(identity.interface.functions);
    package.program.join(identity.program).unwrap();
    let exports = [
        "boundary::values::impl-Message::number",
        "boundary::impl-Message::same",
    ]
    .map(str::to_owned);
    let errors = rustc::errors(
        package,
        &exports,
        &[
            "fn own(m: Message) -> u64 { m.number() }".into(),
            "fn shared(m: std::sync::Arc<Message>) -> u64 { m.number() }".into(),
            "fn view(m: MessageRef<'_>) -> u64 { m.same().number() }".into(),
            "fn escape(m: &Message) { m.same(); }".into(),
        ],
    );
    assert_eq!(errors.len(), 1, "{errors:?}");
    let (line, error) = errors.first().unwrap();
    assert!(
        *line == 3 && error.contains("no method named `same`"),
        "{errors:?}"
    );
}

#[test]
fn views_that_rust_cannot_have() {
    let own = "variant(t3, t5)";
    let api = lends(LENDS, "", LENT, own).expect("a view");
    for part in [
        "pub fn f(self) -> TRef<'view> {",
        "pub fn a(self) -> &'view [u8] {",
        "pub fn b(self) -> Option<u32> {",
        "pub fn to_owned(self) -> T {",
        "#[repr(transparent)]\npub struct TRef<'view>(",
    ] {
        assert!(api.contains(part), "{part}: {api}");
    }
    // MIR would have Rust's own value only for the call, and the result could keep it.
    assert!(!api.contains("impl T {"), "{api}");
    // Another copy of a block needs a `Clone` that is as Rust's.
    let own_clone = format!("{LENT}\nimplements \"Clone\"");
    let api = lends(LENDS, "", &own_clone, own).expect("a view");
    assert!(!api.contains("to_owned"), "{api}");

    let named = LENDS.replace("&self", "&'a self").replace("&T", "&'a T");
    let named = format!("lifetime 'a\n{named}");
    let api = lends(&named, "", LENT, own).expect("the view has the lifetime");
    assert!(api.contains("pub fn f(self) -> TRef<'view> {"), "{api}");

    let takes = "parameter x \"&'a mut T\" \"c::T\"\nresult \"&'a mut T\" \"c::T\"";
    for (method, fields, own, message) in [
        (
            "parameter x \"&mut TRef\" \"c::TRef\"\nresult \"&mut T\" \"c::T\"",
            LENT,
            own,
            "no translation for `&mut T`, through which Rust would write to what MIR lays out in its own way",
        ),
        (takes, LENT, own, "could be kept after the call"),
        (
            LENDS,
            &LENT.replace("\"a\"", "\"f\""),
            own,
            "its field `f` and a method of the view are both called f",
        ),
        (
            LENDS,
            &LENT.replace("\"b\"", "\"to_owned\""),
            own,
            "a method of the view are both called to_owned",
        ),
        (
            LENDS,
            &LENT.replace("\"b\"", "\"try_to_owned\""),
            own,
            "a method of the view are both called try_to_owned",
        ),
        (
            LENDS,
            &format!("{LENT}\nfield \"c\" \"TRef\" public"),
            "term t7 = c::TRef variant(t3, t5, t7)",
            "is called TRef",
        ),
    ] {
        let error = lends(method, "", fields, own).expect_err(message);
        assert!(error.contains(message), "{message}: {error}");
    }
}

/// A view has a lifetime of its own, and a `&` to a `&mut` may not write.
#[test]
fn views_of_types_that_borrow() {
    let own = "lifetime \"'b\"\n";
    let method = |receiver: &str, result: &str| {
        format!(
            "on \"T<'b>\" \"c::T\"\non_lifetime 'b\nreceiver \"{receiver}\" \"c::T\"\nresult \"{result}\" \"c::T\""
        )
    };
    let shared = format!("{LENT}\nfield \"c\" \"&'b [u8]\" public");
    let bytes = "term t7 = core::slice::RefSlice<t0> variant(t3, t5, t7)";
    let more = "}\n type core::slice::RefSlice<t0> { variant(non_null, usize)";
    let with = |method: &str, lifetimes: &str, fields: &str, mir: &str| {
        lends(method, lifetimes, fields, &format!("{mir} {more}"))
    };
    let api = with(&method("&self", "&T<'b>"), own, &shared, bytes).expect("a view");
    for part in [
        "pub struct TRef<'view, 'b>(",
        "pub fn f(self) -> TRef<'view, 'b> {",
        "pub fn c(self) -> &'b [u8] {",
    ] {
        assert!(api.contains(part), "{part}: {api}");
    }
    let refused = |api: Result<String, String>, message: &str| {
        let error = api.expect_err(message);
        assert!(error.contains(message), "{message}: {error}");
    };
    refused(
        with(&method("&'b self", "&'b T<'b>"), own, &shared, bytes),
        "no view for its `&'b self`",
    );
    refused(
        with(
            &method("&self", "&T<'b>").replace("'b", "'view"),
            &own.replace("'b", "'view"),
            &shared.replace("'b", "'view"),
            bytes,
        ),
        "`'view` is the lifetime of its view",
    );
    refused(
        with(
            &method("&self", "&T<'b>"),
            own,
            &shared.replace("&'b", "&'b mut"),
            "variant(t3, t5, t6)",
        ),
        "a view can't have its `&'b mut [u8]`, through which a `&` could write",
    );
}

/// Rust has MIR's tag only if one integer is it on each target. The name of the enum's `repr`, if it has one.
#[test]
fn the_tag_of_an_enum() {
    let repr = |first: &str, second: &str, mir: &str| {
        let variant = |name: &str, ty: &str| match ty {
            "" => format!("variant \"{name}\" unit"),
            _ => format!("variant \"{name}\" tuple\nfield \"0\" \"{ty}\" private"),
        };
        let interface = function("parameter x \"E\" \"c::E\"\nresult \"u32\"")
            + "public_type c::E {\nderive \"Copy\"\nsend\nsync\nenum\n"
            + &format!("{}\n{}\n}}\n", variant("A", first), variant("B", second));
        let mir = format!(
            "fn c::f(_0: t0) -> u32 {{ term t0 = c::E return 0:u32 }} type c::E {{ {mir} }}"
        );
        let api = export(&interface, &mir, "").expect(mir.as_str());
        let end = api.find("pub enum E {").expect("an enum");
        let attributes = &api[..end];
        let start = attributes.rfind("#[repr(")?;
        let own = attributes[start + 7..].split(")]").next()?.to_string();
        assert!(api.contains("rt::check_layout::<E>("), "{api}");
        Some(own)
    };
    let of = |first, second, mir| repr(first, second, mir);
    assert_eq!(of("", "", "variant() variant()").as_deref(), Some("u8"));
    assert_eq!(
        of("u8", "u32", "variant(u8) variant(u32)").as_deref(),
        Some("u8")
    );
    assert_eq!(
        of("u32", "", "variant(u32) variant()").as_deref(),
        Some("u32")
    );
    assert_eq!(
        of("usize", "", "variant(usize) variant()").as_deref(),
        Some("usize")
    );
    // The tag of the first is larger where a `u64` has another alignment, and that of the second is in its `bool`.
    assert_eq!(of("u64", "", "variant(u64) variant()"), None);
    assert_eq!(of("bool", "", "variant(bool) variant()"), None);
    // So it is for what Rust lays out in its own way.
    assert_eq!(
        of(
            "(u8, u8)",
            "",
            "term t0 = u8 term t1 = generated_2<t0, t0> variant(t1) variant() } type generated_2<t0, t1> { variant(t0, t1)"
        ),
        None
    );
}

/// What a package's build script reads refuses a key that nothing knows, as `snek` does.
#[test]
fn a_manifest_with_a_key_of_another_name() {
    let source = std::path::Path::new("../rattle/slab");
    let text = std::fs::read_to_string(source.join("snek.toml")).expect("a manifest");
    for key in ["avx2_roots = []", "stand_ins = {}"] {
        let folder = tempfile::tempdir().expect("a folder");
        let mir = folder.path().join("mir");
        std::fs::create_dir(&mir).expect("a folder");
        // All of it, or the check that one proof wrote them refuses the crate first.
        for file in std::fs::read_dir(source.join("mir")).expect("the MIR") {
            let file = file.expect("a file");
            std::fs::copy(file.path(), mir.join(file.file_name())).expect("a file");
        }
        let text = text.replace("[rs]\n", &format!("[rs]\n{key}\n"));
        std::fs::write(folder.path().join("snek.toml"), text).expect("a manifest");
        let out = folder.path().join("out");
        let error = mir2rs::write(folder.path(), &out, mir2rs::Goal::Speed, None);
        let error = error.expect_err(key);
        assert!(error.contains("unknown field"), "{error}");
    }
}

/// Asks for `zeroed_box` and `zeroed_vec` of `c::S`, which a function takes, with these types beside it.
fn zeroed(types: &str, mir: &str) -> Result<String, String> {
    let interface = function("parameter x \"S\" \"c::S\"\nresult \"u32\"") + types;
    let mir = format!("fn c::f(_0: t0) -> u32 {{ term t0 = c::S return 0:u32 }} {mir}");
    export(&interface, &mir, "zeroed = [\"c::S\"]\n")
}

/// One field of the type in quotes, which is private.
fn zeroed_field(mir: &str) -> Result<String, String> {
    zeroed(
        "public_type c::S {\nderive \"Copy\"\nfield \"it\" \"u32\" private\n}\n",
        mir,
    )
}

#[test]
fn zeros_of_plain_data() {
    let nested = "public_type c::S {
            derive \"Copy\"
            field \"on\" \"bool\" private
            field \"at\" \"usize\" private
            field \"level\" \"f32\" private
            field \"pair\" \"u32\" private
            field \"grid\" \"u32\" private
        }
        public_type c::Cell {\nderive \"Copy\"\nfield \"n\" \"i128\" public\n}\n";
    let mir = "type c::S { term t0 = u32 term t1 = bool term t2 = \"generated_2\"<t0, t1> term t3 = c::Cell term t4 = [t3; 4] term t5 = [t4; 4]
            variant(bool, usize, f32, t2, t5) }
        type \"generated_2\"<t0, t1> { variant(t0, t1) } type c::Cell { variant(i128) }";
    let api = zeroed(nested, mir).expect("only numbers");
    for part in [
        "pub fn zeroed_box() -> std::boxed::Box<Self>",
        "pub fn zeroed_vec(len: usize) -> std::vec::Vec<Self>",
        "pub fn try_zeroed_box() -> std::result::Result<std::boxed::Box<Self>, std::collections::TryReserveError>",
        "pub fn try_zeroed_vec(len: usize) -> std::result::Result<std::vec::Vec<Self>, std::collections::TryReserveError>",
        "as it has no invariant",
    ] {
        assert!(api.contains(part), "{part}: {api}");
    }
    // Of a `Copy` struct, a derived `Drop` does nothing.
    let dropped = |path: &str| format!("derive \"Copy\"\ndrop \"{path}::impl-Drop::drop\"\n");
    let own = nested
        .replacen("derive \"Copy\"\n", &dropped("c::S"), 1)
        .replacen(
            "{\nderive \"Copy\"\n",
            &format!("{{\n{}", dropped("c::Cell")),
            1,
        );
    assert_eq!(own.matches("impl-Drop").count(), 2);
    let api = zeroed(&own, mir).expect("a derived `Drop`");
    assert!(api.contains("pub fn zeroed_box()"), "{api}");
    // Rust's own struct has them too, and nothing has them unasked.
    let open = "public_type c::S {\nderive \"Copy\"\nfield \"n\" \"u32\" public\nsend\nsync\n}\n";
    let api = zeroed(open, "type c::S { variant(u32) }").expect("a plain struct");
    assert!(api.contains("pub n: u32") && api.contains("pub fn zeroed_box()"));
    let interface = function("parameter x \"S\" \"c::S\"\nresult \"u32\"") + open;
    let mir = "fn c::f(_0: t0) -> u32 { term t0 = c::S return 0:u32 } type c::S { variant(u32) }";
    let api = export(&interface, mir, "").expect("a plain struct");
    assert!(!api.contains("zeroed"), "{api}");
}

#[test]
fn zeros_that_are_no_value() {
    #[track_caller]
    fn refused(result: Result<String, String>, why: &str) {
        let error = result.expect_err(why);
        assert!(
            error.contains("can't make c::S of zeros") && error.contains(why),
            "{why}: {error}"
        );
    }
    // What MIR says of a private field.
    for (mir, why) in [
        (
            "type c::S { term t0 = u32 term t1 = impl \"core::num::Z\" term t2 = core::num::nonzero::NonZero<t0, t1> variant(t2) }
             type core::num::nonzero::NonZero<t0, t1> { variant(t0) }",
            "`S.it` is a `NonZero`",
        ),
        ("type c::S { variant(non_null) }", "`S.it` is a pointer"),
        (
            "type c::S { variant(raw_pointer) }",
            "`S.it` is a pointer",
        ),
        (
            "type c::S { term t0 = u8 term t1 = core::slice::RefSlice<t0> variant(t1) }
             type core::slice::RefSlice<t0> { variant(non_null, usize) }",
            "`S.it` is a `core::slice::RefSlice<u8>`, which isn't a public type",
        ),
        (
            "type c::S { term t0 = u32 term t1 = core::cell::UnsafeCell<t0> variant(t1) }
             type core::cell::UnsafeCell<t0> { variant(t0) }",
            "`S.it` is a `core::cell::UnsafeCell<u32>`, which isn't a public type",
        ),
        (
            "type c::S { term t0 = u32 term t1 = core::option::Option<t0> variant(t1) }
             type core::option::Option<t0> { variant(t0) variant() }",
            "which isn't a public type",
        ),
        // A private type, whose invariants no package has.
        (
            "type c::S { term t0 = c::Hidden term t1 = [t0; 3] variant(t1) } type c::Hidden { variant(u32) }",
            "`S.it[_]` is a `c::Hidden`, which isn't a public type",
        ),
    ] {
        refused(zeroed_field(mir), why);
    }
    // What the interface says of the type itself, and of one inside it.
    let plain = "derive \"Copy\"\nfield \"n\" \"u32\" private";
    let outer = "public_type c::S {\nderive \"Copy\"\nfield \"it\" \"u32\" private\n}\n";
    for (lines, own, why) in [
        (
            format!("{plain}\nghost \"small\""),
            "variant(u32)",
            "is a `c::T`, whose invariant `small` zeros could break",
        ),
        (
            format!("{plain}\nowns"),
            "variant(u32)",
            "whose own `Owns` can be an invariant",
        ),
        (
            "field \"n\" \"u32\" private\ndrop \"c::impl-T::drop\"".into(),
            "variant(u32)",
            "is a `c::T`, which isn't `Copy`",
        ),
        (
            format!("{plain}\ndrop \"c::other::impl-T::drop\""),
            "variant(u32)",
            "is a `c::T`, which has a destructor of its own",
        ),
        (
            format!("lifetime \"'a\"\n{plain}"),
            "variant(u32)",
            "which borrows for `'a`",
        ),
        (
            "enum\nderive \"Copy\"\nvariant \"One\" unit\nvariant \"Two\" unit".into(),
            "variant() variant()",
            "is the enum `c::T`",
        ),
    ] {
        let types = format!("{outer}public_type c::T {{\n{lines}\n}}\n");
        let mir = format!("type c::S {{ term t0 = c::T variant(t0) }} type c::T {{ {own} }}");
        let error = zeroed(&types, &mir);
        refused(error.clone(), "`S.it` ");
        refused(error, why);
    }
}

/// A crate may have a name like those that the compiler gives its tuples, and its type the fields of one.
#[test]
fn zeros_of_what_only_looks_like_a_tuple() {
    let mir = "type c::S { term t0 = u32 term t1 = generated_codec::Wrapper<t0> variant(t1) }
               type generated_codec::Wrapper<t0> { variant(t0) }";
    let types = "public_type c::S {\nderive \"Copy\"\nfield \"it\" \"u32\" private\n}
        public_type generated_codec::Wrapper {\ngeneric \"T\"\nderive \"Copy\"\nfield \"n\" \"u32\" private\nghost \"positive\"\n}\n";
    let error = zeroed(types, mir).expect_err("an invariant");
    assert!(error.contains("whose invariant `positive`"), "{error}");
    let error = zeroed_field(mir).expect_err("a type that no interface has");
    assert!(error.contains("which isn't a public type"), "{error}");
}

/// What the compiler knows of a number stops zeros, also if no source line says so.
#[test]
fn zeros_out_of_a_valid_range() {
    let types = "public_type c::S {\nderive \"Copy\"\nfield \"it\" \"u32\" private\n}
        public_type c::T {\nderive \"Copy\"\nfield \"n\" \"u32\" private\n}\n";
    let nested = |valid: &str| {
        let mir = format!(
            "type c::S {{ term t0 = c::T term t1 = [t0; 2] variant(t1) }} type c::T {{ variant(u32) {valid} }}"
        );
        zeroed(types, &mir)
    };
    nested("valid 0 9").expect("zero is one of them");
    let error = nested("valid 1 4294967295").expect_err("zero isn't");
    let why = "`S.it[_]` is a `c::T`, whose number is from 1 to 4294967295";
    assert!(error.contains(why), "{error}");
    let own = "public_type c::S {\nderive \"Copy\"\nfield \"n\" \"u32\" private\n}\n";
    let error = zeroed(own, "type c::S { variant(u32) valid 1 4294967295 }").expect_err("nor here");
    assert!(error.contains("`S` is a `c::S`, whose number"), "{error}");
}

/// A type with parameters is here with what they are in MIR, and its fields' sources only have the names.
#[test]
fn zeros_of_an_instance() {
    let types = "public_type c::S {\nderive \"Copy\"\nfield \"it\" \"u32\" private\n}
        public_type c::Many {\ngeneric \"T\"\nderive \"Copy\"\nfield \"all\" \"u32\" private\n}\n";
    let mir = |of: &str| {
        format!(
            "type c::S {{ term t0 = {of} term t1 = c::Many<t0> variant(t1) }}
             type c::Many<t0> {{ term t1 = [t0; 512] variant(t1) }}"
        )
    };
    zeroed(types, &mir("f32")).expect("512 numbers");
    let error = zeroed(types, &mir("non_null")).expect_err("512 addresses");
    assert!(error.contains("`S.it.all[_]` is a pointer"), "{error}");
}

#[test]
fn a_manifest_that_asks_for_zeros_of_what_is_not_there() {
    let interface = function("parameter x \"S\" \"c::S\"\nresult \"u32\"")
        + "public_type c::S {\nderive \"Copy\"\nfield \"n\" \"u32\" private\n}
           public_type c::Unused {\nderive \"Copy\"\nfield \"n\" \"u32\" private\n}\n";
    let mir = "fn c::f(_0: t0) -> u32 { term t0 = c::S return 0:u32 } type c::S { variant(u32) }
               type c::Unused { variant(u32) }";
    for (list, why) in [
        ("\"c::S\", \"c::S\"", "`zeroed` lists it twice"),
        (
            "\"c::Unused\"",
            "can't make c::Unused of zeros: no export has",
        ),
        ("\"c::Typo\"", "can't make c::Typo of zeros: no export has"),
        ("\"S\"", "can't make S of zeros: no export has"),
    ] {
        let error = export(&interface, mir, &format!("zeroed = [{list}]\n")).expect_err(why);
        assert!(error.contains(why), "{error}");
    }
    // An export of that name would be the same method.
    let interface = interface
        .replace("c::f ", "c::impl-S::zeroed_box ")
        .replace(
            "parameter x \"S\" \"c::S\"",
            "on \"S\" \"c::S\"\nparameter x \"S\" \"c::S\"",
        );
    let mir = mir.replace("c::f(", "\"c::impl-S::zeroed_box\"(");
    let folder = tempfile::tempdir().expect("a folder");
    let manifest = "[rs]\nexports = [\"c::impl-S::zeroed_box\"]\nzeroed = [\"c::S\"]\n";
    for name in [
        "zeroed_box",
        "zeroed_vec",
        "try_zeroed_box",
        "try_zeroed_vec",
    ] {
        let rename = |text: &str| text.replace("zeroed_box", name);
        std::fs::write(folder.path().join("snek.toml"), rename(manifest)).expect("a file");
        let package =
            rattle_fixtures::package("c", &rename(&interface), &rename(&mir)).expect("a package");
        let library = rattle_lower::library::Library::for_testing(
            folder.path(),
            rattle_ir::pkg::UnverifiedPackage::for_testing(package),
            None,
        );
        let error = mir2rs::files(&library.expect("a library"), mir2rs::Goal::Speed)
            .expect_err("two methods of one name");
        assert!(error.contains(&format!("a `{name}` of its own")), "{error}");
    }
}

#[test]
fn no_boundary_alloc_allows_the_views_fixture() {
    let source = std::path::Path::new("../rattle/views");
    let package = rattle_ir::proof::load(source).expect("views MIR");
    let text = std::fs::read_to_string(source.join("snek.toml")).unwrap();
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(
        folder.path().join("snek.toml"),
        text.replace("[rs]\n", &format!("[rs]\n{STRICT}")),
    )
    .unwrap();
    let library = rattle_lower::library::Library::for_testing(
        folder.path(),
        rattle_ir::pkg::UnverifiedPackage::for_testing(package.into_package()),
        None,
    )
    .unwrap();
    let files =
        mir2rs::files(&library, mir2rs::Goal::Speed).expect("Entry only crosses by reference");
    let (_, api) = files.iter().find(|(name, _)| *name == "api.rs").unwrap();
    assert!(api.contains("pub struct EntryRef"));
    assert!(!api.contains("Entry__into_mir") && !api.contains("Entry__from_mir"));
}

#[test]
fn owned_receiver_names_the_vector_that_would_need_a_copy() {
    // Without Store::entry there is no view. Entry.bytes and Entry.tiles can
    // lend their blocks, but Item contains a String with a different layout.
    let package = rattle_ir::proof::package(std::path::Path::new("../rattle/views")).unwrap();
    let error = rustc::generate(package, &["views::impl-Entry::number".into()])
        .expect_err("a Vec<Item> cannot lend its block to MIR");
    for detail in [
        "views::impl-Entry::number",
        "Entry.items",
        "Vec<views::Item>",
        "would convert every element",
    ] {
        assert!(error.contains(detail), "missing {detail}: {error}");
    }
}

#[test]
fn no_boundary_alloc_checks_callback_arguments() {
    let interface = function("parameter visit \"&mut (dyn FnMut(Vec<String>) + Unconditional)\"");
    let mir = format!(
        "fn c::f(_0: t5) -> unit {{ {STRINGS} term t4 = unit term t5 = core::object::MutDyn<t4>
             term t6 = generated_1<t3>
             let _1: t3 let _2: t6 let _3: non_null let _4: non_null let _5: unit
             _2 = construct t6.0(_1) _3 = extract _0.0.0 _4 = extract _0.0.1
             _5 = call method table(_4).2.{FN_MUT}.0(_3, _2) return 0:unit }}
         type core::object::MutDyn<t0> {{ variant(non_null, non_null) }}
         type generated_1<t0> {{ variant(t0) }} type std::string::String {{ {BYTES} variant(t3) }} {VEC}"
    );
    refuses_copy(
        &interface,
        &mir,
        &[
            "c::f",
            "parameter `visit`",
            "callback argument 0",
            "vec_outgoing",
        ],
    );
}
