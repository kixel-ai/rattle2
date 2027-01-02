//! Small programs, each with one thing that gives or takes a flag. One that is missing where any `ALL` is here may be a deadlock.

use super::EffectFlags;
use crate::export::ExportSchema;
use crate::mono::{Request, RuntimeHook, lower};
use rattle_ir::parse;
use rattle_ir::types::Types;

const NONE: EffectFlags = EffectFlags::NONE;
const ALL: EffectFlags = EffectFlags::ALL;
const LOOPS: EffectFlags = EffectFlags::LOOPS_OR_RECURSES;
const BLOCKS: EffectFlags = EffectFlags::MAY_BLOCK;
const FOREIGN: EffectFlags = EffectFlags::FOREIGN;

/// What the function at a path may do, in a program that starts at `c::f` and in which something stands in for `clock`.
fn effects_at(path: &str, mir: &str) -> EffectFlags {
    facts(path, mir).0
}

fn facts(path: &str, mir: &str) -> (EffectFlags, bool) {
    let program = parse::parse(mir).unwrap_or_else(|error| panic!("{mir}: {error}"));
    let stand_ins = ["clock".to_string()];
    let request = Request {
        entries: &[("c::f".into(), Vec::new())],
        hooks: &[RuntimeHook::HasKept],
        ..Request::default()
    };
    let schema = ExportSchema::new(Vec::new(), None, &stand_ins);
    let unit = lower(Types::new(&program), schema, &request);
    let id = unit.program.function(path, &[]).expect(path);
    (unit.effects[id], unit.effects.has_direct_simd(id))
}

#[test]
fn direct_vectors_are_neither_inherited_nor_assumed() {
    let f = other("c::f", "_1 = call c::g(_0)");
    for body in [
        "term t0 = simd [u32; 4] let _1: t0",
        "let _1: f64 block { _1 = mul_add.any_nan f64 _1, _1, _1 }",
    ] {
        let mir = format!("{f} fn c::g(_0: u32) -> u32 {{ {body} return _0 }}");
        assert_eq!(facts("c::g", &mir), (EffectFlags::USES_SIMD, true));
        assert_eq!(facts("c::f", &mir), (EffectFlags::USES_SIMD, false));
    }
    for body in [
        "_2 = call indirect _1(_0)",
        "with_witness _1 : c::Named as t2 { }",
        "_2 = call clock::now(_0)",
    ] {
        let mir = format!(
            "fn c::f(_0: u32, _1: non_null) -> u32 {{ let _2: u32 {body} return _0 }} {}",
            other("clock::now", "")
        );
        assert_eq!(facts("c::f", &mir), (ALL, false), "{body}");
        if body.contains("clock") {
            assert_eq!(facts("clock::now", &mir), (ALL, false));
        }
    }
}

/// What `c::f` may do with this in it, and with `more` as the rest of the program.
fn effects(statement: &str, more: &str) -> EffectFlags {
    let mir = format!(
        "fn c::f(_0: u32, _1: non_null) -> u32 {{ term t0 = u32 term t1 = simd [u32; 4] let _2: u32 let _3: u64
         {statement} return _2 }}\n{more}"
    );
    effects_at("c::f", &mir)
}

/// A function that `c::f` can call, with this in it.
fn other(path: &str, statement: &str) -> String {
    format!("fn {path}(_0: u32) -> u32 {{ let _1: u32 {statement} return _0 }}")
}

const CALL: &str = "_2 = call c::g(_0)";

#[test]
fn arithmetic() {
    let own = effects("_2 = add.wrapping u32 _0, _0", "");
    assert_eq!(own, NONE);
    assert!(own.is_leaf());
    assert_eq!(effects(CALL, &other("c::g", "_1 = _0")), NONE);
}

/// It is one instruction of FMA, for which a backend may have a second copy, as for a vector.
#[test]
fn a_mul_add_is_as_a_vector() {
    let fused = "_1 = mul_add.any_nan f64 _1, _1, _1";
    let more = "fn c::g(_0: u32) -> u32 { let _1: f64 FUSED return _0 }".replace("FUSED", fused);
    assert_eq!(
        effects_at(
            "c::g",
            &format!("{}{more}", other("c::f", "_1 = call c::g(_0)"))
        ),
        EffectFlags::USES_SIMD
    );
    assert_eq!(effects(CALL, &more), EffectFlags::USES_SIMD);
}

#[test]
fn a_loop() {
    assert_eq!(effects("block { loop { exit 1 } }", ""), LOOPS);
    let through = effects(CALL, &other("c::g", "block { loop { exit 1 } }"));
    assert_eq!(through, LOOPS);
    assert!(!through.is_leaf());
}

/// Every function of a cycle does what any of them does, and so does whoever calls one. What a cycle calls isn't in it.
#[test]
fn calls_that_come_back() {
    let itself = "fn c::f(_0: u32) -> u32 { let _1: u32 _1 = call c::f(_0) return _1 }";
    assert_eq!(effects_at("c::f", itself), LOOPS);

    let calls = |path: &str, first: &str, second: &str| {
        other(
            path,
            &format!("_1 = call {first}(_0) _1 = call {second}(_0)"),
        )
    };
    let mir = [
        other("c::f", "_1 = call c::a(_0)"),
        calls("c::a", "c::b", "c::leaf"),
        calls("c::b", "c::wakes", "c::a"),
        other("c::wakes", "_1 = call c::leaf(_0)"),
        other("c::leaf", "_1 = _0"),
    ];
    let quiet = mir.join("\n");
    for path in ["c::f", "c::a", "c::b"] {
        assert_eq!(effects_at(path, &quiet), LOOPS, "{path}");
    }
    assert_eq!(effects_at("c::wakes", &quiet), NONE);
    let waits = "fn c::wakes(_0: u32) -> u32 { let _1: non_null let _2: u32 _2 = intrinsic wake(_1) return _0 }";
    let mir = [&mir[0], &mir[1], &mir[2], waits, &mir[4]].join("\n");
    for path in ["c::f", "c::a", "c::b"] {
        assert_eq!(effects_at(path, &mir), LOOPS | BLOCKS, "{path}");
    }
    assert_eq!(effects_at("c::wakes", &mir), BLOCKS);
    assert_eq!(effects_at("c::leaf", &mir), NONE);
}

/// A cycle runs foreign code if any function of it does, by each way out of the program, and only then.
#[test]
fn a_cycle_that_calls_back() {
    let named = r#"impl "c::other" { trait c::Named term t0 = u32 part t0 method c::leaf }"#;
    let leaf = other("c::leaf", "_1 = _0");
    for (terms, step, calls_back) in [
        ("", "_1 = call c::leaf(_0)", false),
        ("", "_1 = call indirect _2(_0)", true),
        ("", "_1 = call clock::now(_0)", true),
        (
            r#"term t0 = impl "c::other""#,
            "_3 = table_pointer t0 _1 = call method table(_3).c::Named.0(_0)",
            true,
        ),
    ] {
        let g = format!(
            "fn c::g(_0: u32) -> u32 {{ {terms} let _1: u32 let _2: non_null let _3: raw_pointer
             {step} _1 = call c::f(_0) return _1 }}"
        );
        for back in ["c::g", "c::f"] {
            let f = other("c::f", &format!("_1 = call {back}(_0) _1 = call c::g(_0)"));
            let mir = [f.as_str(), &g, &leaf, named].join("\n");
            for path in ["c::f", "c::g"] {
                let own = effects_at(path, &mir);
                assert!(own.contains(LOOPS) && !own.is_leaf(), "{path} {step}");
                let found = own.contains(EffectFlags::MAY_CALLBACK);
                assert_eq!(found, calls_back, "{path} {step}: {own:?}");
            }
        }
    }
}

/// The stack of the walk is its own, however long a chain of calls is.
#[test]
fn a_long_chain() {
    let mut mir = other("c::f", "_1 = call c::g0(_0)");
    for it in 0..50_000 {
        mir += &other(
            &format!("c::g{it}"),
            &format!("_1 = call c::g{}(_0)", it + 1),
        );
    }
    mir += &other("c::g50000", "block { loop { exit 1 } }");
    assert_eq!(effects_at("c::f", &mir), LOOPS);
}

#[test]
fn a_futex() {
    for it in [
        "_2 = intrinsic wait(_1, 1:u32, 0:u64)",
        "_2 = intrinsic wake(_1)",
        "_2 = intrinsic system_call.report(_0, _0)",
    ] {
        assert_eq!(effects(it, ""), BLOCKS, "{it}");
    }
}

#[test]
fn a_function_pointer() {
    assert_eq!(effects("_2 = call indirect _1(_0)", ""), ALL);
}

#[test]
fn a_method() {
    let mir = |call: &str, body: &str| {
        format!(
            r#"fn c::f(_0: u32) -> u32 {{ term t0 = u32 term t1 = impl "c::other" let _1: u32 let _2: raw_pointer
               _2 = table_pointer t1 {call} return _1 }}
               impl "c::other" {{ trait c::Named term t0 = u32 part t0 method c::g }}
               {}"#,
            other("c::g", body)
        )
    };
    let known = "_1 = call method t1.c::Named.0(_1)";
    // A `dyn` has its methods in a table, and the caller can have one that the program doesn't.
    let table = "_1 = call method table(_2).c::Named.0(_1)";
    let opened = "with_witness _2 : c::Named as t2 { _1 = call method t2.c::Named.0(_1) }";
    for (body, own) in [("_1 = _0", NONE), ("block { loop { exit 1 } }", LOOPS)] {
        assert_eq!(effects_at("c::f", &mir(known, body)), own, "{body}");
        for call in [table, opened] {
            let own = effects_at("c::f", &mir(call, body));
            assert!(own.contains(FOREIGN), "{call} {body}: {own:?}");
            assert!(!own.is_leaf());
        }
    }
}

/// The program makes no table of this trait, and the caller may have one. Then what comes next runs too.
#[test]
fn a_call_after_a_table_that_the_program_lacks() {
    let opened = "with_witness _1 : c::Named as t2 { }";
    let waits = "fn c::waits(_0: u32) -> u32 { let _1: non_null let _2: u32 _2 = intrinsic wake(_1) return _0 }";
    let own = effects(&format!("{opened} _2 = call c::waits(_0)"), waits);
    assert_eq!(own, ALL);
}

/// A table's method can call the function that opens the table, so both are in one cycle.
#[test]
fn a_cycle_through_a_table() {
    let mir = r#"
        fn c::f(_0: u32) -> u32 { term t0 = impl "c::other" let _1: u32 let _2: raw_pointer
            _2 = table_pointer t0 _1 = call method table(_2).c::Named.0(_0) return _1 }
        impl "c::other" { trait c::Named term t0 = u32 part t0 method c::g }
        fn c::g(_0: u32) -> u32 { term t0 = simd [u32; 4] let _1: u32 let _2: t0 _1 = call c::f(_0) return _1 }"#;
    for path in ["c::f", "c::g"] {
        let own = effects_at(path, mir);
        assert!(
            own.contains(FOREIGN | EffectFlags::USES_SIMD),
            "{path}: {own:?}"
        );
    }
}

#[test]
fn a_stand_in() {
    let call = "_2 = call clock::now(_0)";
    // The proof is of Rattle's own, and Rust runs another in its place.
    assert_eq!(effects(call, &other("clock::now", "_1 = _0")), ALL);
    assert_eq!(effects(call, ""), ALL);
    // One of a like name isn't it.
    let like = effects(
        "_2 = call clocks::now(_0)",
        &other("clocks::now", "_1 = _0"),
    );
    assert_eq!(like, NONE);
}

/// The program's own definition may be a model of what runs.
#[test]
fn what_a_crate_only_declares() {
    let call = r#"_2 = call "c::extern-now"(_0)"#;
    assert_eq!(effects(call, &other(r#""c::extern-now""#, "_1 = _0")), ALL);
}

#[test]
fn what_the_program_lacks() {
    assert_eq!(effects(CALL, ""), ALL);
}

#[test]
fn the_heap() {
    for (operation, own) in [
        ("allocate", EffectFlags::MAY_ALLOC),
        ("deallocate", EffectFlags::MAY_ALLOC),
        ("shrink", ALL),
    ] {
        let path = format!(r#""heap::alloc::impl-Allocator-for-Heap::{operation}""#);
        // Whatever Rattle's own does, the target's takes its place.
        let body = other(&path, "block { loop { exit 1 } }");
        let found = effects(&format!("_2 = call {path}(_0)"), &body);
        assert_eq!(found, own, "{operation}");
        assert!(!found.is_leaf());
    }
    // A backend answers this one with a constant.
    let hook = "heap::alloc::kept::has";
    let body = other(hook, "block { loop { exit 1 } }");
    assert_eq!(effects(&format!("_2 = call {hook}(_0)"), &body), NONE);
}

#[test]
fn hosted_runtime_calls() {
    for call in [
        "map_pages(4096:usize)",
        "remap_pages(_1, 4096:usize, 8192:usize)",
        "unmap_pages(_1, 4096:usize)",
        "spawn(_1, _1, 0:u64)",
    ] {
        assert_eq!(effects(&format!("_2 = intrinsic {call}"), ""), FOREIGN);
    }
}

#[test]
fn a_vector() {
    let vector = "fn c::f(_0: u32) -> u32 { term t0 = simd [u32; 4] let _1: t0 return _0 }";
    assert_eq!(effects_at("c::f", vector), EffectFlags::USES_SIMD);
}

/// The first of each pair fits a word of 32 bits.
#[test]
fn what_needs_64_bits() {
    let wide = EffectFlags::NEEDS_64BIT;
    for (statement, own) in [
        ("_3 = cast usize -> u64 4294967295:usize", NONE),
        ("_3 = cast usize -> u64 4294967296:usize", wide),
        ("_3 = cast isize -> u64 2147483647:isize", NONE),
        ("_3 = cast isize -> u64 2147483648:isize", wide),
        // A number that isn't a word is as wide on any target.
        ("_3 = 4294967296:u64", NONE),
        ("_2 = intrinsic atomic_load.acquire_release<u32>(_1)", NONE),
        ("_3 = intrinsic atomic_load.acquire_release<u64>(_1)", wide),
    ] {
        let found = effects(statement, "");
        assert_eq!(found, own, "{statement}");
        // It says nothing of how long a call takes.
        assert!(found.is_leaf(), "{statement}");
    }
    let through = other("c::g", "_1 = cast usize -> u32 4294967296:usize");
    assert_eq!(effects(CALL, &through), wide);
}

/// Rattle's own compiler takes a static for what it holds, and for each static that its MIR leads to. `core` has one such function.
#[test]
fn a_static_that_needs_64_bits() {
    let wide = EffectFlags::NEEDS_64BIT;
    let (least, most) = (1u64 << 63, (1u64 << 63) - 1);
    for (word, own) in [
        (least, wide),
        (most, wide),
        (2147483647, NONE),
        (2147483648, wide),
    ] {
        let statics = format!(
            r#"static c::LEAST: isize {{ initial {word}:isize }}
               static c::INNER: t0 {{ term t0 = c::Pair initial construct t0.0(1:u32, {word}:isize) }}
               static c::LINK: non_null {{ initial static c::INNER 0 }}
               type c::Pair {{ variant(u32, isize) }}
               type c::Marked<t0> {{ variant() }}
               impl "c::one" {{ trait c::Has term t0 = u32 part t0 constant static c::LEAST }}"#
        );
        for (terms, statement) in [
            ("", "_1 = static_pointer c::LEAST"),
            ("", "_1 = static_pointer c::INNER"),
            ("", "_1 = static_pointer c::LINK"),
            ("", "block { block { _1 = static_pointer c::LEAST } }"),
            (r#"term t0 = impl "c::one""#, ""),
            (
                r#"term t0 = impl "c::one""#,
                "_2 = read_constant t0.c::Has.0",
            ),
        ] {
            let f = format!(
                "fn c::f(_0: u32) -> u32 {{ {terms} let _1: non_null let _2: isize {statement} return _0 }}"
            );
            assert_eq!(effects_at("c::f", &format!("{f}{statics}")), own, "{f}");
        }
    }
}

/// What else of a function Rattle looks at: the numbers in its types, and what it compares an `isize` with.
#[test]
fn a_number_that_needs_64_bits() {
    let wide = EffectFlags::NEEDS_64BIT;
    for (body, own) in [
        ("term t0 = const 4294967295", NONE),
        (
            "let _1: usize switch _1 { 4294967295 => {} otherwise => {} }",
            NONE,
        ),
        (
            "let _1: usize switch _1 { 4294967296 => {} otherwise => {} }",
            wide,
        ),
        ("term t0 = const 4294967296", wide),
        (
            "let _1: isize switch _1 { 2147483647 => { } otherwise => { } }",
            NONE,
        ),
        (
            "let _1: isize switch _1 { 2147483648 => { } otherwise => { } }",
            wide,
        ),
        (
            "let _1: u64 switch _1 { 2147483648 => { } otherwise => { } }",
            NONE,
        ),
    ] {
        let f = format!("fn c::f(_0: u32) -> u32 {{ {body} return _0 }}");
        assert_eq!(effects_at("c::f", &f), own, "{body}");
    }
}

#[test]
fn static_words_and_terms_use_their_resolved_width() {
    for (item, expected) in [
        ("usize { initial 4294967295:usize }", NONE),
        (
            "usize { initial 4294967296:usize }",
            EffectFlags::NEEDS_64BIT,
        ),
        (
            "t0 { term t0 = usize initial 4294967296:t0 }",
            EffectFlags::NEEDS_64BIT,
        ),
        (
            "t0 { term t0 = isize initial 2147483648:t0 }",
            EffectFlags::NEEDS_64BIT,
        ),
        ("u64 { initial 4294967296:u64 }", NONE),
        (
            "u32 { term t0 = const 4294967296 initial 0:u32 }",
            EffectFlags::NEEDS_64BIT,
        ),
    ] {
        let mir = format!(
            "fn c::f() -> non_null {{ let _0: non_null _0 = static_pointer c::S return _0 }} static c::S: {item}"
        );
        assert_eq!(effects_at("c::f", &mir), expected, "{item}");
        let program = parse::parse(&mir).unwrap();
        assert_eq!(
            super::Wide::new(&program).needs_64_bits(&program.functions["c::f"]),
            expected != NONE,
            "{item}"
        );
    }
}

#[test]
fn witness_terms_and_locals_use_the_opened_environment() {
    for (body, expected) in [
        ("term t2 = const 4294967296", true),
        (
            "term t2 = usize let _2: t2 switch _2 { 4294967296 => {} otherwise => {} }",
            true,
        ),
        (
            "term t2 = usize let _2: t2 switch _2 { 4294967295 => {} otherwise => {} }",
            false,
        ),
        ("term t2 = isize let _2: t2 _2 = 2147483648:t2", true),
        (
            "term t2 = u64 let _2: t2 _2 = intrinsic atomic_load.acquire_release<t2>(_1)",
            true,
        ),
        (
            "term t2 = u32 let _2: t2 _2 = intrinsic atomic_load.acquire_release<t2>(_1)",
            false,
        ),
    ] {
        let mir = format!(
            r#"fn c::f(_0: raw_pointer, _1: non_null) -> u32 {{
            term t0 = impl "c::one" _0 = table_pointer t0
            with_witness _0: c::Has as t1 {{ {body} }} return 0:u32 }}
            impl "c::one" {{ trait c::Has term t0 = usize part t0 }}"#
        );
        let program = parse::parse(&mir).unwrap();
        assert_eq!(
            super::Wide::new(&program).needs_64_bits(&program.functions["c::f"]),
            expected,
            "{body}"
        );
        let flag = if expected {
            EffectFlags::NEEDS_64BIT
        } else {
            NONE
        };
        assert_eq!(effects_at("c::f", &mir), flag, "{body}");
        let associated = mir.replace("term t2 = usize", "term t2 = part t1.0");
        assert_eq!(effects_at("c::f", &associated), flag, "{body}");
    }
}
