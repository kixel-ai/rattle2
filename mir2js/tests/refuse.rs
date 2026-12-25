//! That each construct with no translation is refused, by name. `crates.rs` has what our crates have of them.

mod run;

use mir2js::{Exports, Source};

/// Puts a statement in a function with a few locals, and translates it.
fn translate(statement: &str) -> Result<(), String> {
    let mir = format!(
        "fn f(_0: usize, _1: non_null, _2: u32) -> usize {{
             term t0 = A::Pair term t1 = [u8; 4] term t2 = A::Choice term t3 = usize term t4 = js_std::Object
             term t5 = simd [u8; 16] term t6 = simd [u8; 64] term t7 = simd [u64; 4]
             let _3: bool let _4: t0 let _5: f32 let _6: non_null let _7: unit let _8: raw_pointer let _9: t1 let _10: u8
             let _11: t2 let _12: maybe_nan_f32 let _13: u64 let _14: u128 let _15: t4 let _16: i8
             let _17: t5 let _18: t6 let _19: t7
             {statement} return _0
         }}
         fn g(_0: usize) -> usize {{ return _0 }}
         type A::Pair {{ variant(u8, u32) }}
         type A::Choice {{ variant() variant(u32) }}
         type js_std::Object {{ variant(u32) }}
         thread_local A::KEPT: usize {{ }}"
    );
    mir2js::translate(&mir, &["f"], false).map(|_| ())
}

#[track_caller]
fn refuse(all: &[(&str, &str)]) {
    let mut wrong = Vec::new();
    for (statement, message) in all {
        match translate(statement) {
            Err(error) if error.contains(message) => {}
            other => wrong.push(format!("{statement}: {other:?}, not {message}")),
        }
    }
    assert!(
        wrong.is_empty(),
        "{}",
        wrong.join(
            "
"
        )
    );
}

#[test]
fn constructs_without_a_rule() {
    for it in [
        "_2 = load *(_1: t0).0.1",
        "_10 = load *(_1: u8)",
        "_2 = load *(_1: u32).unaligned",
        "_10 = load *(_1: u8) _7 = bulk copy_bytes(_1, _1, _0)",
        "_0 = call g(_0)",
        "_9 = construct t1.0(_10, _10, _10, _10)",
        "_10 = load *(_1: u8) _16 = bulk compare_bytes(_1, _1, _0)",
        "_17 = vector each_lane bit_and u8 _17, _10",
        "_13 = vector to_bitmask _17",
    ] {
        if let Err(error) = translate(it) {
            panic!("{it}: {error}");
        }
    }

    refuse(&[
        // Vectors.
        ("_10 = vector other gather", "`vector gather`"),
        (
            "_17 = vector select top_bits _17, _17, _17",
            "a vector's `Select`",
        ),
        ("_10 = vector fold bit_and _10, _17", "a vector's `Fold`"),
        ("_17 = vector swizzle _17, _17", "a vector's `Swizzle`"),
        (
            "_17 = vector shuffle _17, _17, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]",
            "a vector's `Shuffle`",
        ),
        (
            "_13 = vector to_bitmask _18",
            "a mask of more than 32 lanes",
        ),
        ("_13 = vector to_bitmask _19", "a mask of such lanes"),
        (
            "_17 = vector each_lane bit_and u8 _17, _18",
            "other numbers of lanes",
        ),
        // A `dyn`, and functions as values.
        (
            "_0 = call method table(_8).1.A::Named.0(_0)",
            "a call through a `dyn`",
        ),
        (
            "_0 = read_constant table(_8).1.A::Named.0",
            "a constant of a `dyn`",
        ),
        ("_0 = call indirect _1(_0)", "a call through a pointer"),
        ("_1 = function_pointer g", "a pointer to a function"),
        // What only threads need.
        (
            "_1 = thread_local_pointer A::KEPT",
            "the thread local A::KEPT",
        ),
        (
            "_7 = intrinsic fence.seq_cst()",
            "`intrinsic fence.seq_cst`",
        ),
        ("_7 = intrinsic wait(_1, _2)", "the intrinsic `Wait`"),
        ("_7 = intrinsic wake(_1)", "the intrinsic `Wake`"),
        ("_7 = intrinsic spin_loop()", "the intrinsic `SpinLoop`"),
        // Foreign code has only a number from `mirtext`.
        ("_0 = call #7d1(_0)", "a call of foreign code"),
        ("_7 = intrinsic made_up.u32(_2)", "`intrinsic made_up"),
        (r#"_0 = intrinsic system_call.exit(_0)"#, "exit"),
        // What the slots of a block don't say.
        (
            "_2 = load *(_1: u32) _16 = bulk compare_bytes(_1, _1, _0)",
            "a comparison but of bytes",
        ),
        (
            "with_storage _6: t0 { _2 = load *(_1: u32) _3 = eq non_null _1, _6 }",
            "a comparison of pointers to two types",
        ),
        (
            "_0 = intrinsic transmute<non_null, usize>(_1)",
            "from non_null to usize",
        ),
        (
            "_1 = intrinsic transmute<usize, non_null>(_0)",
            "from usize to non_null",
        ),
        (
            "_2 = load *(_1: u32).further(_0).unaligned",
            "a part of an unaligned place",
        ),
        (
            "_6 = address_of *(_1: u32).unaligned",
            "the address of an unaligned place",
        ),
        // JavaScript may change the bits of a NaN.
        (
            "_12 = intrinsic transmute<u32, maybe_nan_f32>(_2)",
            "from u32 to maybe_nan_f32",
        ),
        ("_5 = 2143289345:f32", "a NaN with bits of its own"),
    ]);
}

/// Two types in one block of memory, of which one isn't as the slots are.
#[test]
fn memory_of_two_types() {
    refuse(&[
        (
            "_10 = 1:u8 with_storage _6: t0 { _2 = load *(_6: t0).0.1 _13 = load *(_6: u64) }",
            "a pointer leads to two types, (u8, u32) and u64",
        ),
        (
            "_7 = bulk copy_bytes(_1, _1, _0)",
            "a size of memory that nothing says the type of",
        ),
        (
            "with_storage _6: t0 { _7 = bulk fill_bytes(_6, _10, 8:usize) }",
            "a fill but of bytes",
        ),
        // Steps by the first field, as a pointer to a byte would take them.
        (
            "with_storage _6: t0 { _10 = load *(_6: u8).further(_0) }",
            "a pointer to (u8, u32) goes on by u8",
        ),
        (
            "with_storage _6: t0 { _2 = load *(_6: u32).unaligned }",
            "a pointer to (u8, u32) goes on by u8",
        ),
        (
            "_10 = load *(_1: u8).further(_0) _4 = load *(_1: t0)",
            "a pointer leads to two types",
        ),
    ]);
}

/// A value of JavaScript's own, whose number is only there for Rattle's interpreter.
#[test]
fn what_is_in_an_object() {
    if let Err(error) =
        translate("with_storage _6: t4 { store *(_6: t4) = _15 _15 = load *(_6: t4) }")
    {
        panic!("{error}");
    }
    let message = "no translation for what is in a js_std::Object";
    refuse(&[
        ("_15 = construct t4.0(_2)", message),
        ("_2 = extract _15.0.0", message),
        ("with_storage _6: t4 { _2 = load *(_6: t4).0.0 }", message),
        ("with_storage _6: t4 { store *(_6: t4).0.0 = _2 }", message),
        (
            "with_storage _6: t4 { _2 = load *(_6: u32) }",
            "a pointer leads to two types",
        ),
        (
            "_2 = intrinsic transmute<t4, u32>(_15)",
            "from js_std::Object to u32",
        ),
        ("_3 = eq t4 _15, _15", message),
    ]);
}

#[test]
fn operators_without_a_rule() {
    refuse(&[
        ("_2 = neg u32 _2", "the operator `Neg` on `u32`"),
        (
            "_3 = add.wrapping bool _3, _3",
            "the operator `Add(Wrapping)` on `bool`",
        ),
        (
            "_2 = add.any_nan u32 _2, _2",
            "the operator `Add(AnyNan)` on `u32`",
        ),
        (
            "_13 = add.any_nan u64 _13, _13",
            "the operator `Add(AnyNan)` on `u64`",
        ),
        ("_5 = add.wrapping f32 _5, _5", "on `f32`"),
        ("_5 = bit_and f32 _5, _5", "on `f32`"),
        (
            "_2 = shl.wrapping u32 _2, _3",
            "a shift isn't by an integer",
        ),
        (
            "_2 = mul_add.any_nan u32 _2, _2, _2",
            "`mul_add` on an integer",
        ),
        ("_4 = add.wrapping t0 _4, _4", "an operator on a A::Pair"),
    ]);
}

#[test]
fn text_that_no_compiler_would_print() {
    refuse(&[
        ("_2 = _0", "u32"),
        ("_2 = 4294967296:u32", "doesn't fit"),
        ("_9 = _10", "[u8; 4]"),
        ("_20 = _0", "there is no local _20"),
        ("_2 = extract _4.0.7", "no field"),
        ("_2 = load *(_1: u32)[_0]", "isn't an array"),
        ("_0 = call h(_0)", "the function h isn't in the input"),
        ("_0 = call g(_0, _0)", "another number of arguments"),
        ("exit 0", "leaves the function"),
        ("_4 = construct t0.0(_10)", "another number of fields"),
        ("cond _2 { }", "a condition isn't a `bool`"),
    ]);
    let error = mir2js::translate("fn f(_0: usize", &[], false).expect_err("half a function");
    assert!(error.contains("the text ends early"), "{error}");
}

/// Rattle shares one body between all of its types. We would write one for each, and never end.
#[test]
fn a_function_that_calls_itself_with_ever_larger_types() {
    let mir = "
        fn f(_0: usize) -> usize { term t0 = u8 let _1: usize _1 = call g<t0>(_0) return _1 }
        fn g<t0>(_0: usize) -> usize { term t1 = A::One<t0> let _1: usize _1 = call g<t1>(_0) return _1 }
        type A::One<t0> { variant(t0) }";
    let error = mir2js::translate(mir, &["f"], false).expect_err("it has no end");
    let message = "no translation for g, which needs a copy for each of endless types";
    assert!(error.contains(message), "{error}");
}

/// Translates a crate with the one function `c::f`.
fn export(mir: &str, interface: &str) -> Result<(), String> {
    let own = Source {
        name: "c".into(),
        mir: mir.into(),
        interface: interface.into(),
        exports: Exports {
            plain: vec!["c::f".into()],
            ..Exports::default()
        },
    };
    mir2js::generate(&run::library_without_exports(), Some(&own), false).map(|_| ())
}

/// `instead.mir` has functions in place of some of Rattle's, and was written for just those.
#[test]
fn another_version_of_what_ours_stands_for() {
    let interface = "public_fn c::f {\nparameter x \"u32\"\nresult \"u32\"\n}\n";
    let of_block = "std::collections::btree_map::block::impl-Block-K-V::";
    for (item, path) in [
        (
            "fn core::mem::swap<t0>(_0: non_null, _1: non_null) -> unit { return 0:unit }".into(),
            "core::mem::swap",
        ),
        // One that nothing here knows of may look into a block.
        (
            format!("fn \"{of_block}look\"() -> unit {{ return 0:unit }}"),
            "look",
        ),
        (
            "type std::collections::btree_map::block::Block<t0, t1> { variant(non_null, usize) }"
                .into(),
            "Block",
        ),
    ] {
        let mir = format!("fn c::f(_0: u32) -> u32 {{ return _0 }}\n{item}");
        let error = export(&mir, interface).expect_err(path);
        let is_named = error.contains(&format!("{path} is "));
        assert!(
            is_named && error.contains("`instead.mir` isn't written for"),
            "{error}"
        );
    }
}

#[test]
fn what_a_function_asks_of_a_caller() {
    let mir = "fn c::f(_0: u32) -> u32 { return _0 }";
    let with = |line: &str| {
        format!("public_fn c::f {{\nparameter x \"u32\"\nresult \"u32\"\n{line}\n}}\n")
    };
    let export = |interface: &str| export(mir, interface);
    if let Err(error) = export(&with("clause \"ensures\"")) {
        panic!("{error}");
    }
    for (interface, message) in [
        (String::new(), "isn't a public function"),
        (with("unsafe"), "it is `unsafe`"),
        (with("clause \"requires\""), "it has a `requires`"),
        (with("clause \"ghost\""), "it has a `ghost`"),
        (with("generic \"T\""), "its generic parameter or bound `T`"),
    ] {
        let error = export(&interface).expect_err(message);
        assert!(error.contains(message), "{interface}: {error}");
    }
}
