//! That each construct with no translation is refused, by name.

mod run;

use mir2wasmgc::{Options, Source};
use rattle_ir::parse::parse;

/// Puts a statement in a function with a few locals, and translates it.
fn translate(statement: &str) -> Result<(), String> {
    let mir = format!(
        "fn f(_0: usize, _1: non_null, _2: u32) -> usize {{
             term t0 = A::Pair term t1 = [u8; 4] term t2 = A::Choice term t3 = usize
             term t4 = simd [u8; 16] term t5 = simd [u8; 64] term t6 = simd [u64; 4]
             let _3: bool let _4: t0 let _5: f32 let _6: non_null let _7: unit let _8: raw_pointer let _9: t1 let _10: u8
             let _11: t2 let _12: maybe_nan_f32 let _13: u64 let _14: u128 let _15: i8
             let _16: t4 let _17: t5 let _18: t6
             {statement} return _0
         }}
         fn g(_0: usize) -> usize {{ return _0 }}
         type A::Pair {{ variant(u8, u32) }}
         type A::Choice {{ variant() variant(u32) }}
         thread_local A::KEPT: usize {{ }}"
    );
    mir2wasmgc::translate(&parse(&mir)?, &["f"], Options::default()).map(|_| ())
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
        "_10 = load *(_1: u8) _15 = bulk compare_bytes(_1, _1, _0)",
        "_16 = vector each_lane bit_and u8 _16, _10",
        "_13 = vector to_bitmask _16",
        "_13 = vector to_bitmask _17",
        "_2 = intrinsic atomic_load.acquire_release<u32>(_1)",
        "_7 = intrinsic atomic_store.seq_cst<u32>(_1, _2)",
        "_2 = intrinsic swap.acquire_release<u32>(_1, _2)",
        "_2 = intrinsic compare_exchange.seq_cst<u32>(_1, _2, _2)",
        "_2 = intrinsic fetch.add.wrapping.acquire_release<u32>(_1, _2)",
    ] {
        if let Err(error) = translate(it) {
            panic!("{it}: {error}");
        }
    }

    refuse(&[
        // Vectors.
        ("_10 = vector other gather", "`vector gather`"),
        (
            "_16 = vector select top_bits _16, _16, _16",
            "a vector's `Select`",
        ),
        ("_10 = vector fold bit_and _10, _16", "a vector's `Fold`"),
        ("_16 = vector swizzle _16, _16", "a vector's `Swizzle`"),
        (
            "_16 = vector shuffle _16, _16, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]",
            "a vector's `Shuffle`",
        ),
        (
            "_13 = vector to_bitmask _18",
            "a mask of lanes but of bytes",
        ),
        (
            "_16 = vector each_lane bit_and u8 _16, _17",
            "two vectors have other numbers of lanes",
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
            "_2 = load *(_1: u32) _15 = bulk compare_bytes(_1, _1, _0)",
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
        // An address as a number is only good for whether it is null.
        (
            "_0 = intrinsic expose_provenance(_1)",
            "the intrinsic `ExposeProvenance`",
        ),
        (
            "_1 = intrinsic with_exposed_provenance(_0)",
            "the intrinsic `WithExposedProvenance`",
        ),
        (
            "_0 = intrinsic addr(_8) _0 = add.wrapping usize _0, 8:usize",
            "an address as a number",
        ),
        // An operator of WebAssembly's may give a NaN any bits, so each has the same ones here.
        (
            "_12 = intrinsic transmute<u32, maybe_nan_f32>(_2)",
            "from u32 to maybe_nan_f32",
        ),
        ("_5 = 2143289345:f32", "a NaN with bits of its own"),
    ]);
}

/// The same Wasm locals can describe different bytes, even inside another value.
#[test]
fn transmute_with_different_layouts() {
    let mut accepted = Vec::new();
    for (from, to) in [
        ("COrder", "DefaultOrder"),
        ("S1", "S2"),
        ("W1", "W2"),
        ("Outer1", "Outer2"),
        ("maybe_uninit t0", "maybe_uninit t1"),
        ("[t0; 2]", "[t1; 2]"),
        ("u8", "i8"),
        ("u16", "i16"),
    ] {
        let mir = format!(
            "type COrder {{ variant(u8, u8, u16, u32) }}
             type DefaultOrder {{ variant(u8, u8, u16, u32) order [3, 2, 0, 1] }}
             type E1 {{ variant() variant(u8) discriminants [0, 1] tag u8 }}
             type E2 {{ variant() variant(u8) discriminants [1, 0] tag u8 }}
             type S1 {{ term t0 = E1 variant(t0) }}
             type S2 {{ term t0 = E2 variant(t0) }}
             type W1 {{ term t0 = E1 variant(t0, u8) }}
             type W2 {{ term t0 = E2 variant(t0, u8) }}
             type Outer1 {{ term t0 = E1 variant() variant(t0) tag u8 }}
             type Outer2 {{ term t0 = E2 variant() variant(t0) tag u8 }}
             fn f(_0: t2) -> t3 {{
                 term t0 = E1 term t1 = E2
                 term t2 = {from} term t3 = {to}
                 let _1: t3
                 _1 = intrinsic transmute<t2, t3>(_0)
                 return _1
             }}"
        );
        let program = parse(&mir).expect("MIR");
        let (from, to) = (from.replace("t0", "E1"), to.replace("t1", "E2"));
        let Err(error) = mir2wasmgc::translate(&program, &["f"], Options::default()) else {
            accepted.push((from, to));
            continue;
        };
        let message = format!("no translation for a `transmute` from {from} to {to}");
        assert!(error.contains(&message), "{error}");
    }
    assert!(accepted.is_empty(), "accepted {accepted:?}");
}

/// Two types in one block of memory, of which one isn't as the slots are.
#[test]
fn memory_of_two_types() {
    refuse(&[
        (
            "_10 = 1:u8 with_storage _6: t0 { _2 = load *(_6: t0).0.1 _13 = load *(_6: u64) }",
            "a pointer leads to two types, A::Pair and usize",
        ),
        (
            "_7 = bulk copy_bytes(_1, _1, _0)",
            "a copy of memory that nothing says the type of",
        ),
        (
            "with_storage _6: t0 { _7 = bulk fill_bytes(_6, _10, 8:usize) }",
            "a fill but of bytes",
        ),
        // Steps by the first field, as a pointer to a byte would take them.
        (
            "with_storage _6: t0 { _10 = load *(_6: u8).further(_0) }",
            "a pointer leads to two types, A::Pair and u8",
        ),
        (
            "with_storage _6: t0 { _2 = load *(_6: u32).unaligned }",
            "a pointer leads to two types, A::Pair and u8",
        ),
        (
            "_10 = load *(_1: u8).further(_0) _4 = load *(_1: t0)",
            "a pointer leads to two types",
        ),
    ]);
}

#[test]
fn pointer_arithmetic_and_object_copy_refuse_partial_values() {
    refuse(&[
        (
            "with_storage _6: t0 { _0 = size_of u32 _7 = bulk copy_bytes(_6, _6, _0) }",
            "no translation for a part of a value in memory",
        ),
        (
            "with_storage _6: t0 { _0 = size_of t1 _7 = bulk copy_bytes(_6, _6, _0) }",
            "no translation for a part of a value in memory",
        ),
        (
            "with_storage _6: t0 { _8 = address_of *(_6: t0).0.1 _8 = intrinsic offset(_8, 1:isize) }",
            "no translation for a part of a value in memory",
        ),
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
            "an operand of `Shl(Wrapping)` on `bool`",
        ),
        ("_2 = mul_add.any_nan u32 _2, _2, _2", "`mul_add`"),
        ("_4 = add.wrapping t0 _4, _4", "an operator on a A::Pair"),
    ]);
}

#[test]
fn text_that_no_compiler_would_print() {
    refuse(&[
        ("_2 = _0", "u32"),
        ("_2 = 4294967296:u32", "doesn't fit"),
        ("_9 = _10", "[u8; 4]"),
        ("_19 = _0", "there is no local _19"),
        ("_2 = extract _4.0.7", "no field"),
        ("_2 = load *(_1: u32)[_0]", "isn't an array"),
        ("_0 = call h(_0)", "the function h isn't in the input"),
        ("_0 = call g(_0, _0)", "another number of arguments"),
        ("exit 0", "leaves the function"),
        ("_4 = construct t0.0(_10)", "another number of fields"),
        ("cond _2 { }", "a condition isn't a `bool`"),
    ]);
    let error = parse("fn f(_0: usize").expect_err("half a function");
    assert!(error.contains("the text ends early"), "{error}");
}

/// Rattle shares one body between all of its types. We would write one for each, and never end.
#[test]
fn a_function_that_calls_itself_with_ever_larger_types() {
    let mir = "
        fn f(_0: usize) -> usize { term t0 = u8 let _1: usize _1 = call g<t0>(_0) return _1 }
        fn g<t0>(_0: usize) -> usize { term t1 = A::One<t0> let _1: usize _1 = call g<t1>(_0) return _1 }
        type A::One<t0> { variant(t0) }";
    let program = parse(mir).expect("MIR");
    let error =
        mir2wasmgc::translate(&program, &["f"], Options::default()).expect_err("it has no end");
    let message = "no translation for g, which needs a copy for each of endless types";
    assert!(error.contains(message), "{error}");
}

/// A `HashMap` has its entries and a byte for each in one block of memory.
#[test]
fn a_hash_map() {
    let mut own = Source::read(&run::source("moq_model")).expect("its proof");
    own.exports = vec!["moq_model::hashed".into()];
    let error = mir2wasmgc::generate(&own, Options::default()).expect_err("a `HashMap`");
    assert!(error.contains("std::collections::hash_table"), "{error}");
    assert!(error.contains("a pointer leads to two types"), "{error}");
}

/// Only Rattle's own heap has the garbage collector in its place.
#[test]
fn an_allocator_of_its_own() {
    let mir = "fn c::f(_0: u32) -> u32 { return _0 }
        fn \"global::extern-allocate\"(_0: u32) -> u32 { return _0 }";
    let error = export(mir, "").expect_err("an allocator");
    assert!(
        error.contains("a program with an allocator of its own"),
        "{error}"
    );
}

/// Translates a crate with the one function `c::f`.
fn export(mir: &str, interface: &str) -> Result<(), String> {
    let own = Source {
        name: "c".into(),
        package: rattle_fixtures::package("c", interface, mir)?,
        exports: vec!["c::f".into()],
    };
    mir2wasmgc::generate(&own, Options::default()).map(|_| ())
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
