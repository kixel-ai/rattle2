//! Translates MIR of our own to WebAssembly and, with `mir2rs`, to Rust, and compares what both give for the same inputs.

mod run;

use mir2wasmgc::{Options, Source};
use rattle_ir::parse::parse;
use run::KINDS;
use run::engines::at_once;
use run::oracle::{CALLS_OF_MEMORY, Case, IN_MEMORY, MEMORY, answers, caller, operators};
use serde_json::json;

fn translate(mir: &str, entries: &[&str], options: Options) -> Result<Vec<u8>, String> {
    mir2wasmgc::translate(&parse(mir)?, entries, options)
}

/// Compares each line that Rust's `main` prints with what every kind of module gives in every engine.
#[track_caller]
fn compare(mir: &str, entries: &[&str], calls: &str, own: &[&str]) {
    let folder = tempfile::tempdir().expect("a folder");
    let answers = answers(mir, entries, calls, folder.path());
    let write = |(at, options)| {
        let file = folder.path().join(format!("{at}.wasm"));
        std::fs::write(&file, translate(mir, own, options).expect("a module")).expect("a file");
        file
    };
    let write = &write;
    let kinds = KINDS.into_iter().enumerate();
    let modules = at_once(kinds.map(|it| move || write(it)).collect());
    let given = json!({ "modules": modules, "answers": answers }).to_string();
    for (engine, seen) in run::engines()
        .iter()
        .zip(run::everywhere("compare.mjs", &given))
    {
        let seen = seen.as_array().expect("one for each module");
        assert_eq!(seen.len(), KINDS.len());
        for (options, seen) in KINDS.iter().zip(seen) {
            assert_eq!(seen["wrong"], 0, "{options:?} in {engine:?}: {seen:#}");
            for it in own {
                assert!(!seen["called"][it].is_null(), "nothing calls {it}");
            }
        }
    }
}

/// Every operator on each type that it is for. Some on 128 bits are refused, and what
/// WebAssembly has no instruction for: a float's remainder and `mul_add`.
#[test]
fn each_operator_on_each_type() {
    let mut cases = operators();
    let mut refused = Vec::new();
    cases.retain(|it| {
        let error = translate(&it.mir(), &[&it.name], KINDS[0]).err();
        refused.extend(error.map(|error| (it.name.clone(), error)));
        refused.last().is_none_or(|last| last.0 != it.name)
    });
    let is_known = |(name, error): &&(String, String)| {
        let is_named = error.contains("no translation for");
        is_named
            && (name.contains("128")
                || name.starts_with("mul_add")
                || name.starts_with("rem_any_nan"))
    };
    let unknown: Vec<_> = refused.iter().filter(|it| !is_known(it)).collect();
    assert!(unknown.is_empty(), "{unknown:#?}");
    let mir: String = cases.iter().map(Case::mir).collect();
    let entries: Vec<&str> = cases.iter().map(|it| it.name.as_str()).collect();
    compare(&mir, &entries, &caller(&cases), &entries);
}

#[test]
fn float_min_max_keep_first_signed_zero_and_ignore_nan() {
    let mir = r#"
        fn min_f32(_0: maybe_nan_f32, _1: maybe_nan_f32) -> u32 {
            let _2: maybe_nan_f32 let _3: u32
            _2 = min.any_nan maybe_nan_f32 _0, _1
            _3 = bit_cast maybe_nan_f32 -> u32 _2
            return _3
        }
        fn max_f32(_0: maybe_nan_f32, _1: maybe_nan_f32) -> u32 {
            let _2: maybe_nan_f32 let _3: u32
            _2 = max.any_nan maybe_nan_f32 _0, _1
            _3 = bit_cast maybe_nan_f32 -> u32 _2
            return _3
        }
        fn min_f64(_0: maybe_nan_f64, _1: maybe_nan_f64) -> u64 {
            let _2: maybe_nan_f64 let _3: u64
            _2 = min.any_nan maybe_nan_f64 _0, _1
            _3 = bit_cast maybe_nan_f64 -> u64 _2
            return _3
        }
        fn max_f64(_0: maybe_nan_f64, _1: maybe_nan_f64) -> u64 {
            let _2: maybe_nan_f64 let _3: u64
            _2 = max.any_nan maybe_nan_f64 _0, _1
            _3 = bit_cast maybe_nan_f64 -> u64 _2
            return _3
        }
    "#;
    let calls = r#"
        let zero = f32::from_bits(0); let negative_zero = f32::from_bits(0x80000000);
        let nan = f32::from_bits(0x7fc00000); let one = f32::from_bits(1.0f32.to_bits());
        println!("min_f32 {} {} {}", zero.shown(), negative_zero.shown(), mir::min_f32(zero, negative_zero).shown());
        println!("min_f32 {} {} {}", negative_zero.shown(), zero.shown(), mir::min_f32(negative_zero, zero).shown());
        println!("min_f32 {} {} {}", nan.shown(), one.shown(), mir::min_f32(nan, one).shown());
        println!("min_f32 {} {} {}", one.shown(), nan.shown(), mir::min_f32(one, nan).shown());
        println!("max_f32 {} {} {}", zero.shown(), negative_zero.shown(), mir::max_f32(zero, negative_zero).shown());
        println!("max_f32 {} {} {}", negative_zero.shown(), zero.shown(), mir::max_f32(negative_zero, zero).shown());
        println!("max_f32 {} {} {}", nan.shown(), one.shown(), mir::max_f32(nan, one).shown());
        println!("max_f32 {} {} {}", one.shown(), nan.shown(), mir::max_f32(one, nan).shown());

        let zero = f64::from_bits(0); let negative_zero = f64::from_bits(0x8000000000000000);
        let nan = f64::from_bits(0x7ff8000000000000); let one = f64::from_bits(1.0f64.to_bits());
        println!("min_f64 {} {} {}", zero.shown(), negative_zero.shown(), mir::min_f64(zero, negative_zero).shown());
        println!("min_f64 {} {} {}", negative_zero.shown(), zero.shown(), mir::min_f64(negative_zero, zero).shown());
        println!("min_f64 {} {} {}", nan.shown(), one.shown(), mir::min_f64(nan, one).shown());
        println!("min_f64 {} {} {}", one.shown(), nan.shown(), mir::min_f64(one, nan).shown());
        println!("max_f64 {} {} {}", zero.shown(), negative_zero.shown(), mir::max_f64(zero, negative_zero).shown());
        println!("max_f64 {} {} {}", negative_zero.shown(), zero.shown(), mir::max_f64(negative_zero, zero).shown());
        println!("max_f64 {} {} {}", nan.shown(), one.shown(), mir::max_f64(nan, one).shown());
        println!("max_f64 {} {} {}", one.shown(), nan.shown(), mir::max_f64(one, nan).shown());
    "#;
    compare(
        mir,
        &["min_f32", "max_f32", "min_f64", "max_f64"],
        calls,
        &["min_f32", "max_f32", "min_f64", "max_f64"],
    );
}

#[test]
fn memory_and_control() {
    let mut own = IN_MEMORY.to_vec();
    for it in ["moved", "ordered_bytes"] {
        let error = translate(MEMORY, &[it], KINDS[0]).expect_err("bytes as a `u128`");
        assert!(
            error.contains("a pointer leads to two types, u8 and u128"),
            "{error}"
        );
    }
    // Only an interface says what a pointer from a host leads to.
    own.retain(|it| !["moved", "ordered_bytes", "kept"].contains(it));
    compare(MEMORY, &IN_MEMORY, CALLS_OF_MEMORY, &own);
}

/// Rattle proves an index less than a length of 64 bits. That stays so in 32 bits, as nothing here is longer than those count.
#[test]
fn no_length_is_cut_short() {
    let mir = r#"
        fn asks(_0: usize) -> u32 {
            term t0 = raw_pointer term t1 = core::alloc::AllocError term t2 = core::result::Result<t0, t1>
            let _1: non_null let _2: t2 let _3: u32 let _4: raw_pointer let _5: u8
            with_storage _1: t1 {
                _2 = call "heap::alloc::impl-Allocator-for-Heap::allocate"(_1, _0, 1:usize)
            }
            with_storage _1: t2 {
                store *(_1: t2) = _2
                _3 = variant_at *(_1: t2)
                switch _3 {
                    0 => {
                        _4 = load *(_1: t2).0.0
                        store *(_4: u8) = 7:u8
                        _5 = load *(_4: u8)
                        _3 = cast u8 -> u32 _5
                        return _3
                    }
                    otherwise => { return 1:u32 }
                }
            }
        }
        fn "heap::alloc::impl-Allocator-for-Heap::allocate"(_0: non_null, _1: usize, _2: usize) -> t2 {
            term t0 = raw_pointer term t1 = core::alloc::AllocError term t2 = core::result::Result<t0, t1>
            unreachable
        }
        type core::alloc::AllocError { variant() }
        type core::result::Result<t0, t1> { variant(t0) variant(t1) }"#;
    let own = Source::read(&run::source("varint")).expect("its proof");
    let folder = tempfile::tempdir().expect("a folder");
    let mut given = Vec::new();
    for (at, options) in KINDS.into_iter().enumerate() {
        let files = ["asks", "slices"].map(|it| folder.path().join(format!("{it}{at}.wasm")));
        let modules = [
            translate(mir, &["asks"], options),
            mir2wasmgc::generate(&own, options),
        ];
        for (file, module) in files.iter().zip(modules) {
            std::fs::write(file, module.expect("a module")).expect("a file");
        }
        given.push(files);
    }
    let wanted = json!({
        // A block of 8 bytes, the first too long, and one whose length has the 32 low bits of 8.
        "asked": [7, 1, 1],
        "lent": ["fine", "unreachable", "unreachable"],
    });
    for seen in run::everywhere("lengths.mjs", &json!(given).to_string()) {
        assert_eq!(seen, json!([wanted, wanted, wanted, wanted]));
    }
}

/// Where `Lender` puts bytes from 2 GiB on, that one that fails lends nothing, and that it never lends what a host has reserved.
#[test]
fn what_a_host_lends() {
    for seen in run::everywhere("lender.mjs", "") {
        let wanted = json!({
            "high": { "at": [2147483632u32, 2147483664u32], "next": 2147483680u32, "read": [1, 17, 5], "again": 2147483632u32 },
            "negative": 2147483664u32,
            "full": { "failed": ["RangeError", "RangeError"], "next": [65520, 65520], "pages": 1, "then": 65520 },
            "past": { "failed": ["RangeError", "RangeError"], "next": 4294967264u32, "pages": 1 },
            "reserved": { "at": [1024, 1136], "late": "Error", "gone": 0, "length": 100, "read": [0, 1, 2, 3], "other": [1136, 3, 66672] },
        });
        assert_eq!(seen, wanted);
    }
}

/// So many arms become a table, and MIR has the bits of a negative number as a key.
#[test]
fn a_dense_switch_on_a_signed_number() {
    let arms: String = (0..=40)
        .chain(160..=192)
        .map(|it| format!("{it} => {{ return {}:u32 }} ", it + 1000))
        .collect();
    let mir = format!(
        "fn arm(_0: i8) -> u32 {{ switch _0 {{ {arms} otherwise => {{ return 7:u32 }} }} }}"
    );
    let calls = r#"for it in i8::MIN..=i8::MAX { println!("arm {} {}", it.shown(), mir::arm(it).shown()); }"#;
    compare(&mir, &["arm"], calls, &["arm"]);
}
