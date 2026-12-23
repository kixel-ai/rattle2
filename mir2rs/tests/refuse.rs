//! That each construct with no translation is refused, by name.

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
        let error = mir2rs::translate(&mir, &["f".to_string()]).expect_err(body);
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
    let error = mir2rs::translate(mir, &["f".to_string()]).expect_err("it has no end");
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
        mir2rs::translate(&mir, &["f".to_string()])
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
) -> Result<[(&'static str, String); 5], String> {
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
    cannot_export(
        &function("parameter \"Vec<u8>\" \"alloc::vec::Vec\"\nresult \"u32\""),
        &mir("u32"),
        "`Vec<u8>` in the source is u32 in its MIR",
    );
    cannot_export(
        &takes("Vec<u64>"),
        &mir("u32"),
        "the only `Vec` that crosses is `Vec<u8>`",
    );
    cannot_export(
        &takes("Box<u8>"),
        &mir("non_null"),
        "it has generic arguments",
    );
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

    // What calls a closure is in the module `mir`, which has no name for these.
    for callback in [
        "&mut (dyn FnMut(&T) + Unconditional)",
        "&mut (dyn FnMut(Option<&Self>) + Unconditional)",
        "&(dyn Fn() -> &T + Unconditional)",
        "&mut (dyn FnMut(T) + Unconditional)",
        "&mut (dyn FnMut(&[T]) + Unconditional)",
        "&(dyn Fn() -> Result<u8, T> + Unconditional)",
        "&mut (dyn FnMut(Vec<u8>) + Unconditional)",
    ] {
        cannot_export(
            &with(callback),
            dynamic,
            "no rule for a type of the crate or a `Vec` in a callback",
        );
    }
}

/// What Rattle's compiler found of types in `rattle/boundary`, so that each of these is refused for what it really is.
#[test]
fn real_types_that_safe_rust_cannot_have() {
    let interface = include_str!("../../rattle/boundary/mir/interface.txt");
    let vec = VEC;
    let refused = |module: &str, name: &str, mir: &str, message: &str| {
        let start = interface.find(&format!("public_type boundary::{module}::{name} {{"));
        let ty = &interface[start.expect("the type")..];
        let ty = &ty[..ty.find("\n}").expect("its end")];
        let text = function(&format!(
            "parameter \"{name}\" \"c::{name}\"\nresult \"u32\""
        )) + &ty.replace(&format!("boundary::{module}"), "c")
            + "\n}\n";
        let mir = format!(
            "fn c::f(_0: t0) -> u32 {{ term t0 = c::{name} return 0:u32 }} type c::{name} {{ {mir} }} {vec}"
        );
        cannot_export(&text, &mir, message);
    };
    refused("owned", "Ticket", "variant(u32)", "it is linear");
    let small = "its variant `Below` has the invariant `below`";
    refused("crossing", "Small", "variant(u32) variant()", small);
    let loud = "term t0 = u8 term t1 = alloc::alloc::Global \
                term t2 = impl \"alloc::alloc::impl-Allocator-for-Global\" \
                term t3 = alloc::vec::Vec<t0, t1, t2> variant() variant(t3)";
    let own_drop = "it has a destructor of its own";
    refused("crossing", "Loud", loud, own_drop);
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
        let interface = function("parameter \"E\" \"c::E\"\nresult \"u32\"")
            + &format!("public_type c::E {{\n{lines}\n}}\n")
            + "public_type c::T {\nderive \"Copy\"\nfield \"n\" \"u32\" private\n}\n";
        let mir = format!(
            "fn c::f(_0: t0) -> u32 {{ term t0 = c::E return 0:u32 }}
             type c::E {{ term t0 = u8 term t1 = c::T term t2 = core::slice::RefSlice<t0> {variants} }}
             type c::T {{ variant(u32) }}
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
        (
            "Vec<u32>",
            "u32",
            "the only `Vec` that crosses is `Vec<u8>`",
        ),
        ("Box<T>", "non_null", "it has generic arguments"),
        ("(u8, u8)", "u32", "it has a tuple"),
        ("[u8; 4]", "u32", "no safe Rust type for `[u8; 4]`"),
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
        let interface = function(&format!("parameter \"{ty}\" {path}\nresult {result}"))
            + "public_type c::R {\nlifetime \"'a\"\nderive \"Copy\"\n}\n"
            + "public_type c::T {\nderive \"Copy\"\n}\n";
        let mir = format!(
            "fn c::f(_0: non_null) -> {more} {{ {BYTES} term t4 = c::R term t5 = c::T let _1: {more} return _1 }}
             type c::R {{ variant(u32) }} type c::T {{ variant(u32) }} {VEC}"
        );
        export(&interface, &mir, "")
    };
    let api = vec("&mut Vec<u8>", "\"T\" \"c::T\"", "t5").expect("nothing keeps it");
    assert!(api.contains("a0: &mut Vec<u8>"), "{api}");
    let kept = "its result could keep a `Vec`";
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
            "\"&mut Vec<u8>\"",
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
    let optional = function("parameter \"Option<&mut Vec<u8>>\" \"alloc::vec::Vec\"");
    let mir = "fn c::f(_0: t1) -> unit { term t0 = non_null term t1 = core::option::Option<t0> return 0:unit }
        type core::option::Option<t0> { variant() variant(t0) }";
    cannot_export(&optional, mir, "has to be a function's own parameter");
    let callback = function("parameter \"&mut (dyn FnMut(&mut Vec<u8>) + Unconditional)\"");
    let mir = "fn c::f(_0: t1) -> unit { term t0 = unit term t1 = core::object::MutDyn<t0> return 0:unit }
        type core::object::MutDyn<t0> { variant(non_null, non_null) }";
    cannot_export(&callback, mir, "or a `Vec` in a callback");

    // Another allocator could have made the block.
    let other = function("parameter \"Vec<u8>\" \"alloc::vec::Vec\"");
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

    // A `Vec` of another crate, of which `mirtext` gives no path.
    let mir = "fn c::f(_0: non_null) -> unit { return 0:unit }";
    let message = "its `Vec` isn't the library's";
    cannot_export(&function("parameter \"&mut Vec<u8>\""), mir, message);

    // An enum, by reference and in a slice.
    let on_enum = |ty: &str, lines: &str, mir: &str| {
        let ty = format!("parameter \"{ty}\" \"c::E\"\nresult \"u32\"");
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
    for (ty, lines, mir, message) in [
        ("&'a E", copy, "non_null", "could be kept after the call"),
        (
            "&mut E",
            copy,
            "non_null",
            "has to lead to a `Copy` enum, be a `&`",
        ),
        ("&E", owned, "non_null", "has to lead to a `Copy` enum"),
        (
            "&[E]",
            copy,
            "t1",
            "a slice of the enum `E` would need a copy",
        ),
    ] {
        let error = on_enum(ty, lines, mir).expect_err(ty);
        assert!(error.contains(message), "{ty}: {error}");
    }
}

#[test]
fn slices_of_types_of_the_crate() {
    let takes = function("parameter \"&mut [T]\" \"c::T\"\nresult \"u32\"");
    let mir =
        "fn c::f(_0: t1) -> u32 { term t0 = c::T term t1 = core::slice::MutSlice<t0> return 0:u32 }
        fn c::drop(_0: non_null) -> unit { return 0:unit }
        type c::T { variant(u32) } type core::slice::MutSlice<t0> { variant(non_null, usize) }";
    let with = |lines: &str| format!("{takes}public_type c::T {{\n{lines}\n}}\n");
    let api = export(&with("derive \"Copy\""), mir, "").expect("a slice of `Copy` structs");
    assert!(
        api.contains("a0: &mut [T]") && api.contains("#[repr(transparent)]\npub struct T("),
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
    cannot_export(&takes, mir, "`T` in the source is c::T in its MIR");
    let nested = function("parameter \"&[&[u8]]\"\nresult \"u32\"");
    cannot_export(
        &nested,
        mir,
        "a slice's elements have to be numbers, `bool` or a `Copy` struct",
    );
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
