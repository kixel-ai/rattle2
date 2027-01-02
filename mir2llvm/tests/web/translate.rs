//! What a module for wasm32 has in its text, and what is refused for it by name. `tests/web.rs` runs the modules.

use super::kit;
use mir2llvm::web::{self, Source};
use mir2llvm::{Binding, NativeOptions, NativeTarget, Options, Request, Wasm32Options};
use rattle_ir::parse::parse;
use std::collections::BTreeMap;

fn options() -> Wasm32Options {
    Wasm32Options::default()
}

/// A function with a few locals, for wasm32.
fn translate(statement: &str) -> Result<String, String> {
    let mir = format!(
        "fn t::f(_0: usize, _1: non_null) -> usize {{ let _2: u32 let _3: bool let _4: f32 let _5: f64 let _6: u64 let _7: isize
         let _8: u128 let _9: i32 let _10: unit {statement} return _0 }}"
    );
    of(&mir, options())
}

/// What has 64 bits, to compare with.
fn native() -> Options {
    NativeOptions::new(NativeTarget::LinuxX64).into()
}

#[test]
fn repr_valid_is_guarded_only_on_wasm32() {
    let mir =
        "fn t::f(_0: usize) -> t0 { term t0 = t::N let _1: t0 _1 = construct t0.0(_0) return _1 }
               type t::N { variant(usize) valid 1 4294967295 }";
    let wasm = of(mir, options()).expect("wasm32 repr.valid");
    assert!(wasm.contains("icmp ne i32"), "{wasm}");
    assert!(wasm.contains("label %trap"), "{wasm}");
    let x64 = of(mir, native()).expect("x86 repr.valid");
    assert!(!x64.contains("icmp ne i64"), "{x64}");
}

#[test]
fn repr_valid_guards_transmute_and_store() {
    let mir = "fn t::f(_0: u32, _1: non_null) -> t0 {
        term t0 = t::T
        let _2: t0 _2 = intrinsic transmute<u32, t0>(_0)
        store *(_1: t0) = _2
        return _2
    }
    type t::T { variant(u32) valid 1 4294967295 }";
    let text = of(mir, options()).expect("wasm32 repr.valid transmute/store");
    assert_eq!(text.matches("icmp ne i32").count(), 2, "{text}");
    assert!(text.contains("label %trap"), "{text}");
}

#[test]
fn repr_valid_static_aggregate_is_refused() {
    let mir = "fn t::f() -> non_null {
        let _0: non_null _0 = static_pointer t::S
        return _0
    }
    static t::S: t0 { term t0 = t::T initial construct t0.0(0:u32) }
    type t::T { variant(u32) valid 1 4294967295 }";
    let error = of(mir, options()).expect_err("invalid repr.valid static");
    assert!(error.contains("static 0 outside repr.valid"), "{error}");
}

#[test]
fn repr_valid_nested_construct_and_projected_store_are_checked() {
    let nested = "fn t::f(_0: u32) -> t1 {
        term t0 = t::N term t1 = t::Outer
        let _1: t0 let _2: t1
        _1 = construct t0.0(_0)
        _2 = construct t1.0(_1)
        return _2
    }
    type t::N { variant(u32) valid 1 4294967295 }
    type t::Outer { term t0 = t::N variant(t0) }";
    let text = of(nested, options()).expect("nested construct");
    assert_eq!(text.matches("icmp ne i32").count(), 1, "{text}");

    let store = "fn t::f(_0: u32, _1: non_null) -> t1 {
        term t0 = t::N term t1 = t::Outer
        let _2: t0 let _3: t1
        _2 = construct t0.0(_0)
        _3 = load *(_1: t1)
        store *(_1: t1).0.0 = _2
        return _3
    }
    type t::N { variant(u32) valid 1 4294967295 }
    type t::Outer { term t0 = t::N variant(t0) }";
    let text = of(store, options()).expect("projected store");
    assert_eq!(text.matches("icmp ne i32").count(), 2, "{text}");
}

#[test]
fn repr_valid_transmute_refuses_enums_and_checks_memory_values() {
    let enum_mir = "fn t::f(_0: u32) -> t0 {
        term t0 = t::E
        let _1: t0 _1 = intrinsic transmute<u32, t0>(_0) return _1
    }
    type t::N { variant(u32) valid 1 4294967295 }
    type t::E { term t0 = t::N variant(t0) variant() }";
    let error = of(enum_mir, options()).expect_err("enum transmute");
    assert!(
        error.contains("unsupported wasm32 repr.valid transmute into enum"),
        "{error}"
    );

    let option = "fn t::f(_0: usize) -> t3 {
        term t0 = usize
        term t1 = impl \"core::num::nonzero::impl-Integer-for-usize\"
        term t2 = core::num::nonzero::NonZero<t0, t1>
        term t3 = core::option::Option<t2>
        let _1: t3 _1 = intrinsic transmute<usize, t3>(_0) return _1
    }
    type core::num::nonzero::NonZero<t0, t1> { term t2 = part t1.1 variant(t2) }
    type core::num::nonzero::InnerUsize { variant(usize) valid 1 18446744073709551615 }
    impl \"core::num::nonzero::impl-Integer-for-usize\" { trait core::num::nonzero::Integer
        term t0 = usize term t1 = core::num::nonzero::InnerUsize part t0 part t1 }
    type core::option::Option<t0> { variant() variant(t0) }";
    of(option, options()).expect("full niche Option transmute");
    let bounded = option.replace(
        "valid 1 18446744073709551615",
        "valid 2 18446744073709551615",
    );
    let error = of(&bounded, options()).expect_err("bounded Option transmute");
    assert!(
        error.contains("unsupported wasm32 repr.valid transmute into enum"),
        "{error}"
    );

    for source in ["raw_pointer", "f32"] {
        let mir = format!(
            "fn t::f(_0: {source}) -> t0 {{ term t0 = t::N let _1: t0 _1 = intrinsic transmute<{source}, t0>(_0) return _1 }}\n             type t::N {{ variant(u32) valid 1 4294967295 }}"
        );
        let text = of(&mir, options()).expect("memory transmute");
        assert!(text.contains("load i32"), "{source}: {text}");
    }

    let maybe_uninit = "fn t::f(_0: t2) -> t1 {
        term t0 = t::N term t1 = core::mem::maybe_uninit::MaybeUninit<t0> term t2 = [u8; 4]
        let _1: t1 _1 = intrinsic transmute<t2, t1>(_0) return _1
    }
    type t::N { variant(u32) valid 1 4294967295 }
    type core::mem::maybe_uninit::MaybeUninit<t0> { term t1 = maybe_uninit t0 variant(t1) }";
    let text = of(maybe_uninit, options()).expect("MaybeUninit transmute");
    assert!(!text.contains("icmp ne i32"), "{text}");
}

#[test]
fn repr_valid_rejects_padding_and_non_integer_fields() {
    let padded = "fn t::f(_0: u8, _1: u32) -> t0 {
        term t0 = t::P let _2: t0 _2 = construct t0.0(_0, _1) return _2
    }
    type t::P { variant(u8, u32) valid 1 18446744073709551615 }";
    let error = of(padded, options()).expect_err("padded repr.valid");
    assert!(
        error.contains("expected integers without padding"),
        "{error}"
    );

    let pointer = "fn t::f(_0: raw_pointer) -> t0 {
        term t0 = t::P let _1: t0 _1 = construct t0.0(_0) return _1
    }
    type t::P { variant(raw_pointer) valid 1 4294967295 }";
    let error = of(pointer, options()).expect_err("pointer repr.valid");
    assert!(
        error.contains("expected integers without padding"),
        "{error}"
    );
}

fn of(mir: &str, options: impl Into<Options>) -> Result<String, String> {
    let request = Request {
        exports: &["t::f".to_string()],
        ..Request::default()
    };
    kit::translate(mir, &request, options)
}

#[track_caller]
fn refuses(statement: &str, message: &str) {
    let error = translate(statement).expect_err(statement);
    assert!(error.contains(message), "{statement}: {error}");
}

#[test]
fn a_word_and_a_pointer_have_32_bits() {
    let text = translate("_0 = add.wrapping usize _0, 4294967295:usize _0 = size_of non_null")
        .expect("words");
    assert!(text.contains("target triple = \"wasm32-unknown-unknown\""));
    assert!(text.contains("add i32 "), "{text}");
    // As a static or a type has them, too.
    let mir =
        "fn t::f(_0: usize) -> usize { term t0 = A::P let _1: usize _1 = size_of t0 return _1 }
               type A::P { variant(u8, non_null, usize, u64) }";
    let text = of(mir, options()).expect("a struct");
    assert!(text.contains("24"), "{text}");
}

/// What Rattle proves of a strict operator, it proves for 64 bits. So each is tested, and LLVM gets no word of it.
#[test]
fn each_strict_operator_is_checked() {
    for (statement, test) in [
        (
            "_0 = add.strict usize _0, _0",
            "llvm.uadd.with.overflow.i32",
        ),
        (
            "_0 = sub.strict usize _0, _0",
            "llvm.usub.with.overflow.i32",
        ),
        (
            "_0 = mul.strict usize _0, _0",
            "llvm.umul.with.overflow.i32",
        ),
        (
            "_7 = add.strict isize _7, _7",
            "llvm.sadd.with.overflow.i32",
        ),
        ("_2 = add.strict u32 _2, _2", "llvm.uadd.with.overflow.i32"),
        ("_6 = mul.strict u64 _6, _6", "llvm.umul.with.overflow.i64"),
        ("_0 = div.strict usize _0, _0", "icmp ne i32 "),
        ("_7 = rem.strict isize _7, _7", ", -2147483648"),
        ("_0 = shl.strict usize _0, _2", "icmp ule i32 "),
        ("_6 = shr.strict u64 _6, _2", ", 63"),
        // An amount of more bits than the number has keeps them for the test.
        ("_0 = shl.strict usize _0, _6", "icmp ule i64 "),
        ("_0 = cast u64 -> usize _6", "icmp "),
        ("_2 = truncating_cast f64 -> u32 _5", "fcmp oge double "),
        ("_2 = intrinsic funnel_shl(_2, _2, _0)", ", 31"),
    ] {
        let text = translate(statement).expect(statement);
        assert!(text.contains(test), "{statement}: {text}");
        assert!(text.contains("label %trap\n"), "{statement}: {text}");
        assert!(
            text.contains("trap:\n  call void @llvm.trap()\n  unreachable\n"),
            "{statement}: {text}"
        );
        let body = text.split("declare").next().expect("the functions");
        for it in [
            " nsw ",
            " nuw ",
            " nneg ",
            " exact ",
            "inbounds",
            "llvm.assume",
            " range(",
            "!range",
            "mir2llvm_holds",
        ] {
            assert!(!body.contains(it), "{statement} has {it}: {text}");
        }
    }
    // A wrapping one has nothing to test.
    let text = translate("_0 = add.wrapping usize _0, _0").expect("wraps");
    assert!(!text.contains("label %trap"), "{text}");
}

/// The helpers are linked as an object of their own, from which a module takes only what it calls.
#[test]
fn a_wide_helper_stays_only_where_it_is_called() {
    let options = Wasm32Options {
        is_small: true,
        ..options()
    };
    let module = mir2llvm::wide(options).expect("the helpers");
    assert!(!module.needs_wide);
    let text = module.text;
    let shown: Vec<_> = text
        .lines()
        .filter(|it| it.starts_with("define ") && !it.starts_with("define internal fastcc "))
        .collect();
    assert_eq!(shown.len(), 15, "{shown:?}");
    assert!(text.contains("\"no-builtins\""));
    assert!(text.contains("define hidden i128 @__muloti4(i128 %a0, i128 %a1, ptr %a2)"));
    for it in shown {
        assert!(it.starts_with("define hidden "), "{it}");
        assert!(it.contains(") #0 "), "{it}");
    }
    assert!(
        text.contains("define hidden i128 @__udivti3(i128 %a0, i128 %a1)"),
        "{text}"
    );
    for it in ["@llvm.used", "linkonce_odr", "comdat"] {
        assert!(!text.contains(it), "{it}: {text}");
    }
}

/// Many callers would each have a copy of what always goes inline, which made `moq_route` larger by half.
#[test]
fn the_smallest_module_may_refuse_to_inline() {
    let mir = "fn t::f(_0: u32) -> u32 { let _1: u32 _1 = call t::g(_0) return _1 }
               fn t::g(_0: u32) -> u32 { hint inline_always return _0 }";
    let mut options = options();
    let fast = of(mir, options).expect("the fastest");
    assert!(fast.contains(" alwaysinline"), "{fast}");
    options.is_small = true;
    let small = of(mir, options).expect("the smallest");
    assert!(
        small.contains(" inlinehint") && !small.contains(" alwaysinline"),
        "{small}"
    );
    assert!(small.contains(" minsize optsize"), "{small}");
}

#[test]
fn a_constant_has_to_fit() {
    for (statement, constant) in [
        (
            "_0 = add.wrapping usize _0, 4294967296:usize",
            "the constant 4294967296 doesn't fit in the 32 bits of wasm32's usize",
        ),
        (
            "_0 = 18446744073709551615:usize",
            "the constant 18446744073709551615 doesn't fit in the 32 bits of wasm32's usize",
        ),
        (
            "_7 = 2147483648:isize",
            "the constant 2147483648 doesn't fit in the 32 bits of wasm32's isize",
        ),
        // Rattle's premise of 64 bits also comes with a negative one that would fit.
        (
            "_7 = 18446744073709551615:isize",
            "constant that 32 bits don't hold",
        ),
        (
            "_7 = 18446744071562067967:isize",
            "the constant -2147483649 doesn't fit in the 32 bits of wasm32's isize",
        ),
    ] {
        // Either says so: the whole function needs 64 bits, or this constant does.
        let error = translate(statement).expect_err(statement);
        assert!(
            error.contains(constant) || error.contains("constant that 32 bits don't hold"),
            "{statement}: {error}"
        );
    }
    for statement in [
        "_0 = 4294967295:usize",
        "_7 = 2147483647:isize",
        "_6 = 18446744073709551615:u64",
    ] {
        translate(statement).expect(statement);
    }
    let of_static = |number: &str| {
        let mir = format!(
            "fn t::f() -> non_null {{ let _0: non_null _0 = static_pointer t::S return _0 }}
             static t::S: usize {{ initial {number}:usize }}"
        );
        of(&mir, options())
    };
    of_static("4294967295").expect("it fits");
    let error = of_static("4294967296").expect_err("a static that doesn't fit");
    assert!(
        error.contains("4294967296 doesn't fit in the 32 bits"),
        "{error}"
    );
}

/// Rattle counts such an offset by the layouts of 64 bits. Here 16 would be the third slice, and not the second one.
#[test]
fn an_offset_into_a_static_is_refused() {
    let into = |offset: u64, options: Options| {
        let mir = format!(
            "fn t::f() -> non_null {{ let _0: non_null _0 = static_pointer t::KEPT return _0 }}
             static t::KEPT: non_null {{ initial static t::NAMES {offset} }}
             static t::NAMES: t2 {{ term t0 = u8 term t1 = core::slice::RefSlice<t0> term t2 = [t1; 3]
                 initial repeat t2 3(construct t1.0(static t::BYTES 0, 1:usize)) }}
             static t::BYTES: t1 {{ term t0 = u8 term t1 = [t0; 2] initial construct t1.0(1:u8, 2:u8) }}
             type core::slice::RefSlice<t0> {{ variant(non_null, usize) }}"
        );
        of(&mir, options)
    };
    into(0, options().into()).expect("its start");
    into(16, native()).expect("64 bits have it");
    let error = into(16, options().into()).expect_err("an offset");
    assert!(
        error.contains("no translation on wasm32 for an address 16 bytes into the static t::NAMES"),
        "{error}"
    );
}

/// An arm that 32 bits never get to is refused like any other such constant, and not left out.
#[test]
fn what_a_switch_looks_for_has_to_fit() {
    let switch = |ty: &str, key: &str| {
        let mir = format!(
            "fn t::f(_0: {ty}) -> u32 {{ switch _0 {{ 1, {key} => {{ return 1:u32 }} otherwise => {{ return 2:u32 }} }} }}"
        );
        of(&mir, options())
    };
    let error = switch("usize", "4294967296").expect_err("33 bits");
    assert!(
        error.contains("the constant 4294967296 doesn't fit in the 32 bits of wasm32's usize"),
        "{error}"
    );
    switch("isize", "2147483648").expect_err("32 bits and a sign");
    for (ty, key) in [
        ("usize", "4294967295"),
        ("isize", "2147483647"),
        ("u64", "4294967296"),
    ] {
        let text = switch(ty, key).expect(ty);
        assert!(text.contains(&format!(" {key}, label %case")), "{text}");
    }
}

#[test]
fn what_needs_64_bits_is_refused() {
    refuses(
        "_6 = intrinsic atomic_load.acquire_release<u64>(_1)",
        "an atomic of 64 bits",
    );
    translate("_2 = intrinsic atomic_load.acquire_release<u32>(_1)").expect("one of 32 bits");
    // The MIR of a generic function doesn't have the type yet.
    for (name, given) in [
        ("atomic_load.acquire_release", "_0"),
        ("swap.acquire_release", "_0, _1"),
        ("compare_exchange.acquire_release", "_0, _1, _1"),
        ("fetch.add.wrapping.acquire_release", "_0, _1"),
    ] {
        let of_type = |ty: &str, options: Options| {
            let mir = format!(
                "fn t::f(_0: non_null, _1: {ty}) -> {ty} {{ term t0 = {ty} let _2: {ty} _2 = call t::g<t0>(_0, _1) return _2 }}
                 fn t::g<t0>(_0: non_null, _1: t0) -> t0 {{ let _2: t0 _2 = intrinsic {name}<t0>({given}) return _2 }}"
            );
            of(&mir, options)
        };
        for ty in ["u64", "i64"] {
            let error = of_type(ty, options().into()).expect_err(name);
            assert!(
                error.contains(&format!(
                    "no translation on wasm32 for an atomic {ty}, which has 64 bits"
                )),
                "{name}: {error}"
            );
            of_type(ty, native()).expect("64 bits have it");
        }
        for ty in ["u32", "usize"] {
            of_type(ty, options().into()).expect(name);
        }
    }
    for name in ["to_le_bytes", "from_be_bytes", "to_ne_bytes"] {
        for owner in ["usize", "isize"] {
            let path = format!("core::num::bits::impl-{owner}::{name}");
            let mir = format!(
                "fn t::f(_0: u32) -> u32 {{ let _1: u32 _1 = call \"{path}\"(_0) return _1 }}
                 fn \"{path}\"(_0: u32) -> u32 {{ return _0 }}"
            );
            let error = of(&mir, options()).expect_err(&path);
            assert!(
                error.contains(&format!("`{owner}::{name}`, which has 8 bytes")),
                "{error}"
            );
            of(&mir, native()).expect("64 bits have it");
        }
    }
    let path = "std::fmt::pointers::show_address";
    let mir = format!(
        "fn t::f(_0: u32) -> u32 {{ let _1: u32 _1 = call \"{path}\"(_0) return _1 }}
         fn \"{path}\"(_0: u32) -> u32 {{ return _0 }}"
    );
    let error = of(&mir, options()).expect_err(path);
    assert!(error.contains("`usize::BITS`"), "{error}");
}

/// No source files are needed to refuse a folded width-dependent constant.
#[test]
fn recorded_layout_requirements_block_wasm32() {
    for what in [
        "usize::BITS",
        "isize::BITS",
        "size_of::<usize>()",
        "align_of::<isize>()",
        "usize::to_le_bytes",
        "asm fn",
    ] {
        let mut package = rattle_fixtures::package("t", "", "").expect("a package");
        package.interface.needs_64bit.push(what.to_owned());
        let error = Source::new(package, vec![], vec![], Default::default()).expect_err(what);
        assert!(error.contains("wasm32") && error.contains(what), "{error}");
    }
}

/// The type that this borrows names an impl with the width of `usize`, which no export calls.
#[test]
fn an_unread_type_does_not_block_wasm32() {
    let own = kit::Crate::read(&super::folder("boundary")).expect("its MIR");
    let path = "core::num::bits::impl-usize::to_le_bytes";
    assert!(own.package.program.functions.contains_key(path));
    let build = |flag: Option<&str>| {
        let mut package = own.package.clone();
        package
            .interface
            .needs_64bit
            .extend(flag.map(str::to_owned));
        let exports = ["sole_number", "sash_number"].map(|it| format!("boundary::unread::{it}"));
        let source = Source::new(package, exports.into(), vec![], Default::default())?;
        web::translate(&source, &options()).map(|_| ())
    };
    build(None).expect("a module for wasm32");
    let error = build(Some(path)).expect_err("its width");
    assert!(error.contains(path), "{error}");
}

/// One thread, and no system.
#[test]
fn what_the_web_lacks_is_refused_by_name() {
    for (statement, message) in [
        ("_10 = intrinsic wait(_1, _2)", "intrinsic wait"),
        ("_10 = intrinsic wake(_1)", "intrinsic wake"),
        ("_10 = intrinsic spin_loop()", "intrinsic spin_loop"),
        ("_2 = intrinsic spawn(_1, _0)", "intrinsic spawn"),
        ("_1 = intrinsic map_pages(65536:usize)", "MapPages"),
        (
            "_4 = mul_add.strict f32 _4, _4, _4",
            "no translation for `mul_add` on wasm32",
        ),
        (
            "_4 = rem.any_nan f32 _4, _4",
            "the remainder of floats on wasm32",
        ),
        (
            "_8 = truncating_cast f64 -> u128 _5",
            "a cast from a float to 128 bits on wasm32",
        ),
    ] {
        refuses(statement, message);
    }
}

#[test]
fn a_binding_of_c_is_refused() {
    let mir = "fn t::f(_0: u32) -> u32 { return _0 }";
    let program = parse(mir).expect("MIR");
    let exports = &["t::f".to_string()];
    let binding = kit::checked(
        &Binding::default(),
        &program,
        &rattle_ir::interface::Interface::default(),
    );
    let binding = binding.expect("a binding");
    let request = Request {
        exports,
        binding: Some(&binding),
        ..Request::default()
    };
    let error = mir2llvm::translate(&program, &request, options()).expect_err("a binding");
    assert!(error.contains("a binding of C's"), "{error}");
}

/// Nothing says of these what a caller has to know, so they have no binding.
#[test]
fn what_javascript_could_break_is_refused() {
    let refused = |signature: &str, mir: &str, message: &str| {
        let interface = format!("public_fn t::f {{\n{signature}\n}}\n");
        let package = rattle_fixtures::package("t", &interface, mir).expect("a package");
        let source = Source::new(package, vec!["t::f".into()], vec![], Default::default())
            .expect("a source");
        let error = web::translate(&source, &options()).expect_err(message);
        assert!(error.contains(message), "{error}");
    };
    let same = "fn t::f(_0: u32) -> u32 { return _0 }";
    let clause = "parameter x \"u32\"\nresult \"u32\"\nclause \"requires\"";
    refused(clause, same, "can't export t::f");
    let number = "parameter x \"&mut u32\"\nresult \"()\"";
    let unit = "fn t::f(_0: non_null) -> unit { return 0:unit }";
    refused(number, unit, "`&mut u32`");
    for written in ["&Option<u64>", "&mut Option<u64>"] {
        let signature = format!("parameter x \"{written}\"\nresult \"()\"");
        let mir = "fn t::f(_0: non_null) -> unit { term t0 = u64 term t1 = core::option::Option<t0> return 0:unit }
             type core::option::Option<t0> { variant() variant(t0) }";
        refused(&signature, mir, &format!("`{written}`"));
    }
    // A bool slice has no JavaScript representation with the module's byte-level lending API.
    for (path, written) in [("RefSlice", "&[bool]"), ("MutSlice", "&mut [bool]")] {
        let element = written.trim_matches(|it: char| !it.is_ascii_lowercase());
        let element = element.rsplit('[').next().expect("a name");
        let mir = format!(
            "fn t::f(_0: t1) -> unit {{ term t0 = {element} term t1 = core::slice::{path}<t0> return 0:unit }}
             type core::slice::{path}<t0> {{ variant(non_null, usize) }}"
        );
        let signature = format!("parameter x \"{written}\"\nresult \"()\"");
        refused(&signature, &mir, &format!("no web binding for `{written}`"));
    }
}

/// Without an alias JavaScript has the path in MIR, and two items can't get one name.
#[test]
fn aliases_name_the_exports() {
    let names = |aliases: &[(&str, &str)]| {
        let interface =
            ["t::f", "d::m::f"].map(|it| format!("public_fn {it} {{\nresult \"u32\"\n}}\n"));
        let mir = "fn t::f() -> u32 { return 0:u32 } fn d::m::f() -> u32 { return 1:u32 }";
        let package = rattle_fixtures::package("t", &interface.concat(), mir).expect("a package");
        let aliases = aliases.iter().map(|&(a, b)| (a.to_owned(), b.to_owned()));
        let aliases = aliases.collect::<BTreeMap<_, _>>().try_into()?;
        let exports = ["t::f", "d::m::f"].map(str::to_owned).into();
        let web = web::translate(&Source::new(package, exports, vec![], aliases)?, &options())?;
        let functions = web.description.functions.into_iter();
        Ok::<Vec<_>, String>(functions.map(|it| it.export).collect())
    };
    assert_eq!(names(&[]).expect("no alias"), ["t::f", "d::m::f"]);
    assert_eq!(
        names(&[("d::m", "t::m")]).expect("an alias"),
        ["t::f", "t::m::f"]
    );
    let error = names(&[("d::m", "t")]).expect_err("one name for two");
    assert!(error.contains("both t::f and d::m::f `t::f`"), "{error}");
}

/// The interface says nothing of `t::Secret`, so nobody else can have one. A handle whose private field reaches it still can cross.
#[test]
fn a_type_that_no_interface_has() {
    let named = |ty: &str| {
        let interface = format!(
            "public_type t::Handle {{\nderive \"Drop\"\nfield \"state\" \"t::State\" private\n}}
public_type t::State {{\nenum\nderive \"Copy\"\nvariant \"A\" tuple\nfield \"0\" \"t::Secret\" public\n}}
public_type t::Open {{\nderive \"Copy\"\nfield \"secret\" \"Option<t::Secret>\" public\n}}
public_fn t::f {{\nparameter x \"&{ty}\" \"t::{ty}\"\nresult \"()\"\n}}\n"
        );
        let mir = "fn t::f(_0: non_null) -> unit { return 0:unit }
             type t::Secret { variant(u32) }
             type t::State { term t0 = t::Secret variant(t0) }
             type t::Handle { term t0 = t::State variant(t0) }
             type t::Open { term t0 = t::Secret term t1 = core::option::Option<t0> variant(t1) }
             type core::option::Option<t0> { variant() variant(t0) }";
        let package = rattle_fixtures::package("t", &interface, mir)?;
        let source = Source::new(package, vec!["t::f".into()], vec![], Default::default())?;
        web::translate(&source, &options()).map(|_| ())
    };
    named("Handle").expect("an opaque handle");
    for ty in ["State", "Open"] {
        let error = named(ty).expect_err(ty);
        assert!(error.contains("Secret"), "{ty}: {error}");
    }
}

#[test]
fn usize_slices_are_lent_in_wasm32_memory() {
    for (path, written) in [("RefSlice", "&[usize]"), ("MutSlice", "&mut [isize]")] {
        let element = written.trim_matches(|it: char| !it.is_ascii_lowercase());
        let element = element.rsplit('[').next().expect("a name");
        let mir = format!(
            "fn t::f(_0: t1) -> unit {{ term t0 = {element} term t1 = core::slice::{path}<t0> return 0:unit }}
             type core::slice::{path}<t0> {{ variant(non_null, usize) }}"
        );
        let interface =
            format!("public_fn t::f {{\nparameter x \"{written}\"\nresult \"()\"\n}}\n");
        let package = rattle_fixtures::package("t", &interface, &mir).expect("a package");
        let source = Source::new(package, vec!["t::f".into()], vec![], Default::default())
            .expect("a source");
        web::translate(&source, &options()).expect("a wasm32 lent word slice");
    }
}

/// The same of a crate that has one of each, and names what within the program has no translation.
#[test]
fn each_refusal_names_its_function() {
    let folder = super::folder("boundary");
    let own = kit::Crate::read(&folder).expect("its MIR");
    for (export, message) in [
        (
            "aliases::asked",
            "whose caller's code is a call through a `dyn`",
        ),
        ("crossing::halve", "no web binding for `&mut [Acked]`"),
        ("owned::longer", "no web binding for a returned reference"),
        (
            "cases::deposit",
            "in os::lock::word::give: no translation on wasm32 for `intrinsic wake`",
        ),
        (
            "cases::operators",
            "in boundary::numbers::u8s: no translation on wasm32 for what Rattle proves only with 64 bits",
        ),
        (
            "owned::impl-Loan::new",
            "in core::sync::atomic::plain::impl-Atomic-u64-2::fetch_add: no translation on wasm32",
        ),
    ] {
        let exports = vec![format!("boundary::{export}")];
        let source = Source::new(own.package.clone(), exports, vec![], Default::default())
            .expect("a source");
        let error = web::translate(&source, &options()).expect_err(export);
        assert!(error.contains(message), "{export}: {error}");
    }
}

#[test]
fn optional_borrowed_handles_translate() {
    let folder = super::folder("boundary");
    let own = kit::Crate::read(&folder).expect("its MIR");
    {
        let name = "owned::joined";
        let source = Source::new(
            own.package.clone(),
            vec![format!("boundary::{name}")],
            vec![],
            Default::default(),
        )
        .expect("a source");
        web::translate(&source, &options()).unwrap_or_else(|error| panic!("{name}: {error}"));
    }
}

/// Those of numbers with a fixed width alone are typed arrays. JavaScript has no array of the others, and sees no change to its own.
#[test]
fn arrays_that_no_typed_array_has_are_refused() {
    let within = |interface: &str, mir: &str| {
        let package = rattle_fixtures::package("t", interface, mir).expect("a package");
        let source = Source::new(package, vec!["t::f".into()], vec![], Default::default())
            .expect("a source");
        web::translate(&source, &options())
    };
    let types = "type t::Own { term t0 = u8 variant(t0) } type t::Held { term t0 = ELEMENT term t1 = [t0; 4] variant(t1) }";
    let own = "public_type t::Own {\nderive \"Copy\"\nfield \"it\" \"u8\" public\n}\n";
    for (written, element) in [
        ("bool", "bool"),
        ("usize", "usize"),
        ("isize", "isize"),
        ("u128", "u128"),
        ("i128", "i128"),
        ("[u8; 2]", "[u8; 2]"),
        ("Own", "t::Own"),
    ] {
        let path = if written == "Own" { " \"t::Own\"" } else { "" };
        let array = format!("[{written}; 4]");
        let refused = |ty: &str, path: &str, held: &str, mir: &str| {
            let interface = format!(
                "{own}{held}public_fn t::f {{\nparameter it \"{ty}\"{path}\nresult \"()\"\n}}\n"
            );
            let mir = format!("{mir}\n{}", types.replace("ELEMENT", element));
            let error = within(&interface, &mir).expect_err(ty);
            assert!(
                error.contains(&format!("no web binding for `{array}`")),
                "{ty}: {error}"
            );
        };
        let mir = format!(
            "fn t::f(_0: t1) -> unit {{ term t0 = {element} term t1 = [t0; 4] return 0:unit }}"
        );
        refused(&array, path, "", &mir);
        let mir = "fn t::f(_0: t0) -> unit { term t0 = t::Held return 0:unit }";
        let held = |access: &str| {
            format!(
                "public_type t::Held {{\nderive \"Copy\"\nfield \"all\" \"{array}\" {access}\n}}\n"
            )
        };
        refused("Held", " \"t::Held\"", &held("public"), mir);
        // The same field is nobody else's once it is private.
        let interface = format!(
            "{own}{}public_fn t::f {{\nparameter it \"Held\" \"t::Held\"\nresult \"()\"\n}}\n",
            held("private")
        );
        let mir = format!("{mir}\n{}", types.replace("ELEMENT", element));
        let web = within(&interface, &mir).expect(&array);
        assert!(
            matches!(web.description.types[..], [web::Is::Hidden, web::Is::Unit]),
            "{:?}",
            web.description
        );
        assert_eq!(web.description.private, [0]);
    }
    let refused = |signature: &str, mir: &str, message: &str| {
        let interface = format!("public_fn t::f {{\n{signature}\n}}\n");
        let error = within(&interface, mir).expect_err(message);
        assert!(error.contains(message), "{error}");
    };
    let mir = "fn t::f(_0: non_null) -> unit { return 0:unit }";
    for written in ["&[u8; 4]", "&mut [u8; 4]"] {
        let signature = format!("parameter it \"{written}\"\nresult \"()\"");
        refused(
            &signature,
            mir,
            &format!("only Rust has a rule for `{written}`"),
        );
    }
    let mir = "fn t::f(_0: t1) -> unit { term t0 = char term t1 = [t0; 4] return 0:unit }";
    refused(
        "parameter it \"[char; 4]\"\nresult \"()\"",
        mir,
        "no rule for its `char`",
    );
}
