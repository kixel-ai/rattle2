//! Translates MIR of our own to WebAssembly and, with `mir2rs`, to Rust, and compares what both give for the same inputs.

mod run;

use mir2wasmgc::{Options, Source};
use rattle_ir::parse::parse;
use run::KINDS;
use run::engines::at_once;
use run::oracle::{CALLS_OF_MEMORY, Case, IN_MEMORY, MEMORY, answers, caller, operators};
use serde_json::json;

#[test]
fn supported_scalar_transmutes() {
    for (a, b) in [
        ("f32", "maybe_nan_f32"),
        ("usize", "u64"),
        ("isize", "i64"),
        ("u128", "i128"),
        ("simd [usize; 4]", "simd [u64; 4]"),
    ] {
        let mir = format!(
            "fn f(_0: t0) -> t0 {{
                 term t0 = {a} term t1 = {b}
                 let _1: t1 let _2: t0
                 _1 = intrinsic transmute<t0, t1>(_0)
                 _2 = intrinsic transmute<t1, t0>(_1)
                 return _2
             }}"
        );
        translate(&mir, &["f"], KINDS[0]).unwrap_or_else(|error| panic!("{a} and {b}: {error}"));
    }
}

#[test]
fn transmute_preserves_bytes() {
    let mir = r#"
        type A::Pair { variant(u32, u32) }
        type A::Other { variant(unit, u32, u32) }
        type A::First { term t0 = A::Pair variant() variant(t0) tag u8 }
        type A::Second { term t0 = A::Other variant() variant(t0) tag u8 }
        type A::Wrapper { term t0 = A::First variant(unit, t0) }
        fn nested(_0: u32, _1: u32) -> u32 {
            term t0 = A::Pair term t1 = A::Other
            term t2 = A::First term t3 = A::Second term t4 = A::Wrapper
            term t5 = [t4; 2] term t6 = [t3; 2] term t7 = maybe_uninit t5
            let _2: t0 let _3: t2 let _4: t4 let _5: t5 let _6: t7
            let _7: t6 let _8: t3 let _9: t1 let _10: u32
            _2 = construct t0.0(_0, _1)
            _3 = construct t2.1(_2)
            _4 = intrinsic transmute<t2, t4>(_3)
            _5 = intrinsic repeat<t5>(_4)
            _6 = intrinsic transmute<t5, t7>(_5)
            _7 = intrinsic transmute<t7, t6>(_6)
            _8 = extract _7.0.1
            _9 = extract _8.1.0
            _10 = extract _9.0.2
            return _10
        }
        type A::Tag { variant() variant() discriminants [7, 42] tag u8 }
        fn bytes(_0: u32) -> u32 {
            term t0 = [u8; 4] term t1 = A::Tag
            let _1: t0 let _2: u32 let _3: t1 let _4: u8 let _5: u32
            let _6: non_null let _7: raw_pointer let _8: non_null
            _1 = intrinsic transmute<u32, t0>(_0)
            _2 = intrinsic transmute<t0, u32>(_1)
            _3 = construct t1.1()
            _4 = intrinsic transmute<t1, u8>(_3)
            _5 = cast u8 -> u32 _4
            _2 = bit_xor u32 _2, _5
            with_storage _6: u32 {
                _7 = intrinsic transmute<non_null, raw_pointer>(_6)
                _8 = intrinsic transmute<raw_pointer, non_null>(_7)
                store *(_6: u32) = _2
                _2 = load *(_8: u32)
                return _2
            }
        }
    "#;
    let calls = r#"
        for _ in 0..COUNT {
            let (a, b): (u32, u32) = (random.give(), random.give());
            println!("nested {} {} {}", a.shown(), b.shown(), mir::nested(a, b).shown());
            println!("bytes {} {}", a.shown(), mir::bytes(a).shown());
        }
    "#;
    let entries = ["nested", "bytes"];
    compare(mir, &entries, calls, &entries);
}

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

#[test]
fn static_slices_of_empty_arrays() {
    let mir = r#"
        static "moq_track::x::none": t2 {
            term t0 = u64
            term t1 = const 0
            term t2 = [t0; t1]
            initial construct t2.0()
        }
        static "moq_track::x::empty": t1 {
            term t0 = u64
            term t1 = core::slice::RefSlice<t0>
            initial construct t1.0(static "moq_track::x::none" 0, 0:usize)
        }
        fn first(_0: usize) -> u64 {
            term t0 = u64
            term t1 = core::slice::RefSlice<t0>
            let _1: non_null
            let _2: usize
            let _3: non_null
            let _4: bool
            let _5: u64
            _1 = static_pointer "moq_track::x::empty"
            _2 = load *(_1: t1).0.1
            _3 = load *(_1: t1).0.0
            _4 = lt usize _0, _2
            _5 = 0:u64
            cond _4 {
                _5 = load *(_3: t0)
            } else {
            }
            return _5
        }

        static "moq_track::x::one": t2 {
            term t0 = u64
            term t1 = const 1
            term t2 = [t0; t1]
            initial construct t2.0(7:u64)
        }
        static "moq_track::x::one_slice": t1 {
            term t0 = u64
            term t1 = core::slice::RefSlice<t0>
            initial construct t1.0(static "moq_track::x::one" 0, 1:usize)
        }
        fn first_one(_0: usize) -> u64 {
            term t0 = u64
            term t1 = core::slice::RefSlice<t0>
            let _1: non_null
            let _2: usize
            let _3: non_null
            let _4: bool
            let _5: u64
            _1 = static_pointer "moq_track::x::one_slice"
            _2 = load *(_1: t1).0.1
            _3 = load *(_1: t1).0.0
            _4 = lt usize _0, _2
            _5 = 0:u64
            cond _4 {
                _5 = load *(_3: t0)
            } else {
            }
            return _5
        }

        type core::slice::RefSlice<t0> {
            term t1 = non_null
            variant(non_null, usize)
        }
    "#;
    let entries = ["first", "first_one"];
    let calls = r#"
        for it in [0usize, 1, 2] {
            println!("first {} {}", it.shown(), mir::first(it).shown());
            println!("first_one {} {}", it.shown(), mir::first_one(it).shown());
        }
    "#;
    compare(mir, &entries, calls, &entries);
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

#[test]
fn pointer_arithmetic_and_bulk_copy_parity() {
    let mir = r#"
        fn offset_terms(_0: u64, _1: u64, _2: isize, _3: isize) -> u64 {
            term t0 = [u64; 2]
            let _4: non_null let _5: raw_pointer let _6: raw_pointer
            let _7: isize let _8: isize let _9: isize let _10: u64
            with_storage _4: t0 {
                store *(_4: t0)[0:usize] = _0
                store *(_4: t0)[1:usize] = _1
                _5 = address_of *(_4: t0)[0:usize]
                _7 = _2
                _8 = _3
                _9 = add.strict isize _7, _8
                _6 = intrinsic offset(_5, _9)
                _10 = load *(_6: u64)
                return _10
            }
        }
        fn with_addr_terms(_0: u64, _1: u64, _2: usize, _3: usize) -> u64 {
            term t0 = [u64; 2]
            let _4: non_null let _5: raw_pointer let _6: usize
            let _7: usize let _8: raw_pointer let _9: u64
            with_storage _4: t0 {
                store *(_4: t0)[0:usize] = _0
                store *(_4: t0)[1:usize] = _1
                _5 = address_of *(_4: t0)[0:usize]
                _6 = intrinsic addr(_5)
                _7 = add.strict usize _2, _3
                _6 = add.strict usize _6, _7
                _8 = intrinsic with_addr(_5, _6)
                _9 = load *(_8: u64)
                return _9
            }
        }
        fn copy_terms(_0: u64, _1: u64, _2: usize, _3: usize) -> u64 {
            term t0 = [u64; 2]
            let _4: non_null let _5: non_null let _6: raw_pointer let _7: raw_pointer
            let _8: usize let _9: unit let _10: u64
            with_storage _4: t0 {
                with_storage _5: t0 {
                    store *(_4: t0)[0:usize] = _0
                    store *(_4: t0)[1:usize] = _0
                    store *(_5: t0)[0:usize] = _1
                    _6 = address_of *(_4: t0)[0:usize]
                    _7 = address_of *(_5: t0)[0:usize]
                    _8 = add.strict usize _2, _3
                    _9 = bulk copy_nonoverlapping(_7, _6, _8)
                    _10 = load *(_5: t0)[1:usize]
                    return _10
                }
            }
        }
        fn negative_terms(_0: u64, _1: u64, _2: isize, _3: isize) -> u64 {
            term t0 = [u64; 3]
            let _4: non_null let _5: raw_pointer let _6: raw_pointer
            let _7: isize let _8: isize let _9: isize let _10: u64
            with_storage _4: t0 {
                store *(_4: t0)[0:usize] = _0
                store *(_4: t0)[1:usize] = _1
                _5 = address_of *(_4: t0)[1:usize]
                _7 = sub.strict isize 0:isize, _2
                _8 = sub.strict isize 0:isize, _3
                _9 = add.strict isize _7, _8
                _6 = intrinsic offset(_5, _9)
                _10 = load *(_6: u64)
                return _10
            }
        }
        fn zero_object_copy() -> u32 {
            term t0 = Pair
            let _0: non_null let _1: non_null let _2: t0 let _3: t0
            let _4: usize let _5: unit let _6: u32 let _7: u32
            with_storage _0: t0 {
                with_storage _1: t0 {
                    _2 = construct t0.0(1:u32, 2:u32)
                    _3 = construct t0.0(9:u32, 9:u32)
                    store *(_0: t0) = _2
                    store *(_1: t0) = _3
                    _4 = size_of unit
                    _5 = bulk copy_nonoverlapping(_0, _1, _4)
                    _6 = load *(_0: t0).0.0
                    _7 = load *(_0: t0).0.1
                    _6 = mul.wrapping u32 _6, 10:u32
                    _6 = add.wrapping u32 _6, _7
                    return _6
                }
            }
        }
        fn distance_same_array() -> isize {
            term t0 = [u64; 3]
            let _0: non_null let _1: raw_pointer let _2: raw_pointer let _3: isize
            with_storage _0: t0 {
                _1 = address_of *(_0: t0)[2:usize]
                _2 = address_of *(_0: t0)[0:usize]
                _3 = intrinsic distance(_1, _2)
                return _3
            }
        }
        type Pair { variant(u32, u32) }
    "#;
    let calls = r#"
        println!("offset_terms {} {} {} {} {}", 11u64.shown(), 22u64.shown(), 4isize.shown(), 4isize.shown(), mir::offset_terms(11, 22, 4, 4).shown());
        println!("with_addr_terms {} {} {} {} {}", 33u64.shown(), 44u64.shown(), 4usize.shown(), 4usize.shown(), mir::with_addr_terms(33, 44, 4, 4).shown());
        println!("copy_terms {} {} {} {} {}", 55u64.shown(), 66u64.shown(), 12usize.shown(), 4usize.shown(), mir::copy_terms(55, 66, 12, 4).shown());
        println!("negative_terms {} {} {} {} {}", 77u64.shown(), 88u64.shown(), 4isize.shown(), 4isize.shown(), mir::negative_terms(77, 88, 4, 4).shown());
        println!("zero_object_copy {}", mir::zero_object_copy().shown());
        println!("distance_same_array {}", mir::distance_same_array().shown());
    "#;
    compare(
        mir,
        &[
            "offset_terms",
            "with_addr_terms",
            "copy_terms",
            "negative_terms",
            "zero_object_copy",
            "distance_same_array",
        ],
        calls,
        &[
            "offset_terms",
            "with_addr_terms",
            "copy_terms",
            "negative_terms",
            "zero_object_copy",
            "distance_same_array",
        ],
    );
}

#[test]
fn pointer_distance_traps_when_provenance_is_unknown() {
    let mir = r#"
        fn distance_dangling() -> isize {
            term t0 = [u64; 1]
            let _0: non_null let _1: raw_pointer let _2: raw_pointer
            let _3: raw_pointer let _4: raw_pointer let _5: raw_pointer let _6: raw_pointer
            let _7: isize let _8: usize
            with_storage _0: t0 {
                _1 = address_of *(_0: t0)[0:usize]
                _2 = address_of *(_0: t0)[0:usize]
                _8 = 8:usize
                _3 = intrinsic with_addr(0:raw_pointer, _8)
                _8 = 4:usize
                _4 = intrinsic with_addr(0:raw_pointer, _8)
                _5 = intrinsic select<raw_pointer>(0:bool, _1, _3)
                _6 = intrinsic select<raw_pointer>(0:bool, _2, _4)
                _7 = intrinsic distance(_5, _6)
                return _7
            }
        }
        fn distance_distinct() -> isize {
            term t0 = [u64; 1]
            let _0: non_null let _1: non_null let _2: raw_pointer let _3: raw_pointer let _4: isize
            with_storage _0: t0 {
                with_storage _1: t0 {
                    _2 = address_of *(_0: t0)[0:usize]
                    _3 = address_of *(_1: t0)[0:usize]
                    _4 = intrinsic distance(_2, _3)
                    return _4
                }
            }
        }
        fn offset_misaligned(_0: u64, _1: isize) -> u64 {
            term t0 = [u64; 1]
            let _2: non_null let _3: raw_pointer let _4: raw_pointer let _5: u64
            with_storage _2: t0 {
                store *(_2: t0)[0:usize] = _0
                _3 = address_of *(_2: t0)[0:usize]
                _4 = intrinsic offset(_3, _1)
                _5 = load *(_4: u64)
                return _5
            }
        }
        fn distance_field() -> isize {
            term t0 = Pair
            let _0: non_null let _1: raw_pointer let _2: raw_pointer let _3: isize
            with_storage _0: t0 {
                _1 = address_of *(_0: t0).0.0
                _2 = address_of *(_0: t0).0.1
                _3 = intrinsic distance(_2, _1)
                return _3
            }
        }
        fn oversized_object_copy() -> unit {
            term t0 = Pair term t1 = Quad
            let _0: non_null let _1: usize let _2: unit
            with_storage _0: t0 {
                _1 = size_of t1
                _2 = bulk copy_bytes(_0, _0, _1)
                return _2
            }
        }
        type Pair { variant(u32, u32) }
        type Quad { variant(u32, u32, u32, u32) }
    "#;
    let folder = tempfile::tempdir().expect("a folder");
    let files: Vec<_> = KINDS
        .into_iter()
        .enumerate()
        .map(|(at, options)| {
            let file = folder.path().join(format!("trap{at}.wasm"));
            std::fs::write(
                &file,
                translate(
                    mir,
                    &[
                        "distance_dangling",
                        "distance_distinct",
                        "distance_field",
                        "offset_misaligned",
                        "oversized_object_copy",
                    ],
                    options,
                )
                .expect("a module"),
            )
            .expect("a file");
            file.to_string_lossy().into_owned()
        })
        .collect();
    for seen in run::everywhere("traps.mjs", &json!(files).to_string()) {
        assert_eq!(
            seen,
            json!([
                { "dangling": "unreachable", "distinct": "unreachable", "field": "unreachable", "misaligned": "trap", "oversized": "trap" },
                { "dangling": "unreachable", "distinct": "unreachable", "field": "unreachable", "misaligned": "trap", "oversized": "trap" },
                { "dangling": "unreachable", "distinct": "unreachable", "field": "unreachable", "misaligned": "trap", "oversized": "trap" },
                { "dangling": "unreachable", "distinct": "unreachable", "field": "unreachable", "misaligned": "trap", "oversized": "trap" },
            ])
        );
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
