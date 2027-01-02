//! What the translator refuses, and what it says of facts. None of this needs LLVM: `tests/check.rs` runs what it makes.

#![allow(clippy::disallowed_methods, reason = "tests pick their own programs")]

#[allow(dead_code, reason = "`check.rs` uses the rest")]
mod kit;

#[path = "web/translate.rs"]
mod web;

#[path = "hosted/translate.rs"]
mod hosted;

use mir2llvm::library::check_axioms;
use mir2llvm::node::{Addon, Host};
use mir2llvm::python::Abi;
use mir2llvm::{AXIOMS, Binding, Facts, Machine, NativeOptions, NativeTarget, Request};
use rattle_ir::interface::{Interface, Type};
use rattle_ir::parse::parse;
use rattle_ir::pkg::Package;
use rattle_ir::proof;
use rattle_ir::types::Types;
use rattle_lower::export::{ExportSchema, Module};
use rattle_lower::lines::{Lines, Written};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// Puts a statement in a function with a few locals, and translates it.
fn translate(statement: &str, facts: Facts) -> Result<String, String> {
    let mir = format!(
        "fn t::f(_0: usize, _1: non_null) -> usize {{ term t0 = Pair::P let _2: u32 let _3: bool let _4: t0 let _5: f32
         let _6: i32 {statement} return _0 }}
         type Pair::P {{ variant(u8, u32) }}"
    );
    let request = Request {
        exports: &["t::f".to_string()],
        ..Request::default()
    };
    let options = NativeOptions {
        facts,
        ..NativeOptions::new(NativeTarget::LinuxX64)
    };
    kit::translate(&mir, &request, options)
}

#[track_caller]
fn refuses(statement: &str, message: &str) {
    let error = translate(statement, Facts::default()).expect_err(statement);
    assert!(error.contains(message), "{statement}: {error}");
}

#[test]
fn constructs_without_a_rule() {
    assert!(translate("_2 = load *(_1: t0).0.1", Facts::default()).is_ok());
    for (statement, message) in [
        (
            "_2 = neg u32 1:u32",
            "no translation for the operator `Neg` on `i32`",
        ),
        (
            "_2 = vector other gather",
            "no translation for `vector gather`",
        ),
        (
            "_2 = intrinsic spawn(_1, _0)",
            "no translation for `intrinsic spawn`",
        ),
        (
            "_3 = add.wrapping bool 1:bool, 1:bool",
            "no translation for the operator `Add(Wrapping)` on `i1`",
        ),
        ("_2 = load *(_1: u32)[_0]", "isn't an array"),
        (
            "_5 = intrinsic atomic_load.acq_rel.f32(_1)",
            "no translation for",
        ),
        // What no crate has gets only a number from `mirtext`.
        (
            "_0 = call #7d1(_0)",
            "no translation for a call of foreign code",
        ),
        (
            "_1 = static_pointer #7d1",
            "no translation for a static of Rattle's runtime",
        ),
    ] {
        refuses(statement, message);
    }
}

#[test]
fn types_that_differ() {
    refuses("_2 = 1:u8", "a value is a u8, and not a u32");
    refuses("_0 = call t::f(_0)", "a call of t::f has other arguments");
}

#[test]
fn refuses_a_tag_of_16_bytes() {
    let mir =
        "fn t::f(_0: t0) -> u32 { term t0 = t::Tag128 let _1: u32 _1 = variant_of _0 return _1 }
        type t::Tag128 { variant() variant() discriminants [5, 9] tag u128 }";
    let request = Request {
        exports: &["t::f".to_string()],
        ..Request::default()
    };
    let error = kit::translate(mir, &request, NativeOptions::new(NativeTarget::LinuxX64))
        .expect_err("16-byte enum tags are unsupported");
    assert!(
        error.contains("the type t::Tag128 has a tag of 16 bytes"),
        "{error}"
    );
}

/// Each kind of fact is in the module only if it is on, and never where a rule says that it doesn't hold.
#[test]
fn facts_are_off_unless_asked_for() {
    let none = Facts::default();
    let wraps = Facts {
        wraps: true,
        ..none
    };
    let casts = Facts {
        casts: true,
        ..none
    };
    let values = Facts {
        values: true,
        ..none
    };
    for (statement, facts, text) in [
        (
            "_2 = load *(_1: u32) _2 = add.strict u32 _2, 1:u32",
            wraps,
            "add nuw i32",
        ),
        (
            "_6 = load *(_1: i32) _6 = sub.strict i32 _6, 1:i32",
            wraps,
            "sub nsw i32",
        ),
        ("_2 = cast usize -> u32 _0", casts, "trunc nuw i64"),
        ("_3 = load *(_1: bool)", values, "!range !1"),
        ("_1 = load *(_1: non_null)", values, "!nonnull !0"),
        (
            "_2 = load *(_1: u32) _2 = div.strict u32 7:u32, _2",
            values,
            "@llvm.assume(",
        ),
    ] {
        let without = translate(statement, none).expect(statement);
        assert!(!without.contains(text), "{statement}: {without}");
        let with = translate(statement, facts).expect(statement);
        assert!(with.contains(text), "{statement}: {with}");
    }
    // They may all wrap, push bits out or leave a remainder. The runtime's allocator does give a block that is `noalias`.
    for statement in [
        "_2 = load *(_1: u32) _2 = add.wrapping u32 _2, 1:u32",
        "_2 = load *(_1: u32) _2 = shl.strict u32 _2, 1:u32",
        "_2 = load *(_1: u32) _2 = div.strict u32 _2, 3:u32",
    ] {
        let text = translate(statement, Facts::ALL).expect(statement);
        for flag in [" nuw ", " nsw ", " exact ", "noalias %", "inbounds"] {
            assert!(!text.contains(flag), "{statement} has{flag}: {text}");
        }
    }
}

/// C's callers can prove a `requires`, and give back what they have to. So this exports what a surface for callers that prove nothing
/// refuses.
#[test]
fn what_only_a_safe_surface_refuses() {
    let mir = "fn t::f(_0: non_null) -> u32 { return 0:u32 } type t::T { variant(u32) }";
    let binding = Binding {
        exports: BTreeMap::from([("t::f".into(), "f".into())]),
        ..Binding::default()
    };
    let linear = "public_type t::T {\nrepr \"C\"\nfield \"a\" \"u32\" public\n}\n";
    let of = |clause: &str, derive: &str| {
        let own = linear.replace("repr", &format!("{derive}repr"));
        let text = format!(
            "public_fn t::f {{\nparameter it \"&T\" \"t::T\"\nresult \"u32\"\n{clause}}}\n{own}"
        );
        rattle_fixtures::interface("t", &text).expect("an interface")
    };
    for (clause, derive, message) in [
        (
            "clause \"requires\"\n",
            "derive \"Copy\"\n",
            "it has a `requires`",
        ),
        ("", "", "no translation for its `T`: it is linear"),
    ] {
        let interface = of(clause, derive);
        let program = parse(mir).expect("MIR");
        let mut types = Types::new(&program);
        let module = Module {
            name: None,
            of: "t",
            interface: &interface,
        };
        let mut schema = ExportSchema::new(vec![module], Some(&binding), &[]);
        let id = schema.add(&mut types, "t::f", &[]).expect("t::f");
        let error = schema.check_safe(id).expect_err(message);
        assert!(error.contains(message), "{error}");

        let program = parse(mir).expect("MIR");
        let binding = kit::checked(&binding, &program, &interface).expect(message);
        let request = Request {
            binding: Some(&binding),
            interface: Some(&interface),
            ..Request::default()
        };
        let made = kit::translate(mir, &request, NativeOptions::new(NativeTarget::LinuxX64))
            .expect(message);
        assert!(made.contains("@f("), "{made}");
    }
}

/// Translates a function of this one parameter, which C calls, for each target. `written` is its type in the source, and `ty` is it in
/// MIR, as the last of `t1` and those after it. A `t::Object` is opaque, and a second time a handle, which has to change nothing.
fn translated_c(
    ty: &str,
    written: &str,
    types: &str,
    shapes: &str,
) -> Result<[Vec<String>; 2], String> {
    let last = 1 + ty.matches(" term ").count();
    let mir = format!(
        "fn t::f(_0: t{last}) -> u32 {{ term t0 = non_null term t1 = {ty} return 0:u32 }} {types}"
    );
    let function = format!("public_fn t::f {{\nparameter it {written}\nresult \"u32\"\n}}\n");
    let interface = rattle_fixtures::interface("t", &(function + shapes))?;
    let object = types.contains("type t::Object");
    let object: BTreeSet<_> = object.then(|| "t::Object".into()).into_iter().collect();
    let made = [true, false].map(|is_opaque| {
        let mut binding = Binding {
            exports: BTreeMap::from([("t::f".into(), "f".into())]),
            ..Binding::default()
        };
        *(match is_opaque {
            true => &mut binding.opaque,
            false => &mut binding.handles,
        }) = object.clone();
        let binding = kit::checked(&binding, &parse(&mir)?, &interface)?;
        let mut texts = Vec::new();
        for target in NativeTarget::ALL {
            let request = Request {
                binding: Some(&binding),
                interface: Some(&interface),
                ..Request::default()
            };
            let options = NativeOptions::new(target);
            texts.push(kit::translate(&mir, &request, options)?);
        }
        Ok::<_, String>(texts)
    });
    let [opaque, handle] = made;
    Ok([opaque?, handle?])
}

fn to_c(ty: &str, written: &str, types: &str, shapes: &str) -> Result<(), String> {
    let [opaque, handle] = translated_c(ty, written, types, shapes)?;
    assert_eq!(opaque, handle, "{written}");
    Ok(())
}

/// What has no one layout in C isn't passed in some way that we made up.
#[test]
fn types_that_c_lacks() {
    let shape = |lines: &str| format!("public_type t::T {{\n{lines}\n}}\n");
    let own = "\"T\" \"t::T\"";
    let pair = "type t::T { variant(u8, u32) }";
    let fields = "field \"a\" \"u8\" public\nfield \"b\" \"u32\" private";
    let choice = "type t::T { variant() variant() tag u8 }";
    let enumeration = "enum\nvariant \"A\" unit\nvariant \"B\" unit";
    let c = shape(&format!("repr \"C\"\n{fields}"));
    let floats = |number: &str, [a, b]: [&str; 2]| {
        shape(&format!(
            "repr \"{number}\"\nenum\nvariant \"A\" tuple\nfield \"0\" \"{a}\" public\nvariant \"B\" tuple\nfield \"0\" \"{b}\" public"
        ))
    };
    for (types, shapes) in [
        (pair, &c),
        (choice, &shape(&format!("repr \"u8\"\n{enumeration}"))),
        // `clang` takes the type of the second register from the larger one.
        (
            "type t::T { variant(f64) variant(f32, f32) tag u32 }",
            &floats("u32", ["f64", "f32\" public\nfield \"1\" \"f32"]),
        ),
        (
            "type t::T { variant(f32) variant(f32) tag u64 }",
            &floats("u64", ["f32", "f32"]),
        ),
        (
            "type t::T { term t0 = [u8; 40] variant(t0) }",
            &shape("repr \"C\"\nfield \"a\" \"[u8; 40]\" public"),
        ),
    ] {
        to_c("t::T", own, types, shapes).unwrap_or_else(|it| panic!("{types}: {it}"));
    }
    for (ty, types, shapes, message) in [
        ("u128", "", "", "u128 in C: Windows has no such number"),
        ("[u8; 4]", "", "", "in C: it is only a field there"),
        ("unit", "", "", "in C: nothing there has no size"),
        (
            "t::T",
            pair,
            "",
            "in C: it isn't a public type of our crates",
        ),
        (
            "t::T",
            pair,
            &shape(fields),
            "in C: a struct needs `repr(C)`",
        ),
        (
            "t::T",
            pair,
            &shape(&format!("repr \"C\"\nrepr \"packed\"\n{fields}")),
            "in C: a struct needs `repr(C)`, and nothing else in it",
        ),
        (
            "t::T",
            pair,
            &shape("repr \"C\"\nfield \"a\" \"u8\" public"),
            "in C: its interface has other fields",
        ),
        (
            "t::T",
            pair,
            &shape(&format!("repr \"C\"\ngeneric \"N\"\n{fields}")),
            "in C: C has no generic types",
        ),
        (
            "t::T",
            "type t::T { variant(u8, u128) }",
            &c,
            "u128 in C: Windows has no such number",
        ),
        (
            "t::T",
            choice,
            &shape(enumeration),
            "in C: an enum needs a `repr` with just its number",
        ),
        (
            "t::T",
            "type t::T { variant(f32) variant(f64) tag u64 }",
            &floats("u64", ["f32", "f64"]),
            "in C: `clang` 23 loses a part of an enum by value",
        ),
        (
            "t::T",
            "type t::T { variant() }",
            &shape("repr \"C\""),
            "in C: nothing there has no size",
        ),
    ] {
        let error = to_c(ty, own, types, shapes).expect_err(message);
        assert!(
            error.contains("can't export t::f: ") && error.contains(message),
            "{ty} {types}: {error}"
        );
    }
}

/// MIR has a reference only as an address, so what it leads to is in the source alone.
#[test]
fn a_reference_leads_to_what_c_has() {
    let types = "type t::T { variant(u8, u32) } type t::U { variant(non_null) }
        type core::option::Option<t0> { variant() variant(t0) }
        type core::slice::RefSlice<t0> { variant(non_null, usize) }";
    let shapes = |repr: &str, field: &str| {
        format!(
            "public_type t::T {{\n{repr}field \"a\" \"u8\" public\nfield \"b\" \"u32\" public\n}}\n\
             public_type t::U {{\nrepr \"C\"\nfield \"a\" \"{field}\" public\n}}\n"
        )
    };
    let (address, optional) = ("non_null", "core::option::Option<t0>");
    let slice = "core::slice::RefSlice<t0>";
    // What is fine only as the struct is C's.
    for (ty, written) in [
        (address, "&T"),
        (address, "&'a mut T"),
        (address, "&[T; 2]"),
        (address, "&mut MaybeUninit<T>"),
        (optional, "Option<&T>"),
    ] {
        let written = format!("\"{written}\" \"t::T\"");
        let good = to_c(ty, &written, types, &shapes("repr \"C\"\n", "&u8"));
        good.unwrap_or_else(|it| panic!("{written}: {it}"));
        let error = to_c(ty, &written, types, &shapes("", "&u8")).expect_err(&written);
        assert!(
            error.contains("t::T in C: a struct needs `repr(C)`"),
            "{written}: {error}"
        );
    }
    for (ty, written) in [(address, "&&T"), (slice, "&[&T]")] {
        let written = format!("\"{written}\" \"t::T\"");
        let error = to_c(ty, &written, types, &shapes("repr \"C\"\n", "&u8")).expect_err(&written);
        assert!(
            error.contains("nested references are unsupported"),
            "{written}: {error}"
        );
    }
    let c = shapes("repr \"C\"\n", "&u8");
    for written in [
        "&u32",
        "&mut [u8; 4]",
        "NonNull<Vec<u8>>",
        "&*const Vec<u8>",
        "&MaybeNan<f32>",
    ] {
        let good = to_c(address, &format!("\"{written}\""), types, &c);
        good.unwrap_or_else(|it| panic!("{written}: {it}"));
    }
    for (written, message) in [
        ("\"&u128\"", "the layout of `u128`"),
        ("\"&()\"", "the layout of `()`"),
        (
            "\"&Vec<u8>\" \"alloc::vec::Vec\"",
            "the layout of `Vec<u8>`",
        ),
        ("\"&T<u8>\" \"t::T\"", "the layout of `T<u8>`"),
        ("\"&(dyn Fn(u8))\"", "the callback `&(dyn Fn(u8))`"),
        ("\"&Option<u32>\"", "only an address can be missing"),
        ("\"&Other\"", "the layout of `Other`"),
        ("\"Unknown\"", "the layout of `Unknown`"),
    ] {
        let error = to_c(address, written, types, &c).expect_err(message);
        assert!(error.contains(message), "{written}: {error}");
    }
    for (field, message) in [
        ("&u8", None),
        ("*const T", None),
        (
            "an address",
            Some("nothing says where a private field leads"),
        ),
        (
            "&T",
            Some("`&T` in C: nothing says that C has the layout of `T`"),
        ),
        ("Unknown", Some("the layout of `Unknown`")),
    ] {
        let made = to_c(
            "t::U",
            "\"U\" \"t::U\"",
            types,
            &shapes("repr \"C\"\n", field),
        );
        match message {
            None => made.unwrap_or_else(|it| panic!("{field}: {it}")),
            Some(message) => {
                let error = made.expect_err(message);
                assert!(error.contains(message), "{field}: {error}");
            }
        }
    }
}

/// Rattle's own `MaybeUninit` is a struct of what may be there, which C has as a field alone, and what it leads to counts.
#[test]
fn a_field_may_have_no_value() {
    let types = "type t::U { term t0 = non_null term t1 = core::mem::maybe_uninit::MaybeUninit<t0> variant(t1) }
        type core::mem::maybe_uninit::MaybeUninit<t0> { term t1 = maybe_uninit t0 variant(t1) }";
    for (field, message) in [
        ("MaybeUninit<&u8>", None),
        (
            "MaybeUninit<&T>",
            Some("nothing says that C has the layout of `T`"),
        ),
    ] {
        let shapes =
            format!("public_type t::U {{\nrepr \"C\"\nfield \"it\" \"{field}\" public\n}}\n");
        let made = to_c("t::U", "\"U\" \"t::U\"", types, &shapes);
        match message {
            None => assert!(made.is_ok(), "{field}: {:?}", made.err()),
            Some(it) => assert!(made.is_err_and(|error| error.contains(it)), "{field}"),
        }
    }
    let alone = "u32 term t2 = core::mem::maybe_uninit::MaybeUninit<t1>";
    let error = to_c(alone, "\"MaybeUninit<u32>\"", types, "").unwrap_err();
    assert!(error.contains("it is only a field there"), "{error}");
}

/// `t::Object` is opaque, `t::Owned` is a strong reference to one, and `t::Token` has no bytes.
const OPAQUE: &str = "type t::Object { variant(u64) }
    type t::Owned { term t0 = t::Object term t1 = alloc::alloc::Global term t2 = alloc::boxed::Box<t0, t1> variant(t2) }
    type t::Token { variant(unit) }
    type t::Array { term t0 = [u8; 4] variant(t0) }
    type alloc::alloc::Global { variant() }
    type alloc::boxed::Box<t0, t1> { variant(non_null, t1) }
    type core::option::Option<t0> { variant() variant(t0) }
    type core::result::Result<t0, t1> { variant(t0) variant(t1) }";
const OPAQUE_SHAPES: &str = "public_type t::Object {\nfield \"a\" \"u64\" private\n}
public_type t::Owned {\nrepr \"transparent\"\nfield \"object\" \"Box<Object>\" private\n}
public_type t::Token {\nfield \"set\" \"()\" private\n}
public_type t::Array {\nrepr \"transparent\"\nfield \"0\" \"[u8; 4]\" private\n}\n";

/// Only an address of what C alone knows goes to C and back, and null is an error only if nothing more has to be said of it.
#[test]
fn an_opaque_type_is_only_an_address() {
    let owned = "t::Owned";
    to_c("t::Token", "\"Token\" \"t::Token\"", OPAQUE, OPAQUE_SHAPES).expect("opaque token");
    let [opaque_owned, handle_owned] =
        translated_c(owned, "\"Owned\" \"t::Owned\"", OPAQUE, OPAQUE_SHAPES)
            .expect("opaque and handle owned values");
    assert!(!opaque_owned.iter().any(|it| it.contains("ptrtoint ptr")));
    assert!(handle_owned.iter().any(|it| it.contains("ptrtoint ptr")));
    let [opaque, handle] = translated_c(
        "non_null",
        "\"&Object\" \"t::Object\"",
        OPAQUE,
        OPAQUE_SHAPES,
    )
    .expect("opaque and handle references");
    for (opaque, handle) in opaque.iter().zip(handle) {
        assert!(opaque.contains("icmp eq ptr"), "{opaque}");
        assert!(!opaque.contains("ptrtoint ptr"), "{opaque}");
        assert!(handle.contains("ptrtoint ptr"), "{handle}");
    }
    let within = |outer: &str| format!("t::Owned term t2 = t::Token term t3 = {outer}");
    let result = within("core::result::Result<t0, t2>").replace("t::Owned", "non_null");
    let [opaque, handle] = translated_c(
        &result,
        "\"Result<&Object, Token>\" \"t::Object\" \"t::Token\"",
        OPAQUE,
        OPAQUE_SHAPES,
    )
    .expect("null is the error");
    for (opaque, handle) in opaque.iter().zip(handle) {
        assert!(opaque.contains("icmp eq ptr"), "{opaque}");
        assert!(!opaque.contains("ptrtoint ptr"), "{opaque}");
        assert!(handle.contains("ptrtoint ptr"), "{handle}");
    }
    for (ty, written, message) in [
        (
            "t::Object",
            "\"Object\" \"t::Object\"",
            "only C knows what is in t::Object",
        ),
        (
            "t::Array",
            "\"Array\" \"t::Array\"",
            "in C: it is only a field there",
        ),
        (
            &result,
            "\"Result<&Token, Token>\" \"t::Token\" \"t::Token\"",
            "a struct needs `repr(C)`",
        ),
        (
            &within("core::result::Result<t0, t1>")
                .replace("t::Owned term t2 = t::Token", "non_null term t2 = u32"),
            "\"Result<&Object, u8>\" \"t::Object\"",
            "an error without bytes",
        ),
        (
            &within("core::result::Result<t1, t0>"),
            "\"Result<Owned, &u8>\" \"t::Owned\"",
            "in C: it needs an address, and an error without bytes",
        ),
        (
            &within("core::option::Option<t2>"),
            "\"Option<Token>\" \"t::Token\"",
            "in C: only an address can be missing",
        ),
        (
            "u64 term t2 = alloc::alloc::Global term t3 = alloc::boxed::Box<t1, t2>",
            "\"Box<u64>\"",
            "in C: only our heap can free one",
        ),
    ] {
        let error = to_c(ty, written, OPAQUE, OPAQUE_SHAPES).expect_err(message);
        assert!(error.contains(message), "{written}: {error}");
    }
}

/// What C makes of functions with a `t::Handle`, which is one address and is listed as that.
fn pointer(function: &str, types: &str, shapes: &str, written: &str) -> Result<String, String> {
    let interface =
        rattle_fixtures::interface("t", &format!("public_fn t::f {{\n{written}\n}}\n{shapes}"))?;
    let binding = Binding {
        exports: BTreeMap::from([("t::f".into(), "f".into())]),
        pointers: ["t::Handle".to_string()].into(),
        ..Binding::default()
    };
    let mir = format!("{function} {types}");
    let binding = kit::checked(&binding, &parse(&mir)?, &interface)?;
    let request = Request {
        binding: Some(&binding),
        interface: Some(&interface),
        ..Request::default()
    };
    kit::translate(&mir, &request, NativeOptions::new(NativeTarget::LinuxX64))
}

/// C has the address in a handle. It gives that back, and lends it.
#[test]
fn a_pointer_is_the_address_in_it() {
    let types = "type t::Handle { term t0 = t::Shelf variant(t0, unit) } type t::Shelf { variant(raw_pointer) }";
    let shape = |lines: &str| {
        format!("public_type t::Handle {{\n{lines}field \"shelf\" \"Shelf\" private\n}}\n")
    };
    let plain = shape("");
    let f = |ty: &str, result: &str, body: &str| {
        format!("fn t::f(_0: {ty}) -> {result} {{ term t0 = t::Handle {body} }}")
    };
    let given = f("t0", "t0", "return _0");
    let lent = f("non_null", "u32", "return 0:u32");
    let handle = "\"t::Handle\"";
    let text = pointer(
        &given,
        types,
        &plain,
        &format!("parameter it \"Handle\" {handle}\nresult \"Handle\" {handle}"),
    )
    .expect("it goes both ways");
    assert!(text.contains("define ptr @f(ptr %a0)"), "{text}");
    for written in ["&Handle", "&'_ Handle"] {
        let written = format!("parameter it \"{written}\" {handle}\nresult \"u32\"");
        let text = pointer(&lent, types, &plain, &written).expect("a `&` of one");
        let own = text
            .split("define i32 @f(ptr %a0)")
            .nth(1)
            .expect("C's own");
        assert!(
            own.contains("alloca ptr") && own.contains("store ptr %a0, ptr "),
            "{text}"
        );
    }
    // Null is the one that is missing, if Rattle has no such address either.
    let option = "type core::option::Option<t0> { variant() variant(t0) }";
    let some = "fn t::f(_0: usize) -> t1 { term t0 = t::Handle term t1 = core::option::Option<t0> let _1: t1 _1 = construct t1.0() return _1 }";
    let written = format!("parameter it \"usize\"\nresult \"Option<Handle>\" {handle}");
    let there = "type t::Handle { variant(non_null) }";
    let text = pointer(some, &format!("{there} {option}"), &plain, &written).expect("one or null");
    assert!(text.contains("define ptr @f(i64 %a0)"), "{text}");
    let error =
        pointer(some, &format!("{types} {option}"), &plain, &written).expect_err("null may be one");
    assert!(error.contains("only an address can be missing"), "{error}");
    let transparent = shape("repr \"transparent\"\n");
    let around =
        "type t::Handle { term t0 = t::Shelf variant(t0) } type t::Shelf { variant(non_null) }";
    let text = pointer(some, &format!("{around} {option}"), &transparent, &written)
        .expect("the list has the wrapper, and not what is in it");
    assert!(text.contains("define ptr @f(i64 %a0)"), "{text}");
    // C's own memory for one has just the address too.
    let written = format!("parameter it \"&mut MaybeUninit<Handle>\" {handle}\nresult \"u32\"");
    let text = pointer(&lent, types, &plain, &written).expect("room for one");
    let own = text
        .split("define i32 @f(ptr %a0)")
        .nth(1)
        .expect("C's own");
    assert!(!own.contains("alloca ptr"), "{text}");

    for (written, message) in [
        (
            "&mut Handle",
            "C has the address in it, which goes by itself",
        ),
        ("&&Handle", "C has the address in it, which goes by itself"),
        (
            "&[Handle; 2]",
            "C has the address in it, which goes by itself",
        ),
        ("&'a Handle", "Leave its lifetime out"),
    ] {
        let written = format!("parameter it \"{written}\" {handle}\nresult \"u32\"");
        let error = pointer(&lent, types, &plain, &written).expect_err(message);
        assert!(error.contains(message), "{written}: {error}");
    }
    let back = f("non_null", "non_null", "return _0");
    let kept = "public_type t::Kept {\nlifetime \"'a\"\nrepr \"transparent\"\nfield \"it\" \"&'a u8\" public\n}\n";
    for result in ["\"&u8\"", "\"Kept\" \"t::Kept\""] {
        let written = format!("parameter it \"&Handle\" {handle}\nresult {result}");
        let kept_types = format!("{types} type t::Kept {{ variant(non_null) }}");
        let error =
            pointer(&back, &kept_types, &format!("{plain}{kept}"), &written).expect_err(result);
        assert!(
            error.contains("it may lead to the copy of an address"),
            "{result}: {error}"
        );
    }
    let cell = "type core::cell::UnsafeCell<t0> { variant(t0) }";
    for (types, shapes, message) in [
        (
            "type t::Handle { variant(raw_pointer, u8) }".to_string(),
            &plain,
            "it isn't one address, and nothing more",
        ),
        (
            "type t::Handle { variant(usize) }".to_string(),
            &plain,
            "it isn't one address, and nothing more",
        ),
        (
            format!(
                "type t::Handle {{ term t0 = u32 term t1 = core::option::Option<t0> variant(t1) }} {option}"
            ),
            &plain,
            "it isn't one address, and nothing more",
        ),
        (
            format!(
                "type t::Handle {{ term t0 = raw_pointer term t1 = core::cell::UnsafeCell<t0> variant(t1) }} {cell}"
            ),
            &plain,
            "it may change where a `&` leads to it",
        ),
        (
            types.to_string(),
            &shape("lifetime \"'a\"\n"),
            "C has no generic types",
        ),
        (
            types.to_string(),
            &String::new(),
            "it isn't a public type of our crates",
        ),
    ] {
        // The same goes for one that no function takes but by a `&`.
        let taken = f("t0", "u32", "return 0:u32");
        for (mir, written) in [(&taken, "Handle"), (&lent, "&Handle")] {
            let source = format!("parameter it \"{written}\" {handle}\nresult \"u32\"");
            let error = pointer(mir, &types, shapes, &source).expect_err(message);
            assert!(error.contains(message), "{written}, {types}: {error}");
        }
    }
}

/// Only one side knows how long such a thing is, so the other can't find the second one.
#[test]
fn no_slice_of_what_one_side_knows() {
    let types = "type t::Object { variant(u64) }
        type core::slice::RefSlice<t0> { variant(non_null, usize) }";
    let shapes = "public_type t::Object {\nfield \"a\" \"u64\" private\n}\n";
    for (ty, written) in [
        ("non_null", "&[Object; 2]"),
        ("non_null", "&mut [Object; 2]"),
    ] {
        let written = format!("\"{written}\" \"t::Object\"");
        let error = to_c(ty, &written, types, shapes).expect_err(&written);
        assert!(
            error.contains("only one side knows the size of a `Object`"),
            "{written}: {error}"
        );
    }
}

/// The proven crate's own idea of an opaque type isn't C's, so no code may use it.
#[test]
fn nothing_looks_into_an_opaque_type() {
    let interface = rattle_fixtures::interface("t", OPAQUE_SHAPES).expect("an interface");
    let bound = |statement: &str, binding: Binding| {
        let mir = format!(
            "fn t::f(_0: non_null) -> non_null {{ term t0 = t::Object let _1: u64 let _2: non_null {statement} return _0 }} {OPAQUE}"
        );
        let binding = kit::checked(&binding, &parse(&mir)?, &interface)?;
        let request = Request {
            exports: &["t::f".to_string()],
            binding: Some(&binding),
            interface: Some(&interface),
            ..Request::default()
        };
        kit::translate(&mir, &request, NativeOptions::new(NativeTarget::LinuxX64))
    };
    let opaque = |it: &str| Binding {
        opaque: [it.to_string()].into(),
        ..Binding::default()
    };
    let handle = |it: &str| Binding {
        handles: [it.to_string()].into(),
        ..Binding::default()
    };
    let translate = |statement: &str, it: &str| bound(statement, opaque(it));
    translate("_2 = _0", "t::Object").expect("an address alone");
    for statement in [
        "_1 = load *(_0: t0).0.0",
        "_2 = address_of *(_0: t0).0.0",
        "store *(_0: t0).0.0 = 1:u64",
        "let _3: t0 _3 = load *(_0: t0)",
        "_1 = size_of t0",
        "with_storage _2: t0 { }",
    ] {
        for binding in [opaque("t::Array"), handle("t::Object")] {
            bound(statement, binding).unwrap_or_else(|it| panic!("{statement}: {it}"));
        }
        let error = translate(statement, "t::Object").expect_err(statement);
        assert!(
            error.contains("only C knows what is in t::Object, so nothing here can look into one"),
            "{statement}: {error}"
        );
    }
    let error = translate("", "t::Other").expect_err("no such type");
    assert!(
        error.contains("t::Other can't be opaque: this program has no such type"),
        "{error}"
    );
    let pointer = |it: &str, other: Binding| Binding {
        pointers: [it.to_string()].into(),
        ..other
    };
    let both = Binding {
        handles: handle("t::Object").handles,
        ..opaque("t::Object")
    };
    for (binding, message) in [
        (handle("t::Other"), "t::Other can't be a handle"),
        (both, "t::Object is opaque, so it can't be a handle"),
        (
            pointer("t::Other", Binding::default()),
            "t::Other can't be a pointer",
        ),
        (
            pointer("t::Object", handle("t::Object")),
            "t::Object is a handle, so it can't be a pointer too",
        ),
    ] {
        let error = bound("", binding).expect_err(message);
        assert!(error.contains(message), "{error}");
    }
}

/// What the models are made of is fine in Rattle's interpreter, and no part of a library.
#[test]
fn a_model_of_an_object_is_refused() {
    let folder = folder("cpython_models");
    let mut binding = Binding::default();
    let Package { program, interface } = proof::package(&folder).expect("`just fetch` gets it");
    let exports = ["object", "bytes", "free"].map(|it| format!("cpython_raw::model::{it}"));
    for is_opaque in [false, true] {
        let checked = kit::checked(&binding, &program, &interface).expect("a binding");
        for it in exports.each_ref() {
            let request = Request {
                exports: std::slice::from_ref(it),
                binding: Some(&checked),
                interface: Some(&interface),
                ..Request::default()
            };
            let made = mir2llvm::translate(
                &program,
                &request,
                NativeOptions::new(NativeTarget::LinuxX64),
            );
            let refusal = "only C knows what is in cpython_raw::Object";
            match made {
                Ok(_) => assert!(!is_opaque, "{it}"),
                Err(error) => assert!(is_opaque && error.contains(refusal), "{it}: {error}"),
            }
        }
        binding.opaque = ["cpython_raw::Object".to_string()].into();
    }
}

/// These helpers don't touch an opaque object. They still mustn't make a GIL token or length or consume an exception in a library.
#[test]
fn only_the_models_can_call_the_token_helpers() {
    let folder = folder("cpython_models");
    let Package { program, interface } = proof::package(&folder).expect("`just fetch` gets it");
    let none = kit::checked(&Binding::default(), &program, &interface).expect("a binding");
    for helper in ["python", "clear", "length", "save", "restore"] {
        let path = format!("cpython_raw::model::{helper}");
        let request = Request {
            exports: std::slice::from_ref(&path),
            binding: Some(&none),
            interface: Some(&interface),
            ..Request::default()
        };
        let error = mir2llvm::translate(
            &program,
            &request,
            NativeOptions::new(NativeTarget::LinuxX64),
        )
        .expect_err("a model-only call");
        assert!(
            error.contains("extern-only_in_models") && error.contains("only declares"),
            "{path}: {error}"
        );
    }
}

/// What C makes of a `t::f` that takes a `t::T` as `written` says and gives a number, where `binding` says what C has for it.
fn crosses(
    ty: &str,
    written: &str,
    types: &str,
    shapes: &str,
    binding: Binding,
) -> Result<String, String> {
    let last = ty.matches(" term ").count();
    let mir = format!("fn t::f(_0: t{last}) -> u32 {{ term t0 = {ty} return 0:u32 }} {types}");
    let source = format!("public_fn t::f {{\nparameter it {written}\nresult \"u32\"\n}}\n{shapes}");
    let interface = rattle_fixtures::interface("t", &source)?;
    let binding = Binding {
        exports: BTreeMap::from([("t::f".into(), "f".into())]),
        ..binding
    };
    let binding = kit::checked(&binding, &parse(&mir)?, &interface)?;
    let request = Request {
        binding: Some(&binding),
        interface: Some(&interface),
        ..Request::default()
    };
    kit::translate(&mir, &request, NativeOptions::new(NativeTarget::LinuxX64))
}

/// Translates one JNI export. JNI has no C source declaration, so the interface
/// is the complete description of the native entry point.
fn crosses_jni(
    mir_ty: &str,
    terms: &str,
    written: &str,
    result: &str,
    types: &str,
) -> Result<String, String> {
    crosses_jni_with_binding(
        mir_ty,
        terms,
        written,
        result,
        types,
        "",
        Binding::default(),
    )
}

fn crosses_jni_with_binding(
    mir_ty: &str,
    terms: &str,
    written: &str,
    result: &str,
    types: &str,
    shapes: &str,
    extra: Binding,
) -> Result<String, String> {
    let mir = format!("fn t::f(_0: {mir_ty}) -> {result} {{ {terms} return 0:{result} }} {types}");
    let source =
        format!("public_fn t::f {{\nparameter it {written}\nresult \"{result}\"\n}}\n{shapes}");
    let interface = rattle_fixtures::interface("t", &source)?;
    let binding = Binding {
        jni: true,
        exports: BTreeMap::from([("t::f".into(), "Java_t_f".into())]),
        ..extra
    };
    let binding = kit::checked(&binding, &parse(&mir)?, &interface)?;
    let request = Request {
        binding: Some(&binding),
        interface: Some(&interface),
        ..Request::default()
    };
    kit::translate(&mir, &request, NativeOptions::new(NativeTarget::LinuxX64))
}

/// The body of the function that C calls.
fn from_c(text: &str) -> &str {
    let body = text.split(" @f(").nth(1).expect("C's own");
    body.split_once("\n}").expect("an end").0
}

/// C has a borrow as an address, a length, the address of what lent it and an epoch, by value and where a reference leads to it.
#[test]
fn a_borrow_is_the_struct_of_four() {
    let shape =
        |lines: &str| format!("public_type t::T {{\n{lines}field \"a\" \"u8\" private\n}}\n");
    let binding = || Binding {
        borrows: ["t::T".to_string()].into(),
        ..Binding::default()
    };
    let good = "type t::T { variant(non_null, usize, raw_pointer, u64) }";
    let by_value = crosses("t::T", "\"T\" \"t::T\"", good, &shape(""), binding());
    by_value.expect("by value");
    for written in ["&T", "&mut T"] {
        let written = format!("\"{written}\" \"t::T\"");
        let text = crosses("non_null", &written, good, &shape(""), binding()).expect(&written);
        // No copy: the struct is already the callee's.
        assert!(!from_c(&text).contains("alloca"), "{text}");
    }
    let four =
        "a borrow there is an address and a length, then the address of what lent it and an epoch";
    let cell = "type t::T { term t0 = u64 term t1 = core::cell::UnsafeCell<t0> variant(non_null, usize, raw_pointer, t1) }
        type core::cell::UnsafeCell<t0> { variant(t0) }";
    for (types, lines, message) in [
        (
            "type t::T { variant(non_null, usize, raw_pointer) }",
            "",
            four,
        ),
        (
            "type t::T { variant(non_null, usize, raw_pointer, u64, u64) }",
            "",
            four,
        ),
        (
            "type t::T { variant(non_null, u32, u32, raw_pointer, u64) }",
            "",
            four,
        ),
        (
            "type t::T { variant(non_null, usize, raw_pointer, f64) }",
            "",
            four,
        ),
        (
            "type t::T { variant(non_null, raw_pointer, raw_pointer, u64) }",
            "",
            four,
        ),
        (cell, "", "it may change where a `&` leads to it"),
        (good, "lifetime \"'a\"\n", "C has no generic types"),
    ] {
        for (ty, written) in [("t::T", "T"), ("non_null", "&T")] {
            let written = format!("\"{written}\" \"t::T\"");
            let error = crosses(ty, &written, types, &shape(lines), binding()).expect_err(types);
            assert!(error.contains(message), "{written}, {types}: {error}");
        }
    }
    let written = "\"&'a T\" \"t::T\"";
    let error = crosses("non_null", written, good, &shape(""), binding()).expect_err("a lifetime");
    assert!(error.contains("Leave its lifetime out"), "{error}");
}

/// C may give null for no elements, and with a length the process ends before ours gets it.
#[test]
fn no_elements_are_at_null() {
    let slice = "type core::slice::RefSlice<t0> { variant(non_null, usize) }
        type core::slice::MutSlice<t0> { variant(non_null, usize) } type t::T { variant(raw_pointer, usize, raw_pointer, u64) }
        type t::U { term t0 = t::T variant(t0) }";
    let shape = "public_type t::T {\nfield \"a\" \"u8\" private\n}\n\
        public_type t::U {\nrepr \"transparent\"\nfield \"a\" \"T\" public\n}\n";
    for (ty, written) in [
        ("u32 term t1 = core::slice::RefSlice<t0>", "\"&[u32]\""),
        ("u32 term t1 = core::slice::MutSlice<t0>", "\"&mut [u32]\""),
        ("t::T", "\"T\" \"t::T\""),
        ("t::U", "\"U\" \"t::U\""),
        ("non_null", "\"&T\" \"t::T\""),
        ("non_null", "\"&mut T\" \"t::T\""),
    ] {
        let binding = Binding {
            borrows: ["t::T".to_string()].into(),
            ..Binding::default()
        };
        let text = crosses(ty, written, slice, shape, binding).expect(written);
        let body = from_c(&text);
        let (stop, call) = (body.find("@mir2llvm_abort()"), body.find("call fastcc"));
        assert!(stop.is_some() && stop < call, "{written}: {body}");
        assert!(body.contains("icmp ne i64 "), "{written}: {body}");
        // Only the address of a slice needs one, as a borrow at null is none.
        let has_other = body.contains("inttoptr (i64 4 to ptr)");
        assert_eq!(has_other, written.contains('['), "{written}: {body}");
    }
}

/// Values arriving from C are checked before Facts::ALL can attach LLVM range
/// or nonnull metadata to their loads.
#[test]
fn c_entry_values_are_checked() {
    let bool_text =
        crosses("bool", "\"bool\"", "", "", Binding::default()).expect("a C bool parameter");
    let bool_body = from_c(&bool_text);
    assert!(bool_body.contains("load i8"), "{bool_body}");
    assert!(bool_body.contains("icmp ugt i8"), "{bool_body}");

    let reference = crosses("non_null", "\"&u32\"", "", "", Binding::default())
        .expect("a reference to a scalar");
    let reference_body = from_c(&reference);
    assert!(reference_body.contains("ptrtoint ptr"), "{reference_body}");
    assert!(reference_body.contains("and i64"), "{reference_body}");

    let slice = crosses(
        "bool term t1 = core::slice::RefSlice<t0>",
        "\"&[bool]\"",
        "type core::slice::RefSlice<t0> { variant(non_null, usize) }",
        "",
        Binding::default(),
    )
    .expect("a bool slice");
    let slice_body = from_c(&slice);
    assert!(slice_body.contains("icmp ugt i8"), "{slice_body}");
    assert!(slice_body.contains("icmp ne i64"), "{slice_body}");

    let transparent = crosses(
        "t::Flag",
        "\"Flag\" \"t::Flag\"",
        "type t::Flag { variant(bool) }",
        "public_type t::Flag {\nrepr \"transparent\"\nfield \"value\" \"bool\" public\n}\n",
        Binding::default(),
    )
    .expect("a transparent bool parameter");
    let transparent_body = from_c(&transparent);
    assert!(transparent_body.contains("load i8"), "{transparent_body}");
    assert!(
        transparent_body.contains("icmp ugt i8"),
        "{transparent_body}"
    );
}

/// JNI uses jlong for both scalar values and addresses, so it must reject
/// invalid bool encodings and missing slices before forwarding them.
#[test]
fn jni_entry_values_are_checked() {
    let bool_text = crosses_jni("bool", "", "\"bool\"", "u32", "").expect("a JNI bool");
    assert!(bool_text.contains("icmp ugt i64"), "{bool_text}");
    let result_text = crosses_jni_with_binding(
        "t2",
        "term t0 = non_null term t1 = t::Err term t2 = core::result::Result<t0, t1>",
        "\"Result<&u32, Err>\"",
        "u32",
        "type core::result::Result<t0, t1> { variant(t0) variant(t1) } type t::Err { variant() }",
        "public_type t::Err {\nfield \"set\" \"()\" private\n}\n",
        Binding::default(),
    )
    .expect("a JNI Result reference");
    assert!(result_text.contains("ptrtoint ptr"), "{result_text}");

    let slice_text = crosses_jni(
        "t1",
        "term t0 = u32 term t1 = core::slice::RefSlice<t0>",
        "\"&[u32]\"",
        "u32",
        "type core::slice::RefSlice<t0> { variant(non_null, usize) }",
    )
    .expect("a JNI slice");
    assert!(slice_text.contains("icmp eq ptr"), "{slice_text}");
    assert!(slice_text.contains("icmp ne i64"), "{slice_text}");
    assert!(
        slice_text.contains("inttoptr (i64 4 to ptr)"),
        "{slice_text}"
    );

    let borrow_text = crosses_jni_with_binding(
        "non_null",
        "",
        "\"&T\" \"t::T\"",
        "u32",
        "type t::T { variant(non_null, usize, raw_pointer, u64) }",
        "public_type t::T {\nfield \"a\" \"u8\" private\n}\n",
        Binding {
            borrows: ["t::T".into()].into(),
            ..Binding::default()
        },
    )
    .unwrap_or_else(|error| panic!("a JNI borrow: {error}"));
    let address_check = borrow_text
        .find("ptrtoint ptr")
        .expect("borrow address is checked");
    let borrow_load = borrow_text
        .find("load ptr")
        .expect("borrow fields are read");
    assert!(address_check < borrow_load, "{borrow_text}");

    for float in ["f32", "f64", "MaybeNan<f32>"] {
        let mir = match float {
            "MaybeNan<f32>" => "maybe_nan_f32",
            other => other,
        };
        let error = crosses_jni(mir, "", &format!("\"{float}\""), "u32", "").expect_err(float);
        assert!(
            error.contains("JNI has no float or MaybeNan encoding"),
            "{float}: {error}"
        );
    }
}

/// MIR has just an address for a reference, and names no more of what a function only passes on.
#[test]
fn a_reference_is_checked_by_what_the_source_says() {
    for (written, mask) in [
        ("&mut MaybeUninit<u16>", 1),
        ("&mut MaybeUninit<u32>", 3),
        ("&mut MaybeUninit<[u32; 2]>", 3),
        ("&[u16; 4]", 1),
    ] {
        let written = format!("\"{written}\"");
        let checks = [
            crosses_jni("non_null", "", &written, "u8", ""),
            translated_c("non_null", &written, "", "").map(|[it, _]| it.concat()),
        ];
        for text in checks {
            let text = text.expect(&written);
            assert!(text.contains(&format!(", {mask}\n")), "{written}: {text}");
            // C's result of JNI has one byte, and nothing else here is an address of 8.
            assert!(!text.contains(", 7\n"), "{written}: {text}");
        }
    }
    let text = crosses_jni("non_null", "", "\"&[u8; 4]\"", "u8", "").expect("four bytes");
    assert!(!text.contains("load ptr"), "{text}");
}

/// C's struct of a `bool` comes in a register, and the byte has to be looked at before it is one bit.
#[test]
fn an_import_gives_a_struct_with_a_valid_bool() {
    let mir =
        "fn \"t::extern-g\"() -> t0 { term t0 = t::Pair let _0: t0 _0 = call \"t::extern-g\"() return _0 }
        fn t::f() -> u32 { term t0 = t::Pair let _0: t0 _0 = call \"t::extern-g\"() return 0:u32 }
        type t::Pair { term t0 = u16 term t1 = bool variant(t0, t1) }";
    let shape = "public_fn t::g {\nresult \"Pair\" \"t::Pair\"\n}\npublic_fn t::f {\nresult \"u32\"\n}\n\
        public_type t::Pair {\nrepr \"C\"\nfield \"n\" \"u16\" public\nfield \"ok\" \"bool\" public\n}\n";
    let mut interface = rattle_fixtures::interface("t", shape).expect("an interface");
    let signature = interface.functions.remove("t::g").expect("it");
    interface.imports.insert("t::g".into(), signature);
    let binding = Binding {
        exports: BTreeMap::from([("t::f".to_string(), "f".to_string())]),
        imports: BTreeMap::from([("t::g".to_string(), "g".to_string())]),
        ..Binding::default()
    };
    let program = parse(mir).expect("MIR");
    let binding = kit::checked(&binding, &program, &interface).expect("a checked binding");
    for target in [
        NativeTarget::LinuxX64,
        NativeTarget::LinuxArm64,
        NativeTarget::WindowsX64,
    ] {
        let request = Request {
            binding: Some(&binding),
            interface: Some(&interface),
            ..Request::default()
        };
        let options = NativeOptions::new(target);
        let text = kit::translate(mir, &request, options).expect("C's struct");
        let own = text.split_once("@g(").expect("the call").1;
        let check = own.find("icmp ugt i8").expect("a check of the byte");
        let narrow = own.find("to i1").unwrap_or(own.len());
        assert!(check < narrow, "{target:?}: {text}");
    }
}

/// PyType_Spec uses a signed int. Every eight-byte aligned start must have room to round up.
#[test]
fn python_instance_size() {
    use mir2llvm::python::instance_size;
    for align in [1u64, 2, 4, 8, 16, 32, 64] {
        let size = 128;
        let room = instance_size(size, align).unwrap() as u64;
        for offset in (0..align).step_by(8) {
            assert!(offset.next_multiple_of(align) + size <= offset + room);
        }
        let largest = i32::MAX as u64 - 16 - (room - size);
        assert!(instance_size(largest, align).is_ok());
        assert!(instance_size(largest + 1, align).is_err());
    }
    for (size, align) in [(1, 0), (1, 3), (u64::MAX, 16)] {
        assert!(instance_size(size, align).is_err());
    }
}

/// CPython would only miss a wrong name as it loads the library.
#[test]
fn an_import_that_no_host_has_is_refused() {
    let folder = folder("cpython_models");
    let mut foreign = kit::foreign(&folder).expect("its `[c]`");
    let tables = foreign.python.take().expect("its `[c.python]`");
    let package = proof::package(&folder).expect("`just fetch` gets it");
    for (symbol, is_there) in [("PyErr_Clear", true), ("PyErr_Claer", false)] {
        let path = "cpython_raw::PyErr_Clear".to_string();
        foreign.binding.imports.insert(path, symbol.into());
        let checked = kit::checked(&foreign.binding, &package.program, &package.interface)
            .expect("a binding");
        let request = Request {
            binding: Some(&checked),
            interface: Some(&package.interface),
            ..Request::default()
        };
        let mut module = mir2llvm::translate(
            &package.program,
            &request,
            NativeOptions::new(NativeTarget::LinuxX64),
        )
        .expect("a module");
        let binding = &foreign.binding;
        let added = mir2llvm::python::add(
            &tables,
            &mut module,
            NativeTarget::LinuxX64,
            binding,
            &package,
            &foreign.host,
            Abi::Abi3,
        );
        match added {
            Ok(_) => assert!(is_there, "{symbol}"),
            Err(error) => assert!(!is_there && error.contains(symbol), "{symbol}: {error}"),
        }
    }
}

/// What `slab_node`'s module and its addon give, once `change` made its `[c]` another.
fn addon(
    host: Host,
    change: impl FnOnce(&mut Addon, &mut Binding, &mut Interface),
) -> Result<(String, BTreeSet<String>), String> {
    addon_of("slab_node", host, change)
}

/// The same of another crate.
fn addon_of(
    name: &str,
    host: Host,
    change: impl FnOnce(&mut Addon, &mut Binding, &mut Interface),
) -> Result<(String, BTreeSet<String>), String> {
    let folder = folder(name);
    let mut foreign = kit::foreign(&folder).expect("its `[c]`");
    let mut addon = foreign.node.take().expect("its `[c.node]`");
    let Package {
        program,
        mut interface,
    } = proof::package(&folder).expect("`just fetch` gets it");
    let checked = kit::checked(&foreign.binding, &program, &interface)?;
    let request = Request {
        binding: Some(&checked),
        interface: Some(&interface),
        ..Request::default()
    };
    let mut module = mir2llvm::translate(
        &program,
        &request,
        NativeOptions::new(NativeTarget::LinuxX64),
    )?;
    change(&mut addon, &mut foreign.binding, &mut interface);
    let calls = mir2llvm::node::add(
        &addon,
        &mut module,
        NativeTarget::LinuxX64,
        &foreign.binding,
        &interface,
        host,
    )?;
    Ok((module.text, calls))
}

/// A process loads one addon by names that all of them have.
#[test]
fn an_addon_names_what_its_host_calls() {
    let (text, calls) = addon(Host::Process, |_, _, _| ()).expect("an addon");
    assert!(calls.contains("napi_create_external"), "{calls:?}");
    assert!(text.contains("define ptr @napi_register_module_v1("));
    assert_eq!(
        Host::Process.entries(),
        [
            "napi_register_module_v1",
            "node_api_module_get_api_version_v1"
        ]
    );
}

/// JavaScript calls each function through the same few lines of ours, which know only one signature.
#[test]
fn an_addon_refuses_what_its_calls_do_not_fit() {
    type Change = fn(&mut Addon, &mut Binding, &mut Interface);
    fn first(addon: &mut Addon) -> &mut String {
        addon.functions.values_mut().next().expect("a function")
    }
    let cases: [(&str, Change); 10] = [
        (
            "callback signature for slab_node::types::end",
            |it, _, _| {
                *first(it) = "slab_node::types::end".into();
            },
        ),
        ("callback signature for slab_node::nothing", |it, _, _| {
            *first(it) = "slab_node::nothing".into();
        }),
        ("callback signature", |it, _, interface| {
            let own = interface.functions.get_mut(first(it)).expect("a function");
            own.is_unsafe = true;
        }),
        ("callback signature", |it, _, interface| {
            let own = interface.functions.get_mut(first(it)).expect("a function");
            own.clauses.push("requires".into());
        }),
        ("callback signature", |it, _, interface| {
            let own = interface.functions.get_mut(first(it)).expect("a function");
            // One of another call.
            let Some(Type::Reference { lifetime, .. }) =
                own.parameters.last_mut().map(|it| &mut it.ty)
            else {
                panic!("a value of JavaScript's");
            };
            *lifetime = "'static".into();
        }),
        ("finalizer signature", |it, _, _| {
            it.end = Some("slab_node::values::free".into());
        }),
        (
            "nothing drops what the values of JavaScript's have",
            |it, _, _| it.end = None,
        ),
        ("invalid Node-API function name", |it, _, _| {
            let (_, path) = it.functions.pop_first().expect("a function");
            it.functions.insert("a\"".into(), path);
        }),
        (
            "nothing is known as mir2llvm_node_nulls",
            |_, binding, _| {
                let own = binding.imports.get_mut("napi_raw::null");
                *own.expect("an import") = "mir2llvm_node_nulls".into();
            },
        ),
        ("no addon has malloc", |_, binding, _| {
            let own = binding.imports.get_mut("napi_raw::null");
            *own.expect("an import") = "malloc".into();
        }),
    ];
    for (message, change) in cases {
        let error = addon(Host::Process, change).expect_err(message);
        assert!(error.contains(message), "{message}: {error}");
    }
}

/// A thread of the pool runs an addon's work, so an addon without any asks its host for no thread.
#[test]
fn an_addon_has_threads_only_for_tasks() {
    let threads = [
        "napi_add_env_cleanup_hook",
        "napi_create_async_work",
        "napi_create_threadsafe_function",
    ];
    let (_, calls) = addon(Host::Process, |_, _, _| ()).expect("an addon");
    assert!(threads.iter().all(|it| !calls.contains(*it)), "{calls:?}");
    let (text, calls) = addon_of("tasks_node", Host::Process, |_, _, _| ()).expect("an addon");
    // Work that nobody has begun ends without its call.
    let skip =
        "@node.task.skip(ptr %work) {\n  call void @tasks_node_tasks_skip(ptr %work)\n  ret void";
    assert!(text.contains(skip), "{text}");
    assert!(threads.iter().all(|it| calls.contains(*it)), "{calls:?}");
}

/// The work and the answer cross as addresses, so each function has to know the type that the others do.
#[test]
fn an_addon_refuses_tasks_of_other_types() {
    type Change = fn(&mut Addon, &mut Binding, &mut Interface);
    fn tasks(addon: &mut Addon) -> &mut snek_manifest::Tasks {
        addon.tasks.as_mut().expect("its tasks")
    }
    let cases: [(&str, Change); 10] = [
        ("task signature for tasks_node::tasks::lose", |it, _, _| {
            tasks(it).skip = "tasks_node::tasks::lose".into();
        }),
        ("task signature for tasks_node::nothing", |it, _, _| {
            tasks(it).run = "tasks_node::nothing".into();
        }),
        ("task signature for tasks_node::tasks::lose", |it, _, _| {
            tasks(it).run = "tasks_node::tasks::lose".into();
        }),
        ("task signature for tasks_node::tasks::lose", |it, _, _| {
            tasks(it).deliver = "tasks_node::tasks::lose".into();
        }),
        ("task signature for tasks_node::tasks::run", |it, _, _| {
            tasks(it).lose = "tasks_node::tasks::run".into();
        }),
        (
            "task signature for tasks_node::tasks::run",
            |it, _, interface| {
                let own = interface.functions.get_mut(&tasks(it).run);
                own.expect("a function").is_unsafe = true;
            },
        ),
        (
            "task signature for tasks_node::tasks::deliver",
            |it, _, interface| {
                let own = interface.functions.get_mut(&tasks(it).deliver);
                own.expect("a function").clauses.push("requires".into());
            },
        ),
        (
            "task signature for tasks_node::tasks::lose",
            |it, _, interface| {
                let own = interface.functions.get_mut(&tasks(it).lose);
                own.expect("a function").result = Type::Scalar("u32".into());
            },
        ),
        (
            "tasks_node_raw::queue has another type",
            |_, _, interface| {
                let own = interface.imports.get_mut("tasks_node_raw::queue");
                own.expect("an import").parameters.pop();
            },
        ),
        ("nothing runs the work that the addon queues", |it, _, _| {
            it.tasks = None;
        }),
    ];
    for (message, change) in cases {
        let error = addon_of("tasks_node", Host::Process, change).expect_err(message);
        assert!(error.contains(message), "{message}: {error}");
    }
}

/// Slices of references are refused because their elements need a second boundary check.
#[test]
fn a_slice_of_references_to_what_one_side_knows() {
    let types = "type t::Object { variant(u64) }
        type core::slice::RefSlice<t0> { variant(non_null, usize) }";
    let shapes = "public_type t::Object {\nfield \"a\" \"u64\" private\n}\n";
    let ty = "non_null term t2 = core::slice::RefSlice<t1>";
    let error =
        to_c(ty, "\"&[&Object]\" \"t::Object\"", types, shapes).expect_err("a slice of references");
    assert!(
        error.contains("nested references are unsupported"),
        "{error}"
    );
}

#[test]
fn result_reference_parameters_are_checked() {
    let text = crosses(
        "non_null term t1 = t::Err term t2 = core::result::Result<t0, t1>",
        "\"Result<&u32, Err>\"",
        "type core::result::Result<t0, t1> { variant(t0) variant(t1) } type t::Err { variant() }",
        "public_type t::Err {\nfield \"set\" \"()\" private\n}\n",
        Binding::default(),
    )
    .expect("a Result reference parameter");
    let body = from_c(&text);
    assert!(body.contains("ptrtoint ptr"), "{body}");
    assert!(body.contains("and i64"), "{body}");
}

/// C gives a slice that may be missing as a struct, whose address is null then. It gets none of ours that way.
#[test]
fn an_import_may_give_a_slice() {
    let ty = "term t0 = non_null term t1 = bool term t2 = core::slice::RefSlice<t1> term t3 = core::option::Option<t2> term t4 = t::Err term t5 = non_null term t6 = core::result::Result<t5, t4>";
    let mir = format!(
        "fn \"t::extern-g\"(_0: non_null) -> t3 {{ {ty} let _1: t3 _1 = call \"t::extern-g\"(_0) return _1 }}
        fn \"t::extern-r\"(_0: non_null) -> t6 {{ {ty} let _1: t6 _1 = call \"t::extern-r\"(_0) return _1 }}
        fn t::f(_0: non_null) -> u32 {{ {ty}
            let _1: t3
            let _2: t6
            _1 = call \"t::extern-g\"(_0)
            _2 = call \"t::extern-r\"(_0)
            return 0:u32 }}
        fn t::h(_0: non_null) -> t3 {{ {ty} let _1: t3 _1 = call t::h(_0) return _1 }}
        type core::slice::RefSlice<t0> {{ variant(non_null, usize) }}
        type core::option::Option<t0> {{ variant() variant(t0) }}
        type core::result::Result<t0, t1> {{ variant(t0) variant(t1) }}
        type t::Err {{ variant() }}"
    );
    let shape = r#"public_fn t::g {
parameter it "&'static u8"
result "Option<&'static [bool]>"
}
public_fn t::h {
parameter it "&'static u8"
result "Option<&'static [bool]>"
}
public_fn t::r {
parameter it "&'static u8"
result "Result<&'static u32, Err>"
}
public_fn t::f {
parameter it "&'static u8"
result "u32"
}
public_type t::Err {
field "set" "()" private
}
"#;
    let mut interface = rattle_fixtures::interface("t", shape).expect("an interface");
    let make = |interface: &Interface, binding: Binding| {
        let binding = kit::checked(&binding, &parse(&mir)?, interface)?;
        let request = Request {
            binding: Some(&binding),
            interface: Some(interface),
            ..Request::default()
        };
        kit::translate(&mir, &request, NativeOptions::new(NativeTarget::LinuxX64))
    };
    let exported = Binding {
        exports: BTreeMap::from([("t::h".to_string(), "h".to_string())]),
        ..Binding::default()
    };
    let error = make(&interface, exported).expect_err("a result of ours");
    assert!(
        error.contains("only an import can return a slice"),
        "{error}"
    );
    let signature = interface.functions.remove("t::g").expect("it");
    interface.imports.insert("t::g".into(), signature);
    let signature = interface.functions.remove("t::r").expect("it");
    interface.imports.insert("t::r".into(), signature);
    let imported = Binding {
        exports: BTreeMap::from([("t::f".to_string(), "f".to_string())]),
        imports: BTreeMap::from([
            ("t::g".to_string(), "g".to_string()),
            ("t::r".to_string(), "r".to_string()),
        ]),
        ..Binding::default()
    };
    let text = make(&interface, imported).expect("C's struct");
    assert!(text.contains("declare { ptr, i64 } @g(ptr"), "{text}");
    assert!(text.contains("icmp eq ptr"), "{text}");
    assert!(text.contains("icmp ugt i8"), "{text}");
    assert!(text.contains("declare ptr @r(ptr"), "{text}");
    assert!(text.contains("ptrtoint ptr"), "{text}");
    let windows_binding = Binding {
        exports: BTreeMap::from([("t::f".to_string(), "f".to_string())]),
        imports: BTreeMap::from([
            ("t::g".to_string(), "g".to_string()),
            ("t::r".to_string(), "r".to_string()),
        ]),
        ..Binding::default()
    };
    let program = parse(&mir).expect("MIR");
    let windows_binding =
        kit::checked(&windows_binding, &program, &interface).expect("a checked binding");
    let windows = Request {
        binding: Some(&windows_binding),
        interface: Some(&interface),
        ..Request::default()
    };
    let options = NativeOptions::new(NativeTarget::WindowsX64);
    let text = kit::translate(&mir, &windows, options).expect("Windows C's struct");
    assert!(text.contains("declare void @g(ptr"), "{text}");
    let after = text
        .split_once("call void @g(")
        .expect("a Windows sret call")
        .1;
    let before_return = after.split_once("ret ").expect("the wrapper returns").0;
    assert!(before_return.contains("icmp eq ptr"), "{after}");
    assert!(before_return.contains("icmp ugt i8"), "{after}");
}

/// Mutable C-import slices are rescanned after the call, since C may write invalid element bytes.
#[test]
fn an_import_may_write_a_mut_slice() {
    let types = "term t0 = bool term t1 = core::slice::MutSlice<t0> term t2 = t1";
    let mir = format!(
        "fn \"t::extern-m\"(_0: t1) -> unit {{ {types} let _1: unit _1 = call \"t::extern-m\"(_0) return _1 }}
         fn t::f(_0: t1) -> u32 {{ {types} let _1: unit _1 = call \"t::extern-m\"(_0) return 0:u32 }}
         type core::slice::MutSlice<t0> {{ variant(non_null, usize) }}"
    );
    let shape = "public_fn t::m {\nparameter it \"&'static mut [bool]\"\nresult \"()\"\n}\n\
        public_fn t::f {\nparameter it \"&'static mut [bool]\"\nresult \"u32\"\n}\n";
    let mut interface = rattle_fixtures::interface("t", shape).expect("an interface");
    let signature = interface.functions.remove("t::m").expect("the import");
    interface.imports.insert("t::m".into(), signature);
    let binding = Binding {
        exports: BTreeMap::from([("t::f".to_string(), "f".to_string())]),
        imports: BTreeMap::from([("t::m".to_string(), "m".to_string())]),
        ..Binding::default()
    };
    let binding =
        kit::checked(&binding, &parse(&mir).expect("MIR"), &interface).expect("a checked binding");
    let request = Request {
        binding: Some(&binding),
        interface: Some(&interface),
        ..Request::default()
    };
    let text = kit::translate(&mir, &request, NativeOptions::new(NativeTarget::LinuxX64))
        .expect("the mutable slice import");
    let call = text.find("call void @m(ptr").expect("the C import call");
    assert!(text[call..].contains("icmp ugt i8"), "{text}");
    assert!(text[call..].contains("icmp ugt i64"), "{text}");
}

/// Nothing looks for null in a struct, so a slice is no field there, and no element.
#[test]
fn a_slice_is_only_a_parameter() {
    let slice = "type core::slice::RefSlice<t0> { variant(non_null, usize) }";
    for (ty, written) in [
        ("non_null", "&&[u8]"),
        ("non_null", "&[&[u8]; 2]"),
        ("u8 term t2 = core::slice::RefSlice<t1>", "&[&[u8]]"),
    ] {
        let error = to_c(ty, &format!("\"{written}\""), slice, "").expect_err(written);
        assert!(error.contains("nothing leads to one"), "{written}: {error}");
    }
    for (path, written) in [("RefSlice", "&[u8]"), ("MutSlice", "&mut [u8]")] {
        let slice = format!("type core::slice::{path}<t0> {{ variant(non_null, usize) }}");
        let within = format!("term t0 = u8 term t1 = core::slice::{path}<t0>");
        let field = format!("field \"a\" \"{written}\" public\n");
        let own = |repr: &str, rest: &str| {
            format!("public_type t::T {{\nrepr \"{repr}\"\n{rest}{field}}}\n")
        };
        let array = format!("field \"a\" \"[{written}; 2]\" public\n");
        for (types, shapes) in [
            (
                format!("type t::T {{ {within} variant(t1) }}"),
                own("C", ""),
            ),
            (
                format!("type t::T {{ {within} variant(t1) }}"),
                own("transparent", ""),
            ),
            (
                format!("type t::T {{ {within} variant(t1) tag u32 }}"),
                own("u32", "enum\nvariant \"A\" tuple\n"),
            ),
            (
                format!("type t::T {{ {within} term t2 = [t1; 2] variant(t2) }}"),
                format!("public_type t::T {{\nrepr \"C\"\n{array}}}\n"),
            ),
        ] {
            for (ty, reference) in [("t::T", "T"), ("non_null", "&T")] {
                let reference = format!("\"{reference}\" \"t::T\"");
                let types = format!("{types} {slice}");
                let error = to_c(ty, &reference, &types, &shapes).expect_err(&types);
                assert!(
                    error.contains("a slice is a parameter there"),
                    "{reference} {types} {shapes}: {error}"
                );
            }
        }
    }
}

/// An export without a binding extends what each target's C does.
#[test]
fn an_export_extends_as_its_target_does() {
    // As `clang` has it, for `bool`, `i8`, `u8`, `i16`, `u16` and a number that fills its register.
    let all = ["zeroext", "signext", "zeroext", "signext", "zeroext", ""];
    let only_bool = ["zeroext", "", "", "", "", ""];
    for target in NativeTarget::ALL {
        let expected = match target {
            NativeTarget::LinuxX64
            | NativeTarget::AndroidX64
            | NativeTarget::MacX64
            | NativeTarget::MacArm64
            | NativeTarget::IosArm64
            | NativeTarget::IosSimulatorArm64 => all,
            NativeTarget::WindowsX64 => only_bool,
            _ => [""; 6],
        };
        let types = [
            ("bool", "i1"),
            ("i8", "i8"),
            ("u8", "i8"),
            ("i16", "i16"),
            ("u16", "i16"),
            ("u32", "i32"),
        ];
        for ((ty, llvm), extension) in types.into_iter().zip(expected) {
            let mir = format!("fn t::f(_0: {ty}) -> {ty} {{ return _0 }}");
            let request = Request {
                exports: &["t::f".to_string()],
                ..Request::default()
            };
            let options = NativeOptions::new(target);
            let text = kit::translate(&mir, &request, options).expect(ty);
            let space = if extension.is_empty() { "" } else { " " };
            let result = format!("define {extension}{space}{llvm} @t_f(");
            let parameter = format!("({llvm} {extension}{space}%a0)");
            let found = text.lines().find(|it| it.contains("@t_f("));
            let found = found.expect("C's own");
            assert!(
                found.starts_with(&result) && found.contains(&parameter),
                "{target:?} {ty}: {found}"
            );
        }
    }
}

/// With `is_checked`, an amount of the width or more stops the program, before a cast could make it one that fits.
#[test]
fn a_funnel_shift_is_by_less_than_the_width() {
    let shift = "_2 = load *(_1: u32) _2 = intrinsic funnel_shl(_2, _2, _0)";
    let values = Facts {
        values: true,
        ..Facts::default()
    };
    let text = |facts, is_checked| {
        let mir =
            format!("fn t::f(_0: usize, _1: non_null) -> u32 {{ let _2: u32 {shift} return _2 }}");
        let request = Request {
            exports: &["t::f".to_string()],
            ..Request::default()
        };
        let options = NativeOptions {
            facts,
            is_checked,
            ..NativeOptions::new(NativeTarget::LinuxX64)
        };
        kit::translate(&mir, &request, options).expect(shift)
    };
    let checked = text(values, true);
    let test = checked.find("icmp ule i64 %").expect("a test of all of it");
    assert!(checked[test..].contains(", 31\n"), "{checked}");
    let places = [", 31\n", "@mir2llvm_holds(", "trunc ", "@llvm.fshl"];
    let places = places.map(|it| checked[test..].find(it).expect(it));
    assert!(places.is_sorted(), "{checked}");
    for other in [text(values, false), text(Facts::default(), true)] {
        assert!(!other.contains("icmp ule"), "{other}");
    }
}

/// C copies such a value as numbers, which have to be just as many bytes and aligned as they are.
#[test]
fn a_value_has_the_size_of_its_numbers() {
    let shape = "public_type t::T {\nderive \"Copy\"\nfield \"a\" \"u32\" private\nfield \"b\" \"u32\" private\n}\n";
    let types = "type t::T { variant(u32, u32) }";
    let made = |numbers: &str, own: Binding| {
        let binding = Binding {
            values: BTreeMap::from([("t::T".into(), numbers.into())]),
            ..own
        };
        crosses("t::T", "\"T\" \"t::T\"", types, shape, binding)
    };
    made("[u32; 2]", Binding::default()).expect("the same");
    let others = "it has 8 bytes, aligned to 4, and not those of";
    for (numbers, message) in [
        ("[u32; 1]", others),
        ("[u32; 3]", others),
        ("[u64; 1]", others),
        ("[u8; 8]", others),
        ("[u32; 0]", "is no array of numbers"),
        ("[f32; 2]", "is no array of numbers"),
        ("u64", "is no array of numbers"),
    ] {
        let error = made(numbers, Binding::default()).expect_err(numbers);
        assert!(error.contains(message), "{numbers}: {error}");
    }
    let both = Binding {
        borrows: ["t::T".to_string()].into(),
        ..Binding::default()
    };
    let error = made("[u32; 2]", both).expect_err("two ways");
    assert!(
        error.contains("t::T is a borrow, so it can't be a value too"),
        "{error}"
    );

    let non_copy = |derive: &str, fields: &str, mir_types: &str| {
        let shape = format!("public_type t::T {{\n{derive}{fields}}}\n");
        crosses(
            "t::T",
            "\"T\" \"t::T\"",
            mir_types,
            &shape,
            Binding {
                values: BTreeMap::from([("t::T".into(), "[u32; 2]".into())]),
                ..Binding::default()
            },
        )
    };
    let error = non_copy(
        "",
        "field \"a\" \"u32\" private\nfield \"b\" \"u32\" private\n",
        types,
    )
    .expect_err("a [c.values] type without Copy");
    assert!(error.contains("has to implement Copy"), "{error}");
    let cell_types =
        "type t::T { term t0 = u32 term t1 = core::cell::UnsafeCell<t0> variant(t1, t0) }
         type core::cell::UnsafeCell<t0> { variant(t0) }";
    let error = non_copy(
        "derive \"Copy\"\n",
        "field \"a\" \"UnsafeCell<u32>\" private\nfield \"b\" \"u32\" private\n",
        cell_types,
    )
    .expect_err("a [c.values] type with UnsafeCell");
    assert!(error.contains("may not contain UnsafeCell"), "{error}");

    let shape = "public_type t::T {\nderive \"Copy\"\nfield \"a\" \"Option<u64>\" private\n}\n";
    let error = crosses(
        "t::T",
        "\"T\" \"t::T\"",
        "type t::T { term t0 = u64 term t1 = core::option::Option<t0> variant(t1) } \
         type core::option::Option<t0> { variant() variant(t0) }",
        shape,
        Binding {
            values: BTreeMap::from([("t::T".into(), "[u64; 2]".into())]),
            ..Binding::default()
        },
    )
    .expect_err("a [c.values] type with an Option payload");
    assert!(
        error.contains("may not contain an enum with unchecked bit patterns"),
        "{error}"
    );

    let shape = "public_type t::Mode {\nderive \"Copy\"\nenum\nvariant \"Off\" unit\nvariant \"On\" tuple\nfield \"0\" \"bool\" private\n}\n\
public_type t::T {\nderive \"Copy\"\nfield \"mode\" \"Mode\" private\n}\n";
    let error = crosses(
        "t::T",
        "\"T\" \"t::T\"",
        "type t::Mode { variant() variant(bool) } type t::T { term t0 = t::Mode variant(t0) }",
        shape,
        Binding {
            values: BTreeMap::from([("t::T".into(), "[u8; 1]".into())]),
            ..Binding::default()
        },
    )
    .expect_err("a [c.values] type with a niche enum payload");
    assert!(
        error.contains("may not contain an enum with unchecked bit patterns"),
        "{error}"
    );
}

/// C can make an enum whose number no variant has, and no proof covers one. So each that C passes or lends is looked at first.
#[test]
fn an_enum_of_c_is_one_of_its_variants() {
    let choice = "type t::E { variant() variant() tag u32 }";
    let shape =
        "public_type t::E {\nrepr \"u32\"\nenum\nvariant \"A\" unit\nvariant \"B\" unit\n}\n";
    let within = "type t::T { term t0 = t::E variant(u32, t0) }";
    let outer =
        "public_type t::T {\nrepr \"C\"\nfield \"a\" \"u32\" public\nfield \"b\" \"E\" public\n}\n";
    let types = format!("{choice} {within}");
    let shapes = format!("{shape}{outer}");
    let is_checked = |ty: &str, written: &str| {
        let made = crosses(ty, written, &types, &shapes, Binding::default());
        let text = made.unwrap_or_else(|it| panic!("{written}: {it}"));
        let body = from_c(&text);
        let has_check = body.contains("switch i32") && body.contains("@mir2llvm_abort()");
        // What ours gets is what was looked at.
        let (check, call) = (body.find("switch i32"), body.find("call fastcc"));
        assert!(!has_check || check < call, "{written}: {body}");
        has_check
    };
    assert!(is_checked("t::E", "\"E\" \"t::E\""));
    assert!(is_checked("t::T", "\"T\" \"t::T\""));
    assert!(is_checked("non_null", "\"&T\" \"t::T\""));
    assert!(is_checked("non_null", "\"&mut E\" \"t::E\""));
    // It has no value yet, and a number needs no look.
    assert!(!is_checked("non_null", "\"&mut MaybeUninit<T>\" \"t::T\""));
    assert!(!is_checked("u32", "\"u32\""));
}

/// An import named `*` calls what its first argument leads to, so that has to be a function of C's.
#[test]
fn a_callback_is_an_opaque_type() {
    let folder = folder("lent_c");
    let binding = kit::foreign(&folder).expect("its [c]").binding;
    let Package { program, interface } = proof::package(&folder).expect("`just fetch` gets it");
    let translate = |binding: &Binding| {
        let binding = kit::checked(binding, &program, &interface)?;
        let request = Request {
            binding: Some(&binding),
            interface: Some(&interface),
            ..Request::default()
        };
        mir2llvm::translate(
            &program,
            &request,
            NativeOptions::new(NativeTarget::LinuxX64),
        )
    };
    let text = translate(&binding).expect("all of it").text;
    assert!(text.contains("call void %a0(ptr"), "it calls no argument");
    assert!(!text.contains("@*"), "it has a symbol of this name");
    let mut other = binding.clone();
    // C also has only the address of a handle, but nothing to call there.
    let function = other.opaque.take("lent_raw::calls::lent_Tally_add_then");
    other.handles.extend(function);
    let error = translate(&other).expect_err("no function");
    assert!(
        error.contains("the first argument of lent_raw::calls::lent_Tally_add_then_call has to be a `&` of an opaque type"),
        "{error}"
    );
}

fn folder(name: &str) -> PathBuf {
    let root = std::env::current_dir().expect("a folder");
    let root = root.ancestors().find(|it| it.join("snek.toml").exists());
    root.expect("the checkout").join("rattle").join(name)
}

/// A function that a crate only declares is C's, or it is refused: its proven body is a model, and none of C's.
#[test]
fn a_binding_names_what_there_is() {
    let folder = folder("c_abi_models");
    let binding = kit::foreign(&folder).expect("its [c]").binding;
    let Package { program, interface } = proof::package(&folder).expect("`just fetch` gets it");
    let translate = |change: &dyn Fn(&mut Binding)| {
        let mut binding = binding.clone();
        change(&mut binding);
        let binding = kit::checked(&binding, &program, &interface)?;
        let request = Request {
            binding: Some(&binding),
            interface: Some(&interface),
            ..Request::default()
        };
        mir2llvm::translate(
            &program,
            &request,
            NativeOptions::new(NativeTarget::LinuxX64),
        )
    };
    let text = translate(&|_| ()).expect("all of it").text;
    assert!(text.contains("call i32 @c_abi_first("), "it doesn't call C");
    assert!(!text.contains("c_abi_models"), "it has a model");

    let insert = |it: &mut BTreeMap<String, String>, path: &str, name: &str| {
        it.insert(path.into(), name.into());
    };
    for (change, message) in [
        (
            &(|it: &mut Binding| drop(it.imports.remove("c_abi_raw::first")))
                as &dyn Fn(&mut Binding),
            "c_abi_raw::extern-first: no translation for a function that its crate only declares",
        ),
        (
            &|it| insert(&mut it.imports, "c_abi::nth", "nth"),
            "c_abi::nth is both an import and an export",
        ),
        (
            &|it| {
                it.exports.remove("c_abi::nth");
                insert(&mut it.imports, "c_abi::nth", "nth");
            },
            "c_abi::nth isn't declared in an `unsafe extern \"Rattle\"`, so C's nth can't take its place",
        ),
        (
            &|it| insert(&mut it.exports, "c_abi::hidden", "hidden"),
            "c_abi::hidden isn't a public function",
        ),
        (
            &|it| insert(&mut it.exports, "c_abi::nth", "c_abi_first"),
            "two functions have the name c_abi_first in C",
        ),
        (
            &|it| insert(&mut it.exports, "c_abi::nth", "mir2llvm_nth"),
            "the name mir2llvm_nth of c_abi::nth is for the runtime",
        ),
        (
            &|it| insert(&mut it.exports, "c_abi::nth", "c-abi"),
            "C can't have the name `c-abi` of c_abi::nth",
        ),
        (
            &|it| insert(&mut it.exports, "c_abi::nth", ""),
            "C can't have the name `` of c_abi::nth",
        ),
    ] {
        let error = translate(change).expect_err(message);
        assert!(error.contains(message), "{message}: {error}");
    }
}

/// A hand-written binding exercises the direct path before any generated glue exists. Methods
/// that only borrow an existing `Cache` translate, while construction still needs the wrapper's
/// `Handle::new` operation.
#[test]
fn direct_slab_exports_stop_at_hidden_constructor() {
    let folder = folder("slab");
    let Package { program, interface } = proof::package(&folder).expect("`just fetch` gets it");
    let translate = |path: &str, mut binding: Binding| {
        binding.exports.insert(path.into(), mir2llvm::symbol(path));
        let binding = kit::checked(&binding, &program, &interface)?;
        let request = Request {
            binding: Some(&binding),
            interface: Some(&interface),
            ..Request::default()
        };
        mir2llvm::translate(
            &program,
            &request,
            NativeOptions::new(NativeTarget::LinuxX64),
        )
    };
    let handle = || Binding {
        handles: ["slab::cache::Cache".into()].into_iter().collect(),
        ..Binding::default()
    };
    let new = "slab::cache::impl-Cache::new";
    let error = translate(new, handle()).expect_err("a hidden constructor has no C layout");
    assert!(
        error.contains("a struct needs `repr(C)`, and nothing else in it"),
        "{error}"
    );
    let mut pointer = Binding::default();
    pointer.pointers.insert("slab::cache::Cache".into());
    let error = translate(new, pointer).expect_err("a hidden constructor is not one address");
    assert!(
        error.contains("it isn't one address, and nothing more"),
        "{error}"
    );
    let allocated = "slab::cache::impl-Cache::allocated";
    let module = translate(allocated, handle()).expect("a receiver method has a handle ABI");
    assert!(
        module
            .text
            .contains(&format!("@{}", mir2llvm::symbol(allocated))),
        "{}",
        module.text
    );
    let mut push = handle();
    push.values
        .insert("slab::arena::GroupId".into(), "[u64; 2]".into());
    let module = translate("slab::cache::impl-Cache::push", push)
        .expect("a receiver method can instantiate a slice borrow");
    assert!(
        module.text.contains(&format!(
            "@{}",
            mir2llvm::symbol("slab::cache::impl-Cache::push")
        )),
        "{}",
        module.text
    );
}

/// C may write to a struct that it gets by its address, which our caller may use again. LLVM copies it only for `byval`.
#[test]
fn c_gets_a_copy_of_a_large_struct() {
    let folder = folder("c_abi_models");
    let binding = kit::foreign(&folder).expect("its [c]").binding;
    let Package { program, interface } = proof::package(&folder).expect("`just fetch` gets it");
    let binding = kit::checked(&binding, &program, &interface).expect("a binding");
    for target in NativeTarget::ALL {
        let request = Request {
            binding: Some(&binding),
            interface: Some(&interface),
            ..Request::default()
        };
        let options = NativeOptions::new(target);
        let text = mir2llvm::translate(&program, &request, options)
            .expect("all of it")
            .text;
        let (before, call) = text.split_once(" @c_abi_shifted(").expect("a call");
        let (call, _) = call.split_once('\n').expect("a line");
        let body = before.rsplit_once("define ").expect("a function").1;
        let has_copy = body.contains("call void @llvm.memcpy") || call.contains("byval");
        assert!(has_copy, "{target:?}: {body}{call}");
    }
}

/// What a proof takes as given of C is in a file that someone read, with a reason for each function.
#[test]
fn each_contract_of_c_has_a_reason() {
    let folder = folder("c_abi_models");
    let binding = kit::foreign(&folder).expect("its [c]").binding;
    let interface = proof::package(&folder)
        .expect("`just fetch` gets it")
        .interface;
    let committed = proof::read(&folder.join(AXIOMS)).expect("its axioms");
    let own = tempfile::tempdir().expect("a folder");
    let check = |interface: &Interface, axioms: &str| {
        std::fs::write(own.path().join(AXIOMS), axioms).expect("a file");
        check_axioms(own.path(), &binding, interface)
    };
    check(&interface, &committed).expect("the same");

    let mut stronger = interface.clone();
    let mut lines = stronger.imports.values_mut().flat_map(|it| &mut it.source);
    let line = lines.find(|it| it.contains("ensures { (result.x"));
    let line = line.expect("a contract");
    *line = line.replacen("result.x", "result.y", 1);
    let error = check(&stronger, &committed).expect_err("another contract");
    assert!(error.contains("takes other contracts as given"), "{error}");
    let why = committed.lines().find(|it| it.starts_with("    // Why: "));
    let without = committed.replacen(&format!("{}\n", why.expect("a reason")), "", 1);
    let error = check(&interface, &without).expect_err("no reason");
    assert!(
        error.contains("no line `// Why:` comes after `axiom c_abi_raw::call"),
        "{error}"
    );
    let error = check(&interface, "").expect_err("nothing");
    assert!(error.contains("takes other contracts as given"), "{error}");

    let none = Binding::default();
    let error = check_axioms(own.path(), &none, &interface).expect_err("a file for nothing");
    assert!(error.contains("nothing is called in C"), "{error}");
}

/// LLVM has no Rust to put in the place of a crate whose bodies are only for proofs.
#[test]
fn nothing_runs_a_model_only_crate() {
    let mir = "fn c::f() -> u32 { let _0: u32 _0 = call d::g() return _0 } fn d::g() -> u32 { return 0:u32 }";
    let program = rattle_ir::parse::parse(mir).expect("MIR");
    let exports = ["c::f".to_owned()];
    let with = |model_only: &[String]| {
        let request = mir2llvm::Request {
            exports: &exports,
            model_only,
            ..Default::default()
        };
        mir2llvm::translate(
            &program,
            &request,
            NativeOptions::new(NativeTarget::LinuxX64),
        )
        .map(|_| ())
    };
    assert_eq!(with(&["e".to_owned()]), Ok(()));
    let error = with(&["d".to_owned()]).expect_err("a model");
    assert!(error.contains("`d` is `model-only`"), "{error}");
}

/// `boundary` has two crates that modules of Rust stand in for, and closures of Rust's as parameters.
#[test]
fn rust_is_refused_by_name() {
    let folder = folder("boundary");
    let own = kit::Crate::read(&folder).expect("its files");
    for (export, message) in [
        (
            "cases::count_if",
            "the callback `&mut (dyn FnMut(u8) -> bool",
        ),
        ("values::chosen", "the callback `&mut (dyn FnMut(Sample,"),
        ("values::piped", "the callback `&mut (dyn FnMut(Vec<u8>)"),
        ("values::sent", "the callback `&(dyn Fn(Message,"),
        (
            "cases::remaining",
            "`clock`, which a module of Rust stands in for",
        ),
        (
            "values::coded",
            "`codec`, which a module of Rust stands in for",
        ),
    ] {
        let export = [format!("boundary::{export}")];
        let error = own.translate(&export, &NativeOptions::new(NativeTarget::LinuxX64));
        let error = error.expect_err("it needs Rust");
        let expected = format!("no translation for {message}");
        assert!(error.contains(&expected), "{export:?}: {error}");
    }
}

/// `check.rs` stops what never ends, and says so. It takes nothing that a mistake did for its answer then.
#[test]
fn what_hangs_is_stopped() {
    let mut endless = std::process::Command::new("sleep");
    let limit = std::time::Duration::from_millis(20);
    let error = kit::tools::run_within(endless.arg("600"), limit);
    assert!(error.expect_err("it never ends").contains("it hangs"));
}

/// Cargo gives rustc's errors as JSON on standard output, which nobody else would show.
#[test]
fn a_failed_command_says_what_rustc_did() {
    let mut failing = std::process::Command::new("sh");
    let line = r#"{"reason":"compiler-message","message":{"rendered":"error[E0463]: no core"}}"#;
    failing.args([
        "-c",
        "echo \"$0\"; echo '{\"reason\":\"other\"}'; exit 1",
        line,
    ]);
    let limit = std::time::Duration::from_secs(60);
    let error = kit::tools::run_within(&mut failing, limit).expect_err("it fails");
    assert!(error.contains("error[E0463]: no core"), "{error}");
    assert!(!error.ends_with("\"other\"}\n"), "{error}");
}

/// An address changes by a `usize`, and LLVM changes only numbers. Nothing else fits, as in Rattle.
#[test]
fn an_atomic_address_changes_by_bytes() {
    let of = |ty: &str, operand: &str| {
        let statement =
            format!("_1 = intrinsic fetch.add.wrapping.acquire_release<{ty}>(_1, {operand})");
        translate(&statement, Facts::ALL)
    };
    let text = of("raw_pointer", "_0").expect("a `usize`");
    let update = text
        .lines()
        .find_map(|it| it.trim().split_once(" = atomicrmw "));
    let (old, update) = update.expect("one step");
    assert!(
        update.starts_with("add ptr ") && update.ends_with(", i64 %a0 acq_rel"),
        "{update}"
    );
    assert!(
        text.contains(&format!("inttoptr i64 {old} to ptr")),
        "{text}"
    );
    for (ty, operand) in [
        ("raw_pointer", "_1"),
        ("raw_pointer", "1:u32"),
        ("non_null", "_0"),
        ("non_null", "_1"),
        ("usize", "_1"),
    ] {
        of(ty, operand).expect_err("another type");
    }
}

/// All ways of a `dyn` are in one function, and one of them reads a constant into a register of its own.
#[test]
fn the_ways_of_a_dyn_share_no_register() {
    let request = Request {
        exports: &["small::through".to_string()],
        ..Request::default()
    };
    for has_debug in [false, true] {
        let options = NativeOptions {
            has_debug,
            ..NativeOptions::new(NativeTarget::LinuxX64)
        };
        let text = kit::translate(include_str!("small.mir"), &request, options).expect("a `dyn`");
        let dispatches: Vec<&str> = text
            .split("\n; a `dyn` of ")
            .skip(1)
            .filter_map(|it| it.split("\n}\n").next())
            .collect();
        assert_eq!(dispatches.len(), 2, "{text}");
        for it in dispatches {
            assert_eq!(it.matches("\ntable").count(), 2, "{it}");
            let set = it.lines().filter_map(|it| it.trim().split_once(" = "));
            let set: Vec<&str> = set.map(|it| it.0).collect();
            // The table's number, and a result for each way.
            assert_eq!(set.len(), 3, "{it}");
            assert_eq!(BTreeSet::from_iter(&set).len(), 3, "{it}");
            // Each has a place for debuggers, or none has.
            let own = it.lines().filter(|it| it.starts_with("  "));
            assert!(
                own.clone().all(|it| it.contains(", !dbg !") == has_debug),
                "{it}"
            );
        }
    }
}

/// A library has `mir2llvm_wide` only for what LLVM can call of it.
#[test]
fn only_some_of_128_bits_calls_wide() {
    let needs = |ty: &str, statement: &str| {
        let mir = format!(
            "fn t::f(_0: non_null) -> u32 {{ let _1: {ty} let _2: f64 let _3: u64
             _1 = load *(_0: {ty}) _2 = load *(_0: f64) _3 = load *(_0: u64) {statement} return 0:u32 }}"
        );
        let request = Request {
            exports: &["t::f".to_string()],
            ..Request::default()
        };
        let made = kit::module(&mir, &request, NativeOptions::new(NativeTarget::LinuxX64));
        made.unwrap_or_else(|it| panic!("{ty} {statement}: {it}"))
            .needs_wide
    };
    for ty in ["u128", "i128"] {
        for statement in [
            "_1 = div.strict T _1, _1",
            "_1 = rem.wrapping T _1, _1",
            "_2 = rounding_cast.strict T -> f64 _1",
        ] {
            assert!(needs(ty, &statement.replace('T', ty)), "{ty} {statement}");
        }
        for statement in [
            "_1 = add.wrapping T _1, _1",
            "_1 = shl.wrapping T _1, 1:u32",
            "_3 = div.strict u64 _3, _3",
            "_2 = rounding_cast.strict u64 -> f64 _3",
        ] {
            assert!(!needs(ty, &statement.replace('T', ty)), "{ty} {statement}");
        }
    }
}

/// `rint` rounds as the thread does. Where a processor lacks the instruction, a library brings what LLVM calls.
#[test]
fn a_half_goes_to_the_even_one() {
    let made = |way: &str, target: NativeTarget| {
        let mir = format!(
            "fn t::f(_0: non_null) -> u32 {{ let _1: f64 _1 = load *(_0: f64)
             _1 = to_whole.strict.{way} f64 _1 store *(_0: f64) = _1 return 0:u32 }}"
        );
        let request = Request {
            exports: &["t::f".to_string()],
            ..Request::default()
        };
        let options = NativeOptions::new(target);
        kit::module(&mir, &request, options).expect("it has a translation")
    };
    for (target, needs_wide) in [
        (NativeTarget::WindowsX64, true),
        (NativeTarget::AndroidArm64, false),
    ] {
        let own = made("ties_even", target);
        assert!(own.text.contains("@llvm.roundeven.f64("), "{}", own.text);
        assert_eq!(own.needs_wide, needs_wide);
        assert!(!made("ties_away", target).needs_wide);
    }
}

/// A function of vectors, with what it says of those that go lane by lane.
fn vectors(
    statement: &str,
    lines: Option<&Lines>,
    options: NativeOptions,
) -> (String, Vec<String>) {
    let mir = format!(
        "fn t::f(_0: non_null) -> u32 {{
           term t0 = simd [u8; 16] term t1 = simd [u8; 8] term t2 = simd [f32; 4] term t3 = simd [u32; 4]
           let _1: t0 let _2: t1 let _3: t2 let _4: t3 let _5: f32 let _6: u32
           _1 = load *(_0: t0) _2 = load *(_0: t1) _3 = load *(_0: t2) _4 = load *(_0: t3)
           block {{ {statement} }}
           return 0:u32
         }}"
    );
    let request = Request {
        exports: &["t::f".to_string()],
        lines,
        ..Request::default()
    };
    let made = kit::module(&mir, &request, options).expect(statement);
    let all = made.scalarized.iter().map(|it| it.to_string()).collect();
    (made.text, all)
}

/// The report says which operation, where, and why, and changes no code.
#[test]
fn what_goes_lane_by_lane_is_reported() {
    let written = Written {
        file: "rattle/t/src/lib.rt".into(),
        line: Some(1),
        statements: vec![None, None, None, None, None, Some(12)],
        ..Written::default()
    };
    let lines = Lines([("t::f".to_string(), written)].into());
    let swizzle = "_1 = vector swizzle _1, _1";
    for (target, statement, expected) in [
        (
            NativeTarget::LinuxX64,
            swizzle,
            Some("swizzle of 16 x u8: the processor may lack `ssse3`"),
        ),
        (
            NativeTarget::LinuxX64,
            "_2 = vector swizzle _1, _2",
            Some("swizzle of 8 x u8: `pshufb` looks up 16 bytes in 16, and these are 8 in 16"),
        ),
        (
            NativeTarget::LinuxArm64,
            "_1 = vector swizzle _2, _1",
            Some("swizzle of 16 x u8: Arm looks up 8 or 16 bytes in 16, and these are 16 in 8"),
        ),
        (
            NativeTarget::LinuxArm64,
            "_5 = vector fold add.any_nan 0:f32, _3",
            Some("fold Add(AnyNan) of 4 x f32: no reduction"),
        ),
        (
            NativeTarget::LinuxArm64,
            "_1 = vector shuffle _1, _2, [0, 1, 2, 3, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23]",
            Some("shuffle of 16 x u8: the vectors have 16 and 8 lanes"),
        ),
        (NativeTarget::LinuxArm64, swizzle, None),
        (NativeTarget::LinuxArm64, "_2 = vector swizzle _1, _2", None),
        (
            NativeTarget::LinuxX64,
            "_6 = vector fold add.wrapping 0:u32, _4",
            None,
        ),
    ] {
        let of = |has_simd_report, lines| {
            let options = NativeOptions {
                has_simd_report,
                ..NativeOptions::new(target)
            };
            vectors(statement, lines, options)
        };
        let (text, none) = of(false, Some(&lines));
        assert!(none.is_empty(), "nobody asked: {none:?}");
        for (lines, place) in [(None, ""), (Some(&lines), " (rattle/t/src/lib.rt:12)")] {
            let (own, all) = of(true, lines);
            assert_eq!(own, text, "{statement}");
            match (expected, &all[..]) {
                (None, []) => {}
                (Some(it), [only]) => {
                    let start = format!("t::f statement 5{place}: {it}");
                    assert!(only.starts_with(&start), "{only}, and not {start}");
                }
                _ => panic!("{statement}: {all:?}"),
            }
        }
    }
}

/// LLVM's names for a processor say what it has, and so do features, of which the last counts. The attributes say the same to LLVM.
#[test]
fn a_lookup_is_one_instruction_where_there_is_one() {
    for (cpu, features, has, told) in [
        ("", "", false, ""),
        ("x86-64", "", false, ""),
        ("nocona", "", false, ""),
        ("x86-64-v2", "", true, ""),
        ("haswell", "", true, ""),
        ("skylake", "", true, ""),
        ("znver4", "", true, ""),
        ("haswell", "-ssse3", false, "-ssse3"),
        ("haswell", "-sse3", false, "-sse3"),
        ("haswell", "-avx2", true, "-avx2"),
        ("", "+ssse3", true, "+ssse3"),
        ("x86-64", "+avx2", true, "+avx2"),
        ("", "+sse3", false, "+sse3"),
        ("", "+avx2,-ssse3", false, "+sse3"),
        ("", "-ssse3,+avx2", true, "+avx2"),
    ] {
        let machine = Machine::parse(NativeTarget::LinuxX64, cpu, features).expect("a processor");
        let options = NativeOptions::new(machine);
        let (text, _) = vectors("_1 = vector swizzle _1, _1", None, options);
        let own = text.contains("@llvm.x86.ssse3.pshuf.b.128(");
        assert_eq!(own, has, "{cpu} {features}");
        // LLVM has to know it too, or it has no such instruction.
        let attribute = format!("\"target-features\"=\"{told}\"");
        assert_eq!(text.contains(&attribute), !told.is_empty(), "{text}");
        assert_eq!(text.contains("\"target-features\""), !told.is_empty());
    }
}

/// Without `pshufb` such a lookup goes lane by lane. An old Pentium 4 has none, and neither has a name that nobody knows.
#[test]
fn a_processor_that_nobody_listed_gets_no_text() {
    for cpu in ["prescott", "a\"b", "pentium4", "native"] {
        let error = Machine::parse(NativeTarget::LinuxX64, cpu, "").expect_err(cpu);
        assert!(error.contains(&format!("is called `{cpu}`")), "{error}");
    }
    for features in ["ssse3", "+ssse3,", "+a\"b", "+sha2", "+neon"] {
        Machine::parse(NativeTarget::LinuxX64, "", features).expect_err(features);
    }
}

/// LLVM calls `__fixdfti` and the like, or `__muloti4`, for these. The helpers have neither, so they would be the host's.
#[test]
fn what_would_call_an_unproven_helper_is_refused() {
    let made = |statement: &str, target: NativeTarget, is_checked: bool| {
        let mir = format!(
            "fn t::f(_0: non_null) -> u32 {{ let _1: u128 let _2: i128 let _3: f32 let _4: f64
             _1 = load *(_0: u128) _2 = load *(_0: i128) _3 = load *(_0: f32) _4 = load *(_0: f64)
             {statement} store *(_0: u128) = _1 store *(_0: i128) = _2 return 0:u32 }}"
        );
        let request = Request {
            exports: &["t::f".to_string()],
            ..Request::default()
        };
        let options = NativeOptions {
            facts: Facts::ALL,
            is_checked,
            ..NativeOptions::new(target)
        };
        kit::translate(&mir, &request, options)
    };
    for target in NativeTarget::ALL {
        for (float, local) in [("f32", "_3"), ("f64", "_4")] {
            for (integer, to) in [("u128", "_1"), ("i128", "_2")] {
                for kind in ["saturating_cast", "truncating_cast"] {
                    let statement = format!("{to} = {kind} {float} -> {integer} {local}");
                    let error = made(&statement, target, false).expect_err(&statement);
                    let wanted = format!("from a float to 128 bits on {}", target.name());
                    assert!(error.contains(&wanted), "{statement}: {error}");
                }
            }
        }
        let error = made("_2 = mul.saturating i128 _2, _2", target, false).expect_err("saturates");
        assert!(error.contains("`__muloti4`"), "{error}");
        let error = made("_2 = mul.strict i128 _2, _2", target, true).expect_err("is tested");
        assert!(error.contains("`__muloti4`"), "{error}");
        for statement in [
            "_2 = mul.wrapping i128 _2, _2",
            "_2 = mul.strict i128 _2, _2",
            "_1 = mul.saturating u128 _1, _1",
        ] {
            made(statement, target, false).expect(statement);
        }
    }
}

#[test]
fn shipped_runtime_packages_match_proven_hashes() {
    for (hashes, package) in [
        (
            include_str!("../../rattle/mir2llvm_wide/mir/rpkg.sha256"),
            include_bytes!("../src/mir2llvm_wide.rpkg.json").as_slice(),
        ),
        (
            include_str!("../../rattle/mir2llvm_wasm_rt/mir/rpkg.sha256"),
            include_bytes!("../src/mir2llvm_wasm_rt.rpkg.json").as_slice(),
        ),
    ] {
        let expected = hashes
            .lines()
            .find_map(|line| line.strip_suffix("  rpkg.json"))
            .expect("the proven package hash names rpkg.json");
        assert_eq!(
            proof::hash_of(package),
            expected,
            "embedded runtime package drifted"
        );
    }
}

#[test]
fn bit_operations_require_explicit_features() {
    let exports = ["rounds", "schedule", "wide", "deposit", "extract_bits"].map(String::from);
    let request = Request {
        exports: &exports,
        ..Request::default()
    };
    for (target, enable, disable, calls) in [
        (
            NativeTarget::LinuxX64,
            "+sha,+pclmulqdq,+bmi2",
            "-sha,-pclmul,-bmi2",
            &[
                "x86.sha256rnds2",
                "x86.sha256msg1",
                "x86.sha256msg2",
                "x86.pclmulqdq",
                "x86.bmi.pdep",
                "x86.bmi.pext",
            ][..],
        ),
        (
            NativeTarget::LinuxArm64,
            "+sha2,+pmull",
            "-sha2,-aes",
            &[
                "aarch64.crypto.sha256h(",
                "aarch64.crypto.sha256h2",
                "aarch64.crypto.sha256su0",
                "aarch64.crypto.sha256su1",
                "aarch64.neon.pmull64",
            ][..],
        ),
    ] {
        for features in ["", enable, &format!("{enable},{disable}")] {
            let machine = Machine::parse(target, "", features).expect("a processor");
            let options = NativeOptions::new(machine);
            let text = kit::translate(include_str!("bits.mir"), &request, options).expect("bits");
            for call in calls {
                assert_eq!(
                    text.contains(&format!("@llvm.{call}")),
                    features == enable,
                    "{call} for {options:?}"
                );
            }
        }
    }
}

#[test]
fn malformed_bit_operations_are_refused_by_both_translators() {
    for (path, before, after, name) in [
        (
            "rounds",
            "sha256_rounds _2, _3",
            "sha256_rounds _2, _2",
            "sha256_rounds",
        ),
        ("schedule", "[u32; 16]", "[i32; 16]", "sha256_schedule"),
        (
            "wide",
            "variant(u64, u64)",
            "variant(i64, u64)",
            "WideningCarrylessMul",
        ),
        (
            "wide",
            "variant(u64, u64)",
            "variant(u64)",
            "WideningCarrylessMul",
        ),
        (
            "wide",
            "wide(_0: u64, _1: u64",
            "wide(_0: u64, _1: i64",
            "WideningCarrylessMul",
        ),
    ] {
        let text = include_str!("bits.mir").replace(before, after);
        let program = parse(&text).expect("parsed");
        let exports = &[path.to_owned()];
        let request = Request {
            exports,
            ..Request::default()
        };
        let rust = mir2rs::translate_for_testing(&program, exports).expect_err("Rust");
        let llvm = mir2llvm::translate(
            &program,
            &request,
            NativeOptions::new(NativeTarget::LinuxX64),
        )
        .expect_err("LLVM");
        assert!(rust.contains(name), "{rust}");
        assert!(llvm.contains(name), "{llvm}");
    }
}

/// A processor for x86-64 and one for ARM64, each with a change to its features.
const OTHER: [(&str, &str); 2] = [("x86-64-v2", "+sha"), ("apple-m1", "-aes")];

fn other(target: NativeTarget) -> Machine {
    let (cpu, features) = OTHER[usize::from(target.is_arm())];
    Machine::parse(target, cpu, features).expect("a processor")
}

/// LLVM calls each helper by its own name and convention, and a linker takes one of several.
#[test]
fn wide_helpers_are_what_llvm_calls() {
    let named = |it: &str| it.split(['@', '(']).nth(1).map(str::to_owned);
    for target in NativeTarget::ALL {
        let options = NativeOptions {
            is_sanitized: true,
            has_debug: true,
            ..NativeOptions::new(other(target))
        };
        let (cpu, feature) = OTHER[usize::from(target.is_arm())];
        for options in [NativeOptions::new(target), options] {
            let module = mir2llvm::wide(options).expect("the helpers");
            assert!(!module.needs_wide);
            let text = module.text;
            let defined = text.lines().filter(|it| it.starts_with("define "));
            let (own, shown): (Vec<&str>, Vec<&str>) =
                defined.partition(|it| it.starts_with("define internal fastcc "));
            assert!(
                own.len() >= 10 && own.iter().all(|it| it.contains(" #0")),
                "{own:?}"
            );
            let names: Vec<_> = shown.iter().filter_map(|it| named(it)).collect();
            let expected = [
                "__udivti3",
                "__umodti3",
                "__divti3",
                "__modti3",
                "__floatuntidf",
                "__floatuntisf",
                "__floattidf",
                "__floattisf",
                "roundeven",
                "roundevenf",
            ];
            assert_eq!(names, expected, "{}", target.name());
            for (it, name) in shown.iter().zip(expected) {
                assert!(it.starts_with("define linkonce_odr hidden "), "{it}");
                assert!(it.contains(") #0"), "{it}");
                assert_eq!(it.contains(") #0 comdat "), target.is_windows(), "{it}");
                let group = format!("\n${name} = comdat any\n");
                assert_eq!(text.contains(&group), target.is_windows(), "{group}");
                let by_address = target == NativeTarget::WindowsX64 && name.starts_with("__");
                assert_eq!(it.contains("(ptr %a0"), by_address, "{it}");
            }
            // Four conversions take one wide integer by address, and four divisions or remainders take two.
            let loads = text.matches("load i128, ptr %a").count();
            assert_eq!(
                loads,
                if target == NativeTarget::WindowsX64 {
                    12
                } else {
                    0
                }
            );
            let aligned = text.lines().filter(|it| it.contains("load i128, ptr %a"));
            assert!(aligned.clone().all(|it| it.contains(", align 8")), "{text}");
            if options.has_debug {
                let attributes = text.lines().find(|it| it.starts_with("attributes #0"));
                for it in [
                    "nounwind",
                    &format!("\"target-cpu\"=\"{cpu}\""),
                    &format!("\"target-features\"=\"{feature}\""),
                    "sanitize_address",
                    &match target.frame_pointer() {
                        Some(it) => format!(" uwtable \"frame-pointer\"=\"{it}\""),
                        None => " uwtable".into(),
                    },
                ] {
                    assert!(
                        attributes.is_some_and(|all| all.contains(it)),
                        "{it}: {attributes:?}"
                    );
                }
            }
        }
    }
}

/// With debug information the names are the paths, and one without a `::` could be C's.
#[test]
fn a_path_is_never_a_name_of_c() {
    let mir = "fn main(_0: u32) -> u32 { let _1: u32 _1 = call abort(_0) _1 = call c::abort(_1) return _1 }
        fn abort(_0: u32) -> u32 { return _0 } fn c::abort(_0: u32) -> u32 { return _0 }";
    let request = Request {
        exports: &["main".to_string()],
        ..Request::default()
    };
    let options = NativeOptions {
        has_debug: true,
        ..NativeOptions::new(NativeTarget::LinuxX64)
    };
    let text = kit::translate(mir, &request, options).expect("a translation");
    for name in ["\"::main\"", "\"::abort\"", "\"c::abort\""] {
        assert!(
            text.contains(&format!("define internal fastcc i32 @{name}(")),
            "{name}: {text}"
        );
    }
    assert_eq!(text.matches("@main(").count(), 1, "{text}");
    for name in ["\"main\"", "\"abort\"", "abort"] {
        assert!(!text.contains(&format!("@{name}(")), "{name}: {text}");
    }
    // Debuggers still show the path.
    assert!(text.contains("DISubprogram(name: \"abort\""), "{text}");
}

/// LLVM's own functions want as many lanes in each operand.
#[test]
fn intrinsics_with_other_lanes_are_refused() {
    let translate = |statement: &str| {
        let mir = format!(
            "fn t::f(_0: non_null) -> u32 {{
               term t0 = simd [u32; 4] term t1 = simd [bool; 4] term t2 = t::Lanes term t3 = t::One
               let _1: t0 let _2: u32 let _3: bool let _4: t1 let _5: t2 let _6: t3
               _1 = load *(_0: t0) _2 = load *(_0: u32) _3 = load *(_0: bool) {statement} return 0:u32
             }}
             type t::Lanes {{ term t0 = simd [u32; 4] term t1 = simd [bool; 4] variant(t0, t1) }}
             type t::One {{ variant(u32, bool) }}"
        );
        let request = Request {
            exports: &["t::f".to_string()],
            ..Request::default()
        };
        kit::translate(&mir, &request, NativeOptions::new(NativeTarget::LinuxX64))
    };
    for (name, refused, taken) in [
        (
            "FunnelShl",
            "_1 = intrinsic funnel_shl(_1, _1, _2)",
            "_1 = intrinsic funnel_shl(_1, _1, _1)",
        ),
        (
            "FunnelShr",
            "_2 = intrinsic funnel_shr(_2, _2, _1)",
            "_2 = intrinsic funnel_shr(_2, _2, _2)",
        ),
        (
            "OverflowingAdd",
            "_5 = intrinsic overflowing_add<t2>(_1, _1, _3)",
            "_6 = intrinsic overflowing_add<t3>(_2, _2, _3)",
        ),
        (
            "OverflowingSub",
            "_5 = intrinsic overflowing_sub<t2>(_1, _1, _3)",
            "_6 = intrinsic overflowing_sub<t3>(_2, _2, _3)",
        ),
        (
            "OverflowingMul",
            "_6 = intrinsic overflowing_mul<t3>(_2, _2, _3)",
            "_6 = intrinsic overflowing_mul<t3>(_2, _2)",
        ),
    ] {
        let error = translate(refused).expect_err(refused);
        assert!(
            error.contains(name) && error.contains("has other operands"),
            "{error}"
        );
        translate(taken).expect(taken);
    }
}

/// `ios.py` needs an iPhone, but not what it picks.
#[test]
fn an_iphone_gets_the_right_profile() {
    let folder = std::path::Path::new("tests/programs");
    let output = std::process::Command::new("python3")
        .args(["-B", "ios_test.py"])
        .current_dir(folder)
        .output()
        .expect("python3");
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{errors}");
}
