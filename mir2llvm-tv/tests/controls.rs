//! That the check sees each kind of mistake that a translator could make. Each control is a small function of MIR and the module that
//! `mir2llvm` writes for it, with one thing wrong in that text. Some errors stop the parser or the walk. For a failed goal the solvers
//! have to give a counterexample in the model.

use mir2llvm::{Facts, NativeOptions, NativeTarget, Options, Request, Target, UnprovedProgram};
use mir2llvm_tv::module::Report;
use mir2llvm_tv::subject;
use mir2llvm_tv::verdict::{Finding, Kind, Verdict, dump, settle};
use rattle_ir::parse::parse;
use rattle_lower::lines::{Lines, Written};
use std::process::Command;

fn walk(mir: &str, module: &str) -> Result<Vec<Report>, String> {
    subject::walk(&parse(mir)?, module, &["t::f".to_string()])
}

fn verdicts(mir: &str, module: &str) -> Vec<Verdict> {
    let reports = walk(mir, module).expect("both have rules");
    let (mut all, _) = settle(&[reports], 20, None).expect("the solvers answer");
    all.remove(0)
}

fn translate(mir: &str) -> String {
    let request = Request {
        exports: &["t::f".to_string()],
        ..Request::default()
    };
    let options = NativeOptions {
        facts: Facts::ALL,
        ..NativeOptions::new(NativeTarget::LinuxX64)
    };
    mir2llvm::translate(
        UnprovedProgram::new(&parse(mir).expect("it is MIR")).assume_proven_for_testing(),
        &request,
        options,
    )
    .expect("it has a translation")
    .text
}

#[test]
fn module_contracts_are_required() {
    let mir = "fn t::f() -> u32 { abort oops }";
    let module = validates(mir);
    for prefix in [
        "target triple",
        "target datalayout",
        "attributes #0",
        "declare void @mir2llvm_abort",
    ] {
        let line = module.lines().find(|s| s.starts_with(prefix)).unwrap();
        let why = walk(mir, &module.replace(line, "")).unwrap_err();
        assert!(
            why.contains(prefix.strip_prefix("declare void ").unwrap_or(prefix)),
            "{why}"
        );
        let why = walk(mir, &format!("{module}\n{line}")).unwrap_err();
        assert!(why.contains("duplicate"), "{why}");
    }
    for name in ["malloc", "calloc", "realloc", "free"] {
        let attr = format!("no-builtin-{name}");
        let why = walk(mir, &module.replace(&format!(" \"{attr}\""), "")).unwrap_err();
        assert!(why.contains(&attr), "{why}");
    }
    for wrong in [
        "call i32 @mir2llvm_abort()",
        "call void @mir2llvm_abort(i32 1)",
    ] {
        let why = walk(mir, &module.replace("call void @mir2llvm_abort()", wrong)).unwrap_err();
        assert!(why.contains("declaration of @mir2llvm_abort"), "{why}");
    }
}

#[test]
fn jni_pointer_steps_do_not_enable_other_gep_types() {
    let module = translate("fn t::f(_0: raw_pointer) -> raw_pointer { return _0 }");
    let with_step = |ty: &str| {
        let changed = module.replacen(
            "entry:\n",
            &format!("entry:\n  %slot = getelementptr {ty}, ptr %a0, i64 230\n"),
            1,
        );
        assert_ne!(changed, module);
        mir2llvm_tv::llvm::parse(&changed)
    };
    with_step("ptr").unwrap();
    for ty in ["i16", "i32", "i64", "double"] {
        let why = with_step(ty).unwrap_err();
        assert!(why.contains("no rule for steps of"), "{ty}: {why}");
    }
}

#[test]
fn hardware_calls_require_the_right_target_and_feature() {
    use Target::Wasm32;
    let [x64, arm64] = [NativeTarget::LinuxX64, NativeTarget::LinuxArm64].map(Target::Native);
    let program = parse("fn t::f() -> u32 { return 1:u32 }").unwrap();
    let request = Request {
        exports: &["t::f".into()],
        ..Default::default()
    };
    let check = |target, attrs: &str, call: &str| {
        let options = Options::new(target);
        let module = mir2llvm::translate(&program, &request, options)
            .unwrap()
            .text;
        let body = module.replacen("entry:\n", &format!("entry:\n  %extra = call {call}\n"), 1);
        assert_ne!(body, module);
        let module = body;
        let line = module
            .lines()
            .find(|line| line.starts_with("attributes #0"))
            .unwrap();
        let wrong = module.replace(
            line,
            &format!("{}{} }}", line.strip_suffix(" }").unwrap(), attrs),
        );
        mir2llvm_tv::llvm::parse(&wrong)
    };
    let flags = |list: &str| format!(" \"target-features\"=\"{list}\"");
    let shuffle = "<16 x i8> @llvm.x86.ssse3.pshuf.b.128(<16 x i8> zeroinitializer, <16 x i8> zeroinitializer)";
    for (native, feature, call) in [
        (x64, "ssse3", shuffle),
        (x64, "bmi2", "i32 @llvm.x86.bmi.pdep.32(i32 1, i32 1)"),
        (x64, "bmi2", "i64 @llvm.x86.bmi.pext.64(i64 1, i64 1)"),
        (
            x64,
            "pclmul",
            "<2 x i64> @llvm.x86.pclmulqdq(<2 x i64> zeroinitializer, <2 x i64> zeroinitializer, i8 0)",
        ),
        (
            x64,
            "sha",
            "<4 x i32> @llvm.x86.sha256msg1(<4 x i32> zeroinitializer, <4 x i32> zeroinitializer)",
        ),
        (
            arm64,
            "aes",
            "<16 x i8> @llvm.aarch64.neon.pmull64(i64 1, i64 1)",
        ),
        (
            arm64,
            "sha2",
            "<4 x i32> @llvm.aarch64.crypto.sha256su0(<4 x i32> zeroinitializer, <4 x i32> zeroinitializer)",
        ),
        (
            Wasm32,
            "simd128",
            "<16 x i8> @llvm.wasm.swizzle(<16 x i8> zeroinitializer, <16 x i8> zeroinitializer)",
        ),
    ] {
        let enabled = flags(&format!("-{feature},+{feature},-not{feature}"));
        check(native, &enabled, call).unwrap();
        for target in [x64, arm64, Wasm32] {
            let attrs = if target == native { "" } else { &enabled };
            let why = check(target, attrs, call).unwrap_err();
            assert!(why.contains(&format!("+{feature}")), "{why}");
        }
        let disabled = flags(&format!("+{feature},-{feature}"));
        assert!(check(native, &disabled, call).is_err());
        if native == arm64 {
            for cpu in ["apple-m1", "neoverse-n1"] {
                let attrs = format!(" \"target-cpu\"=\"{cpu}\"");
                check(native, &attrs, call).unwrap();
                assert!(check(native, &(attrs + &flags(&format!("-{feature}"))), call).is_err());
            }
        }
    }
    // Generic AArch64 has NEON, until a flag takes it or what it needs away.
    for count in [8, 16] {
        let table = format!(
            "<{count} x i8> @llvm.aarch64.neon.tbl1.v{count}i8(<16 x i8> zeroinitializer, <{count} x i8> zeroinitializer)"
        );
        check(arm64, "", &table).unwrap();
        check(arm64, &flags("-neon,+neon"), &table).unwrap();
        for wrong in [
            flags("-neon"),
            flags("-fp-armv8"),
            " \"target-cpu\"=\"unknown\"".into(),
        ] {
            let why = check(arm64, &wrong, &table).unwrap_err();
            assert!(why.contains("+neon"), "{why}");
        }
        for target in [x64, Wasm32] {
            assert!(check(target, &flags("+neon"), &table).is_err());
        }
    }
    let cpu = " \"target-cpu\"=\"x86-64-v3\"";
    check(x64, cpu, shuffle).unwrap();
    for list in ["-sse3", "+avx2,-ssse3", "+ssse3,", "ssse3"] {
        assert!(check(x64, &format!("{cpu}{}", flags(list)), shuffle).is_err());
    }
}

#[test]
fn pointer_provenance_casts_are_not_interchangeable() {
    let exposed = "fn t::f(_0: raw_pointer) -> raw_pointer {
        let _1: usize let _2: raw_pointer
        _1 = intrinsic expose_provenance(_0)
        _2 = intrinsic with_exposed_provenance(_1)
        return _2
    }";
    let with_addr = "fn t::f(_0: raw_pointer, _1: raw_pointer) -> raw_pointer {
        let _2: usize let _3: raw_pointer
        _2 = intrinsic addr(_1)
        _3 = intrinsic with_addr(_0, _2)
        return _3
    }";
    for (mir, from, to) in [
        (exposed, "ptrtoint", "ptrtoaddr"),
        (with_addr, "ptrtoaddr ptr %a1", "ptrtoint ptr %a1"),
        (
            with_addr,
            "getelementptr i8, ptr %a0, i64 %v3",
            "inttoptr i64 %v1 to ptr",
        ),
        (
            with_addr,
            "getelementptr i8, ptr %a0",
            "getelementptr i8, ptr %a1",
        ),
    ] {
        let module = validates(mir);
        assert_eq!(module.matches(from).count(), 1, "{module}");
        let all = verdicts(mir, &module.replace(from, to));
        assert!(
            all.iter().any(|v| v.kind == Kind::Failed
                && v.findings.iter().any(|f| f.why.contains("provenance"))),
            "{all:?}"
        );
    }
}

#[test]
fn memory_access_rejects_a_pointer_reaching_another_parameter() {
    let mir = "fn t::f(_0: non_null, _1: non_null) -> u8 {
        term t0 = [u8; 1]
        let _2: usize let _3: non_null let _4: t0 let _5: u8
        _2 = intrinsic addr(_0)
        _3 = intrinsic with_addr(_0, _2)
        _4 = load *(_3: t0)
        _5 = extract _4.0.0
        return _5
    }";
    let module = validates(mir);
    let wrong = module.replacen("ptrtoaddr ptr %a0", "ptrtoaddr ptr %a1", 1);
    assert_ne!(wrong, module);
    let all = verdicts(mir, &wrong);
    assert!(
        all.iter().any(|v| {
            v.kind == Kind::Failed
                && v.findings
                    .iter()
                    .any(|f| f.why.contains("ptrtoaddr") || f.why.contains("WithAddr"))
        }),
        "{all:?}"
    );
}

#[test]
fn equal_addresses_do_not_authorize_access_through_another_parameter() {
    let mir = "fn t::f(_0: non_null, _1: non_null) -> u8 {
        term t0 = [u8; 1]
        let _2: usize let _3: usize let _4: raw_pointer let _5: t0 let _6: u8
        _2 = intrinsic addr(_0)
        _3 = intrinsic addr(_1)
        _4 = intrinsic with_addr(_0, _3)
        _5 = load *(_1: t0)
        _6 = extract _5.0.0
        return _6
    }";
    let module = validates(mir);
    let wrong = module.replace(
        "%v6 = load i8, ptr %a1, align 1",
        "%v6 = load i8, ptr %v5, align 1",
    );
    assert_ne!(wrong, module);
    let all = verdicts(mir, &wrong);
    assert!(
        all.iter().any(|v| {
            v.kind == Kind::Failed
                && v.findings
                    .iter()
                    .any(|f| f.why.contains("touches 1 bytes where MIR touches nothing"))
        }),
        "{all:?}"
    );
}

#[test]
fn dereferences_require_exposure_on_every_path() {
    for (operation, verb) in [
        ("_5 = load *(_4: u8)", "loads"),
        ("store *(_4: u8) = 1:u8", "stores"),
        ("_6 = load *(_4: t0) store *(_1: t0) = _6", "copies"),
        ("_6 = load *(_1: t0) store *(_4: t0) = _6", "writes"),
    ] {
        let mir = format!(
            "fn t::f(_0: non_null, _1: non_null, _2: bool) -> u32 {{
                term t0 = [u64; 8]
                let _3: usize let _4: raw_pointer let _5: u8 let _6: t0
                _3 = intrinsic expose_provenance(_0)
                _4 = intrinsic with_exposed_provenance(_3)
                {operation}
                return 0:u32
            }}"
        );
        validates(&mir);
        for replacement in [
            "_3 = intrinsic addr(_0)",
            "cond _2 { _3 = intrinsic expose_provenance(_0) } _3 = intrinsic addr(_0)",
        ] {
            let missing = mir.replace("_3 = intrinsic expose_provenance(_0)", replacement);
            let module = translate(&missing);
            let all = verdicts(&missing, &module);
            let reason = format!("{verb} through a pointer without provenance");
            assert!(
                all.iter().any(|v| v.kind == Kind::Failed
                    && v.findings.iter().any(|f| f.why.contains(&reason))),
                "{reason}: {all:?}\n{module}"
            );
        }
    }
}

#[track_caller]
fn fails_provenance(mir: &str) {
    let module = translate(mir);
    let all = verdicts(mir, &module);
    assert!(
        all.iter()
            .any(|v| v.kind == Kind::Failed
                && v.findings.iter().any(|f| f.why.contains("provenance"))),
        "{all:?}\n{module}"
    );
}

const JOIN: &str = "cond _1 { _2 = address_of *(_0: u8) } else { _2 = 0:raw_pointer }";
const LOAD: &str = "_5 = load *(_2: u8)";
const INVALID: [&str; 2] = [
    "intrinsic offset(0:raw_pointer, 1:isize)",
    "intrinsic with_exposed_provenance(1:usize)",
];

fn guarded(pointer: &str, operation: &str) -> String {
    format!(
        "fn t::f(_0: non_null, _1: bool) -> u8 {{
        let _2: raw_pointer let _3: usize let _4: bool let _5: u8
        let _6: raw_pointer let _7: raw_pointer let _8: bool let _9: unit
        {pointer}
        _3 = intrinsic addr(_2)
        _4 = ne usize _3, 0:usize
        cond _4 {{ {operation} return _5 }}
        return 0:u8
    }}"
    )
}

#[test]
fn guarded_nullable_pointer() {
    let select = "_6 = address_of *(_0: u8) _7 = 0:raw_pointer
        _2 = intrinsic select<raw_pointer>(_1, _6, _7)";
    let spill = format!("{select} _2 = _2");
    let exposed = format!(
        "{select} _3 = intrinsic expose_provenance(_2)
        _2 = intrinsic with_exposed_provenance(_3)"
    );
    for pointer in [JOIN, select, &spill, &exposed] {
        let mir = guarded(pointer, LOAD);
        validates(&mir);
        validates(&mir.replace("cond _4", "cond _1"));
        fails_provenance(&mir.replace("ne usize", "eq usize"));
        fails_provenance(&mir.replace("cond _4", "cond 1:bool"));
        for invalid in INVALID {
            fails_provenance(&mir.replace("0:raw_pointer", invalid));
        }
    }
    let flag = "cond _1 { _8 = 1:bool _2 = address_of *(_0: u8) }
        else { _8 = 0:bool _2 = 0:raw_pointer }";
    let mir = guarded(flag, LOAD).replace("cond _4", "cond _8");
    validates(&mir);
    fails_provenance(&mir.replace("_8 = 0:bool", "_8 = 1:bool"));
}

#[test]
fn selected_spill_slots_keep_provenance() {
    use mir2llvm_tv::rope::{Piece, Provenance, Rope};
    use mir2llvm_tv::term::Terms;

    for width in [32, 64] {
        let mut t = Terms::new(width);
        let address = t.any_word();
        let word = u64::from(width / 8);

        // Plain integer terms, memset fills, and partial holes never forge provenance.
        let plain_int = Rope::term(&t, address);
        assert!(plain_int.provenance(&mut t, address).is_none());
        let mut fill = Rope::new();
        fill.push(word, Piece::Fill(t.constant(0, 8)));
        assert!(fill.provenance(&mut t, address).is_none());
        let half = t.constant(0, width / 2);
        let mut partial_hole = Rope::new();
        partial_hole.push_term(&t, half);
        partial_hole.push(word / 2, Piece::Hole);
        assert!(partial_hole.provenance(&mut t, address).is_none());

        let prov = Provenance::new(&mut t, address);
        let mut valid_ptr = Rope::new();
        valid_ptr.push_pointer(&t, address, Some(prov));
        let mut missing = Rope::new();
        missing.push_pointer(&t, address, None);
        let cond = t.variable(1);
        for (yes, no, valid) in [
            (&valid_ptr, &missing, cond),
            (&missing, &valid_ptr, t.not(cond)),
        ] {
            let bytes = Rope::pick(&mut t, cond, yes, no).unwrap();
            let (bits, p) = bytes.pointer_at(&mut t, 0, valid_ptr.len()).unwrap();
            let p = p.unwrap();
            assert_eq!((bits, p.origin, p.valid), (address, address, valid));
            let partial = bytes.part(&mut t, 0, 1).unwrap();
            assert!(partial.pointer_at(&mut t, 0, 1).unwrap().1.is_none());
        }
    }
}

fn swap_select_ptrs(module: &str, cond: &str) -> String {
    let prefix = format!("select i1 {cond}, ptr ");
    let line = module
        .lines()
        .find(|l| l.contains(&prefix))
        .expect("select on pointer");
    let (_, rest) = line.split_once(&prefix).unwrap();
    let (first, rest) = rest.split_once(", ptr ").unwrap();
    let second = rest.split(',').next().unwrap().trim();
    let swapped = line.replace(
        &format!("ptr {first}, ptr {second}"),
        &format!("ptr {second}, ptr {first}"),
    );
    assert_ne!(swapped, line);
    module.replacen(line, &swapped, 1)
}

#[test]
fn only_the_selected_origin_may_reach_a_parameter() {
    let mir = "fn t::f(_0: non_null, _1: non_null, _2: bool) -> u8 {
        let _3: usize let _4: raw_pointer let _5: raw_pointer let _6: u8
        _3 = intrinsic addr(_1)
        _4 = intrinsic with_addr(_0, _3)
        _5 = address_of *(_1: u8)
        _5 = intrinsic select<raw_pointer>(_2, _5, _4)
        cond _2 { _6 = load *(_5: u8) return _6 }
        return 0:u8
    }";
    let module = validates(mir);
    // MIR itself selecting _4 is faithfully translated when LLVM also selects _4 (#963).
    validates(&mir.replace("_2, _5, _4", "_2, _4, _5"));
    // Swapping the select arms in LLVM keeps the same address (_1) but gives the wrong origin (_0).
    let wrong = swap_select_ptrs(&module, "%a2");
    let all = verdicts(mir, &wrong);
    assert!(
        all.iter()
            .any(|v| v.kind == Kind::Failed
                && v.findings.iter().any(|f| f.why.contains("provenance"))),
        "{all:?}\n{wrong}"
    );
}

#[test]
fn bulk_runs_require_provenance_only_when_nonempty() {
    for operation in [
        "_6 = bulk fill_bytes(_4, 0:u8, SIZE)",
        "_6 = bulk copy_bytes(_4, _1, SIZE)",
        "_6 = bulk copy_nonoverlapping(_1, _4, SIZE)",
        "_7 = bulk compare_bytes(_4, _1, SIZE)",
        "_7 = bulk compare_bytes(_1, _4, SIZE)",
    ] {
        let mir = format!(
            "fn t::f(_0: non_null, _1: non_null, _2: bool, _3: usize) -> u8 {{
            let _4: raw_pointer let _5: raw_pointer let _6: unit let _7: i8 let _8: usize
            _5 = address_of *(_0: u8)
            _4 = intrinsic with_exposed_provenance(1:usize)
            _4 = intrinsic select<raw_pointer>(_2, _5, _4)
            cond _2 {{ {operation} }}
            return 0:u8
        }}"
        );
        for size in ["1:usize", "_3"] {
            let guarded = mir.replace("SIZE", size);
            validates(&guarded);
            let bad = guarded.replace("cond _2", "cond 1:bool");
            fails_provenance(&bad);
            // Same address (_0) with foreign origin (_1) swapped in LLVM must fail.
            let foreign_mir = guarded.replace(
                "_4 = intrinsic with_exposed_provenance(1:usize)",
                "_8 = intrinsic addr(_0) _4 = intrinsic with_addr(_1, _8)",
            );
            let foreign_mod = validates(&foreign_mir);
            let wrong = swap_select_ptrs(&foreign_mod, "%a2");
            let all = verdicts(&foreign_mir, &wrong);
            assert!(
                all.iter().any(|v| v.kind == Kind::Failed
                    && v.findings.iter().any(|f| f.why.contains("provenance"))),
                "{all:?}\n{wrong}"
            );
        }
        validates(
            &mir.replace("SIZE", "0:usize")
                .replace("cond _2", "cond 1:bool"),
        );
    }
}

#[test]
fn repeated_pointers_keep_provenance() {
    let mir = "fn t::f(_0: non_null, _1: bool) -> u8 {
        term t0 = [raw_pointer; 17]
        let _2: raw_pointer let _3: t0 let _4: u8
        _2 = address_of *(_0: u8)
        _2 = intrinsic select<raw_pointer>(_1, _2, 0:raw_pointer)
        _3 = intrinsic repeat<t0>(_2)
        _2 = extract _3.0.0
        cond _1 { _4 = load *(_2: u8) return _4 }
        return 0:u8
    }";
    validates(mir);
    fails_provenance(&mir.replace("cond _1", "cond 1:bool"));
    let joined = mir.replace("_3 = intrinsic repeat<t0>(_2)", "cond _1 { _3 = intrinsic repeat<t0>(_2) } else { _3 = intrinsic repeat<t0>(0:raw_pointer) }");
    let all = verdicts(&joined, &translate(&joined));
    assert!(
        all.iter().any(|v| v.kind == Kind::Refused
            && v.findings.iter().any(|f| f
                .why
                .contains("renewing a repeated array with pointer provenance"))),
        "{all:?}"
    );
}

#[test]
fn joined_addresses_can_be_loaded_or_derived() {
    validates(&guarded(
        &JOIN.replace("address_of *(_0: u8)", "load *(_0: raw_pointer)"),
        LOAD,
    ));
    let aggregate = "type t::S { variant(raw_pointer, usize) }
        fn t::f(_0: non_null, _1: bool) -> u8 {
            term t0 = t::S
            let _2: raw_pointer let _3: t0 let _4: u8
            _2 = intrinsic offset(_0, 1:isize)
            cond _1 { _3 = construct t0.0(_2, 2:usize) }
            else { _3 = construct t0.0(_2, 1:usize) }
            _2 = extract _3.0.0
            _4 = load *(_2: u8)
            return _4
        }";
    validates(aggregate);
    let cursor = "fn t::f(_0: non_null, _1: bool) -> u8 {
        let _2: raw_pointer let _3: u8
        _2 = intrinsic offset(_0, 1:isize)
        loop {
            _3 = load *(_2: u8)
            cond _1 { return _3 }
            _2 = intrinsic offset(_2, 1:isize)
        }
    }";
    validates(cursor);
}

#[test]
fn an_enum_tag_guards_its_pointer_payload() {
    let mir = "type t::S { variant() variant(raw_pointer) tag u8 }
        fn t::f(_0: non_null, _1: bool) -> u8 {
            term t0 = t::S
            let _2: raw_pointer let _3: t0 let _4: u8 let _5: u32 let _6: bool
            _2 = intrinsic offset(_0, 1:isize)
            cond _1 { _3 = construct t0.1(_2) } else { _3 = construct t0.0() }
            _5 = variant_of _3
            _6 = eq u32 _5, 1:u32
            cond _6 { _2 = extract _3.1.0 _4 = load *(_2: u8) return _4 }
            return 0:u8
        }";
    validates(mir);
    validates(
        &mir.replace("variant()", "variant(u32)")
            .replace("t0.0()", "t0.0(1:u32)"),
    );
    let round = mir
        .replace(
            "cond _1 { _3 = construct t0.1(_2) } else { _3 = construct t0.0() }",
            "_3 = construct t0.0() loop {",
        )
        .replace("return 0:u8", "_3 = construct t0.1(_2) }");
    validates(&round);
    validates(
        &round
            .replace("variant()", "variant(u32)")
            .replace("t0.0()", "t0.0(1:u32)"),
    );
    fails_provenance(&round.replace(
        "intrinsic offset(_0, 1:isize)",
        "intrinsic with_exposed_provenance(1:usize)",
    ));
}

#[test]
fn nullable_loop_copies_and_exits() {
    let copied = "fn t::f(_0: non_null, _1: bool) -> u8 {
        let _2: raw_pointer let _3: raw_pointer let _4: usize let _5: bool let _6: u8
        _2 = 0:raw_pointer
        _3 = address_of *(_0: u8)
        loop {
            _4 = intrinsic addr(_3)
            _5 = ne usize _4, 0:usize
            cond _5 { _6 = load *(_3: u8) cond _1 { return _6 } }
            _3 = _2
            _2 = address_of *(_0: u8)
        }
    }";
    validates(copied);
    let exit = "fn t::f(_0: non_null, _1: bool) -> u8 {
        let _2: raw_pointer let _3: usize let _4: bool let _5: u8
        _2 = address_of *(_0: u8)
        block { loop { cond _1 { exit 1 } _2 = 0:raw_pointer } }
        _3 = intrinsic addr(_2)
        _4 = ne usize _3, 0:usize
        cond _4 { _5 = load *(_2: u8) return _5 }
        return 0:u8
    }";
    validates(exit);
    fails_provenance(&exit.replace("cond _4", "cond 1:bool"));
}

#[test]
fn atomic_pointer_provenance() {
    for operation in [
        "_5 = intrinsic atomic_load.seq_cst<u8>(_2)",
        "_9 = intrinsic atomic_store.seq_cst<u8>(_2, 1:u8) _5 = 0:u8",
        "_5 = intrinsic fetch.add.wrapping.seq_cst<u8>(_2, 1:u8)",
        "_5 = intrinsic compare_exchange.seq_cst<u8>(_2, 1:u8, 2:u8)",
    ] {
        let mir = guarded(JOIN, operation);
        validates(&mir);
        fails_provenance(&mir.replace("cond _4", "cond 1:bool"));
        fails_provenance(&guarded(
            "_2 = intrinsic with_exposed_provenance(1:usize)",
            operation,
        ));
    }
}

#[test]
fn loop_pointer_provenance() {
    let round = |entry: &str, back: &str| {
        format!(
            "fn t::f(_0: non_null, _1: bool) -> u8 {{
        let _2: raw_pointer let _3: usize let _4: bool let _5: u8
        _2 = {entry}
        loop {{
            _3 = intrinsic addr(_2)
            _4 = ne usize _3, 0:usize
            cond _4 {{ _5 = load *(_2: u8) return _5 }}
            _2 = {back}
        }}
    }}"
        )
    };
    let valid = "address_of *(_0: u8)";
    validates(&round("0:raw_pointer", valid));
    let selected = round(
        "intrinsic select<raw_pointer>(_1, _6, 0:raw_pointer)",
        valid,
    )
    .replace(
        "let _5: u8",
        "let _5: u8 let _6: raw_pointer _6 = address_of *(_0: u8)",
    );
    validates(&selected);
    fails_provenance(&selected.replace("0:raw_pointer)", "_7)").replace(
        "let _6: raw_pointer",
        "let _6: raw_pointer let _7: raw_pointer _7 = intrinsic with_exposed_provenance(1:usize)",
    ));
    let reset = round(valid, "0:raw_pointer");
    validates(&reset);
    for bad in INVALID {
        fails_provenance(&round("0:raw_pointer", bad));
        fails_provenance(&round(bad, valid));
    }
    let reset = "fn t::f(_0: non_null, _1: bool) -> u8 {
        let _2: raw_pointer let _3: usize let _4: bool let _5: u8
        _2 = address_of *(_0: u8)
        loop {
            cond _1 { _2 = 0:raw_pointer }
            _3 = intrinsic addr(_2)
            _4 = ne usize _3, 0:usize
            cond _4 { _5 = load *(_2: u8) return _5 }
        }
    }";
    validates(reset);
    fails_provenance(&reset.replace("cond _4", "cond 1:bool"));
}

#[test]
fn loop_scratch_copied_after_a_join() {
    let mir = "fn t::f(_0: non_null, _1: bool) -> u8 {
        let _2: raw_pointer let _3: raw_pointer let _4: u8
        loop {
            cond _1 { _2 = address_of *(_0: u8) } else { _2 = 0:raw_pointer }
            _3 = _2
            _3 = _2
            cond _1 { _4 = load *(_3: u8) return _4 }
        }
    }";
    validates(mir);
    fails_provenance(&mir.replace("cond _1 { _4", "cond 1:bool { _4"));
}

#[test]
fn with_addr_cannot_launder_an_origin() {
    // Same numeric address (_1), but MIR keeps origin _1 while buggy LLVM substitutes _6 (origin _0)
    // across a join, on a loop back edge, or on both loop entry and back edge.
    for body in [
        "cond _2 { _4 = address_of *(_1: u8) }
         _5 = load *(_4: u8) return _5",
        "loop {
            cond _2 { _5 = load *(_4: u8) return _5 }
            _4 = address_of *(_1: u8)
        }",
    ] {
        let mir = format!(
            "fn t::f(_0: non_null, _1: non_null, _2: bool) -> u8 {{
            let _3: usize let _4: raw_pointer let _5: u8 let _6: raw_pointer
            _3 = intrinsic addr(_1)
            _6 = intrinsic with_addr(_0, _3)
            _4 = address_of *(_1: u8)
            {body}
        }}"
        );
        let module = validates(&mir);
        let gep_line = module
            .lines()
            .find(|l| l.contains("getelementptr i8, ptr %a0,"))
            .unwrap();
        let foreign_reg = gep_line.trim().split(" = ").next().unwrap();
        let store_lines: Vec<&str> = module
            .lines()
            .filter(|l| l.contains("store ptr %a1, ptr "))
            .collect();
        assert!(store_lines.len() >= 2, "{module}");
        // Replace the branch/back-edge store of %a1 with the foreign-provenance register.
        let last_store = *store_lines.last().unwrap();
        let pos = module.rfind(last_store).unwrap();
        let mut wrong = module.clone();
        wrong.replace_range(
            pos..pos + last_store.len(),
            &last_store.replace("store ptr %a1,", &format!("store ptr {foreign_reg},")),
        );
        assert_ne!(wrong, module);
        let all = verdicts(&mir, &wrong);
        assert!(
            all.iter().any(|v| v.kind == Kind::Failed
                && v.findings.iter().any(|f| f.why.contains("provenance"))),
            "{all:?}\n{wrong}"
        );
        // Also replace EVERY store of %a1 (both entry and back edge).
        let wrong_all = module.replace("store ptr %a1,", &format!("store ptr {foreign_reg},"));
        let all_both = verdicts(&mir, &wrong_all);
        assert!(
            all_both.iter().any(|v| v.kind == Kind::Failed
                && v.findings.iter().any(|f| f.why.contains("provenance"))),
            "{all_both:?}\n{wrong_all}"
        );
    }
}

#[test]
fn a_loop_cannot_restore_a_missing_pointer_origin() {
    let mir = "fn t::f(_0: non_null) -> u8 {
        let _1: raw_pointer let _2: usize let _3: bool let _4: u8
        _1 = address_of *(_0: u8)
        _2 = intrinsic addr(_0)
        _3 = 0:bool
        loop {
            _4 = load *(_1: u8)
            cond _3 { return _4 } else {}
            _1 = intrinsic with_exposed_provenance(_2)
            _3 = 1:bool
        }
    }";
    validates(&mir.replace("addr(_0)", "expose_provenance(_0)"));
    let all = verdicts(mir, &translate(mir));
    assert!(
        all.iter().any(|v| v.kind == Kind::Failed
            && v.findings
                .iter()
                .any(|f| f.why.contains("loop") && f.why.contains("provenance"))),
        "{all:?}"
    );
}

#[test]
fn a_join_cannot_restore_a_missing_pointer_origin() {
    let mir = "fn t::f(_0: non_null, _1: bool) -> u8 {
        let _2: usize let _3: raw_pointer let _4: u8
        _2 = intrinsic addr(_0)
        cond _1 { _3 = intrinsic with_exposed_provenance(_2) }
        else { _3 = address_of *(_0: u8) }
        _4 = load *(_3: u8)
        return _4
    }";
    validates(&mir.replace("addr(_0)", "expose_provenance(_0)"));
    let all = verdicts(mir, &translate(mir));
    assert!(
        all.iter().any(|v| v.kind == Kind::Failed
            && v.findings
                .iter()
                .any(|f| f.why.contains("loads through a pointer without provenance"))),
        "{all:?}"
    );
}

#[test]
fn spilled_pointers_at_the_same_address_keep_separate_origins() {
    let mir = "fn t::f(_0: non_null) -> u8 {
        let _1: usize let _2: raw_pointer let _3: raw_pointer let _4: u8
        _1 = intrinsic addr(_0)
        _2 = intrinsic with_exposed_provenance(_1)
        _2 = intrinsic with_exposed_provenance(_1)
        _3 = address_of *(_0: u8)
        _3 = address_of *(_0: u8)
        _4 = load *(_3: u8)
        return _4
    }";
    validates(mir);
    let missing = mir.replace("load *(_3", "load *(_2");
    let all = verdicts(&missing, &translate(&missing));
    assert!(
        all.iter().any(|v| v.kind == Kind::Failed
            && v.findings
                .iter()
                .any(|f| f.why.contains("loads through a pointer without provenance"))),
        "{all:?}"
    );
}

#[test]
fn reloaded_indexed_pointer_with_usize_index_is_valid() {
    let mir = "type t::Pair { variant(u8, u32) }
        fn t::f(_0: non_null, _1: usize) -> u32 {
            term t0 = t::Pair term t1 = [t0; 4]
            let _2: raw_pointer let _3: u32
            _2 = address_of *(_0: t1)[_1]
            _2 = address_of *(_2: t0).0.1
            _3 = load *(_2: u32)
            return _3
        }";
    validates(mir);
}

#[test]
fn ptrtoaddr_store_i64_load_ptr_cannot_forge_provenance() {
    let mir = "fn t::f(_0: non_null) -> u8 {
        let _1: usize let _2: u8
        _1 = intrinsic addr(_0)
        _2 = load *(_0: u8)
        return _2
    }";
    let module = validates(mir);
    let addr_line = module
        .lines()
        .find(|l| l.contains("ptrtoaddr ptr %a0 to i64"))
        .unwrap();
    let addr_reg = addr_line.trim().split(" = ").next().unwrap();
    let load_line = module
        .lines()
        .find(|l| l.contains("load i8, ptr %a0"))
        .unwrap();
    let forged = module
        .replacen("entry:\n", "entry:\n  %pun = alloca i64, align 8\n", 1)
        .replacen(
            load_line,
            &format!(
                "  store i64 {addr_reg}, ptr %pun, align 8\n  %forged = load ptr, ptr %pun, align 8\n{}",
                load_line.replace("ptr %a0", "ptr %forged")
            ),
            1,
        );
    assert_ne!(forged, module);
    let all = verdicts(mir, &forged);
    assert!(
        all.iter().any(|v| v.kind == Kind::Failed
            && v.findings
                .iter()
                .any(|f| f.why.contains("loads through a pointer without provenance"))),
        "{all:?}\n{forged}"
    );

    // Also reject loading a pointer's bytes as i64, spilling i64, and loading ptr.
    let mir_load = "fn t::f(_0: non_null) -> u8 {
        let _1: raw_pointer let _2: u8
        _1 = load *(_0: raw_pointer)
        _2 = load *(_1: u8)
        return _2
    }";
    let module_load = validates(mir_load);
    let ptr_load = module_load
        .lines()
        .find(|l| l.contains("load ptr, ptr %a0"))
        .unwrap();
    let ptr_reg = ptr_load.trim().split(" = ").next().unwrap();
    let forged_load = module_load
        .replacen("entry:\n", "entry:\n  %pun = alloca i64, align 8\n", 1)
        .replacen(
            ptr_load,
            &format!(
                "  %bits = load i64, ptr %a0, align 8\n  store i64 %bits, ptr %pun, align 8\n  {ptr_reg} = load ptr, ptr %pun, align 8"
            ),
            1,
        );
    assert_ne!(forged_load, module_load);
    let all = verdicts(mir_load, &forged_load);
    assert!(
        all.iter().any(|v| v.kind == Kind::Failed
            && v.findings
                .iter()
                .any(|f| f.why.contains("loads through a pointer without provenance"))),
        "{all:?}\n{forged_load}"
    );
}

#[test]
fn unoffset_pointer_join_and_loop_with_uninit_arm_require_guard() {
    let mir_join = "fn t::f(_0: non_null, _1: bool) -> u8 {
        let _2: raw_pointer let _3: u8
        cond _1 { _2 = _0 } else {}
        _3 = load *(_2: u8)
        return _3
    }";
    validates(&mir_join.replace(
        "_3 = load *(_2: u8)\n        return _3",
        "cond _1 { _3 = load *(_2: u8) return _3 } return 0:u8",
    ));
    fails_provenance(mir_join);

    let mir_mu_join = "fn t::f(_0: non_null, _1: bool) -> u8 {
        term t0 = maybe_uninit raw_pointer
        let _2: t0 let _3: raw_pointer let _4: u8
        cond _1 { _2 = intrinsic transmute<raw_pointer, t0>(_0) }
        else { _2 = 0:t0 }
        _3 = intrinsic transmute<t0, raw_pointer>(_2)
        _4 = load *(_3: u8)
        return _4
    }";
    validates(&mir_mu_join.replace(
        "_3 = intrinsic transmute<t0, raw_pointer>(_2)\n        _4 = load *(_3: u8)\n        return _4",
        "cond _1 { _3 = intrinsic transmute<t0, raw_pointer>(_2) _4 = load *(_3: u8) return _4 } return 0:u8",
    ));
    fails_provenance(mir_mu_join);

    let mir_mu_loop = "fn t::f(_0: non_null, _1: bool) -> u8 {
        term t0 = maybe_uninit raw_pointer
        let _2: t0 let _3: raw_pointer let _4: u8
        _2 = 0:t0
        loop {
            _3 = intrinsic transmute<t0, raw_pointer>(_2)
            _4 = load *(_3: u8)
            cond _1 { return _4 }
            _2 = intrinsic transmute<raw_pointer, t0>(_0)
        }
    }";
    fails_provenance(mir_mu_loop);

    // Positive + negative controls for un-offset Option<raw_pointer> join and loop.
    let mir_opt_join = "type t::Opt { variant() variant(raw_pointer) tag u8 }
        fn t::f(_0: non_null, _1: bool) -> u8 {
            term t0 = t::Opt
            let _2: t0 let _3: raw_pointer let _4: u8 let _5: u32 let _6: bool
            cond _1 { _2 = construct t0.1(_0) } else { _2 = construct t0.0() }
            _5 = variant_of _2
            _6 = eq u32 _5, 1:u32
            cond _6 { _3 = extract _2.1.0 _4 = load *(_3: u8) return _4 }
            return 0:u8
        }";
    validates(mir_opt_join);
    fails_provenance(&mir_opt_join.replace(
        "_2 = construct t0.1(_0)",
        "_3 = intrinsic with_exposed_provenance(1:usize) _2 = construct t0.1(_3)",
    ));

    let mir_opt_loop = "type t::Opt { variant() variant(raw_pointer) tag u8 }
        fn t::f(_0: non_null, _1: bool) -> u8 {
            term t0 = t::Opt
            let _2: t0 let _3: raw_pointer let _4: u8 let _5: u32 let _6: bool
            _2 = construct t0.0()
            loop {
                _5 = variant_of _2
                _6 = eq u32 _5, 1:u32
                cond _6 { _3 = extract _2.1.0 _4 = load *(_3: u8) return _4 }
                _2 = construct t0.1(_0)
            }
        }";
    validates(mir_opt_loop);
    fails_provenance(&mir_opt_loop.replace(
        "_2 = construct t0.1(_0)",
        "_3 = intrinsic with_exposed_provenance(1:usize) _2 = construct t0.1(_3)",
    ));
}

#[test]
fn memset_zero_pointer_load_has_no_provenance() {
    let mir = "fn t::f() -> u8 {
        term t0 = [u8; 8]
        let _0: t0 let _1: raw_pointer let _2: u8
        _0 = intrinsic repeat<t0>(0:u8)
        _1 = intrinsic transmute<t0, raw_pointer>(_0)
        _2 = load *(_1: u8)
        return _2
    }";
    let module = translate(mir);
    assert!(module.contains("llvm.memset"), "{module}");
    let all = verdicts(mir, &module);
    assert!(
        all.iter().any(|v| v.kind == Kind::Failed
            && v.findings
                .iter()
                .any(|f| f.why.contains("loads through a pointer without provenance"))),
        "{all:?}\n{module}"
    );
}

#[test]
fn partial_hole_pointer_load_has_no_provenance() {
    let mir = "fn t::f(_0: non_null, _1: bool) -> u8 {
        term t0 = maybe_uninit raw_pointer
        let _2: t0 let _3: raw_pointer let _4: u8
        cond _1 {
            _3 = intrinsic offset(_0, 1:isize)
            _2 = intrinsic transmute<raw_pointer, t0>(_3)
        } else {
            _2 = 0:t0
        }
        _3 = intrinsic transmute<t0, raw_pointer>(_2)
        _4 = load *(_3: u8)
        return _4
    }";
    let module = translate(mir);
    let undef_store = module
        .lines()
        .find(|l| l.contains("store ptr undef, ptr "))
        .expect("else arm stores undef to local _2");
    let slot_reg = undef_store
        .rsplit("ptr ")
        .next()
        .unwrap()
        .split(',')
        .next()
        .unwrap()
        .trim();
    let forged = module
        .replacen("entry:\n", "entry:\n  %part = alloca [8 x i8], align 8\n", 1)
        .replacen(
            undef_store,
            &format!(
                "  store i32 0, ptr %part, align 4\n  %bad = load ptr, ptr %part, align 8\n  store ptr %bad, ptr {slot_reg}, align 8"
            ),
            1,
        );
    assert_ne!(forged, module);
    let all = verdicts(mir, &forged);
    assert!(
        all.iter().any(|v| v.kind == Kind::Failed
            && v.findings
                .iter()
                .any(|f| f.why.contains("loads through a pointer without provenance"))),
        "{all:?}\n{forged}"
    );
}

#[test]
fn additive_sum_cannot_match_unrelated_summand_origin() {
    let mir = "fn t::f(_0: non_null, _1: non_null, _2: non_null) -> u8 {
        let _3: usize let _4: usize let _5: usize let _6: isize let _7: raw_pointer let _8: u8
        _3 = intrinsic addr(_0)
        _4 = intrinsic addr(_1)
        _5 = intrinsic addr(_2)
        _6 = intrinsic distance(_1, _2)
        _7 = intrinsic offset(_0, _6)
        _8 = load *(_7: u8)
        return _8
    }";
    let module = validates(mir);
    let reg_of = |needle: &str| {
        module
            .lines()
            .find(|l| l.contains(needle))
            .unwrap()
            .trim()
            .split(" = ")
            .next()
            .unwrap()
            .to_string()
    };
    let r0 = reg_of("ptrtoaddr ptr %a0 to i64");
    let r1 = reg_of("ptrtoaddr ptr %a1 to i64");
    let r2 = reg_of("ptrtoaddr ptr %a2 to i64");
    let gep_line = module
        .lines()
        .find(|l| l.contains("getelementptr i8, ptr %a0,"))
        .unwrap();
    let gep_reg = gep_line.trim().split(" = ").next().unwrap();

    // Substitute q (%a1, coefficient +1): %a1 + (%a0 - %a2) == %a0 + %a1 - %a2
    let wrong_q = module.replacen(
        gep_line,
        &format!(
            "  %off_q = sub i64 {r0}, {r2}\n  {gep_reg} = getelementptr i8, ptr %a1, i64 %off_q"
        ),
        1,
    );
    assert_ne!(wrong_q, module);
    let all_q = verdicts(mir, &wrong_q);
    assert!(
        all_q.iter().any(|v| v.kind == Kind::Failed
            && v.findings
                .iter()
                .any(|f| f.why.contains("touches 1 bytes where MIR touches nothing"))),
        "{all_q:?}\n{wrong_q}"
    );

    // Substitute r (%a2, coefficient -1): %a2 + (%a0 + %a1 - 2*%a2) == %a0 + %a1 - %a2
    let wrong_r = module.replacen(
        gep_line,
        &format!(
            "  %sum_pq = add i64 {r0}, {r1}\n  %two_r = add i64 {r2}, {r2}\n  %off_r = sub i64 %sum_pq, %two_r\n  {gep_reg} = getelementptr i8, ptr %a2, i64 %off_r"
        ),
        1,
    );
    assert_ne!(wrong_r, module);
    let all_r = verdicts(mir, &wrong_r);
    assert!(
        all_r.iter().any(|v| v.kind == Kind::Failed
            && v.findings
                .iter()
                .any(|f| f.why.contains("touches 1 bytes where MIR touches nothing"))),
        "{all_r:?}\n{wrong_r}"
    );
}

#[test]
fn with_addr_retains_mir_base_for_bulk_and_memory_accesses() {
    // Exact reproducer from issue #963: with_addr followed by bulk copy_bytes.
    for op in [
        "_4 = bulk copy_bytes(_3, _0, _2)",
        "_4 = bulk copy_nonoverlapping(_3, _0, _2)",
        "_4 = bulk fill_bytes(_3, 0:u8, _2)",
    ] {
        let mir = format!(
            "fn t::f(_0: raw_pointer, _1: usize, _2: usize) -> unit {{
                let _3: raw_pointer let _4: unit
                _3 = intrinsic with_addr(_0, _1)
                {op}
                return 0:unit
            }}"
        );
        validates(&mir);
    }
    let compare = "fn t::f(_0: raw_pointer, _1: usize, _2: usize) -> i8 {
        let _3: raw_pointer let _4: i8
        _3 = intrinsic with_addr(_0, _1)
        _4 = bulk compare_bytes(_3, _0, _2)
        return _4
    }";
    validates(compare);

    // with_addr across a cursor loop.
    let loop_mir = "fn t::f(_0: non_null, _1: usize, _2: bool) -> u8 {
        let _3: raw_pointer let _4: u8
        _3 = intrinsic with_addr(_0, _1)
        loop {
            _4 = load *(_3: u8)
            cond _2 { return _4 }
            _3 = intrinsic offset(_3, 1:isize)
        }
    }";
    validates(loop_mir);
}

#[test]
fn mixed_int_and_pointer_enum_loop_validates() {
    let mir = "type t::E { variant(u64) variant(raw_pointer) tag u8 }
        fn t::f(_0: non_null, _1: bool) -> u8 {
            term t0 = t::E
            let _2: t0 let _3: raw_pointer let _4: u8 let _5: u32 let _6: bool
            _2 = construct t0.0(42:u64)
            loop {
                _5 = variant_of _2
                _6 = eq u32 _5, 1:u32
                cond _6 { _3 = extract _2.1.0 _4 = load *(_3: u8) return _4 }
                _2 = construct t0.1(_0)
            }
        }";
    validates(mir);

    // Reverse entry/back-edge variants: start with Ptr, switch to Int inside loop.
    let rev = "type t::E { variant(u64) variant(raw_pointer) tag u8 }
        fn t::f(_0: non_null, _1: bool) -> u8 {
            term t0 = t::E
            let _2: t0 let _3: raw_pointer let _4: u8 let _5: u32 let _6: bool
            _2 = construct t0.1(_0)
            loop {
                _5 = variant_of _2
                _6 = eq u32 _5, 1:u32
                cond _6 { _3 = extract _2.1.0 _4 = load *(_3: u8) cond _1 { return _4 } }
                _2 = construct t0.0(7:u64)
            }
        }";
    validates(rev);

    // Negative control: unexposed pointer in Ptr variant still fails provenance.
    let bad = mir.replace(
        "_2 = construct t0.1(_0)",
        "_3 = intrinsic with_exposed_provenance(1:usize) _2 = construct t0.1(_3)",
    );
    fails_provenance(&bad);

    // Padded enum local joined before a loop, then overwritten field-by-field before every read
    // in the loop: the pointer slot is scratch, not loop-carried, and must not fail on entry.
    let scratch_loop = "type t::Opt { variant() variant(raw_pointer) tag u8 }
        fn t::f(_0: non_null, _1: bool) -> u8 {
            term t0 = t::Opt
            let _2: t0 let _3: raw_pointer let _4: u8
            cond _1 { _2 = construct t0.1(_0) } else {}
            loop {
                _2 = construct t0.1(_0)
                _3 = extract _2.1.0
                _4 = load *(_3: u8)
                cond _1 { return _4 }
            }
        }";
    validates(scratch_loop);
    // Negative control: reading the unguarded joined enum before overwriting it in the loop fails.
    let carried_bad = scratch_loop.replace("_2 = construct t0.1(_0)\n                _3", "_3");
    fails_provenance(&carried_bad);

    // Nested struct containing a tagged Int/Ptr enum in a loop (both entry orders).
    let nested_enum = "type t::E { variant(u64) variant(raw_pointer) tag u8 }
        type t::Outer { term t0 = t::E variant(t0, usize) }
        fn t::f(_0: non_null, _1: bool) -> u8 {
            term t0 = t::E term t1 = t::Outer
            let _2: t0 let _3: t1 let _4: raw_pointer let _5: u8 let _6: u32 let _7: bool
            _2 = construct t0.1(_0)
            _3 = construct t1.0(_2, 1:usize)
            loop {
                _2 = extract _3.0.0
                _6 = variant_of _2
                _7 = eq u32 _6, 1:u32
                cond _7 { _4 = extract _2.1.0 _5 = load *(_4: u8) cond _1 { return _5 } }
                _2 = construct t0.0(7:u64)
                _3 = construct t1.0(_2, 2:usize)
            }
        }";
    validates(nested_enum);
    let nested_int_first = "type t::E { variant(u64) variant(raw_pointer) tag u8 }
        type t::Outer { term t0 = t::E variant(t0, usize) }
        fn t::f(_0: non_null, _1: bool) -> u8 {
            term t0 = t::E term t1 = t::Outer
            let _2: t0 let _3: t1 let _4: raw_pointer let _5: u8 let _6: u32 let _7: bool
            _2 = construct t0.0(7:u64)
            _3 = construct t1.0(_2, 1:usize)
            loop {
                _2 = extract _3.0.0
                _6 = variant_of _2
                _7 = eq u32 _6, 1:u32
                cond _7 { _4 = extract _2.1.0 _5 = load *(_4: u8) return _5 }
                _2 = construct t0.1(_0)
                _3 = construct t1.0(_2, 2:usize)
            }
        }";
    validates(nested_int_first);
    fails_provenance(&nested_int_first.replace(
        "_2 = construct t0.1(_0)",
        "_4 = intrinsic with_exposed_provenance(1:usize) _2 = construct t0.1(_4)",
    ));

    // Option<E> (niche enum over tagged Int/Ptr enum) in loops:
    // back edge Some(Int(7)), back edge None, and entry None.
    let opt_enum_int_back = "type t::E { variant(u64) variant(raw_pointer) tag u8 }
        type t::Opt { term t0 = t::E variant() variant(t0) }
        fn t::f(_0: non_null, _1: bool) -> u8 {
            term t0 = t::E term t1 = t::Opt
            let _2: t0 let _3: t1 let _4: raw_pointer let _5: u8 let _6: u32 let _7: bool
            _2 = construct t0.1(_0)
            _3 = construct t1.1(_2)
            loop {
                _6 = variant_of _3
                _7 = eq u32 _6, 1:u32
                cond _7 {
                    _2 = extract _3.1.0
                    _6 = variant_of _2
                    _7 = eq u32 _6, 1:u32
                    cond _7 { _4 = extract _2.1.0 _5 = load *(_4: u8) cond _1 { return _5 } }
                }
                _2 = construct t0.0(7:u64)
                _3 = construct t1.1(_2)
            }
        }";
    validates(opt_enum_int_back);

    let opt_enum_none_back = opt_enum_int_back.replace(
        "_2 = construct t0.0(7:u64)\n                _3 = construct t1.1(_2)",
        "_3 = construct t1.0()",
    );
    validates(&opt_enum_none_back);

    let opt_enum_none_entry = "type t::E { variant(u64) variant(raw_pointer) tag u8 }
        type t::Opt { term t0 = t::E variant() variant(t0) }
        fn t::f(_0: non_null, _1: bool) -> u8 {
            term t0 = t::E term t1 = t::Opt
            let _2: t0 let _3: t1 let _4: raw_pointer let _5: u8 let _6: u32 let _7: bool
            _3 = construct t1.0()
            loop {
                _6 = variant_of _3
                _7 = eq u32 _6, 1:u32
                cond _7 {
                    _2 = extract _3.1.0
                    _6 = variant_of _2
                    _7 = eq u32 _6, 1:u32
                    cond _7 { _4 = extract _2.1.0 _5 = load *(_4: u8) return _5 }
                }
                _2 = construct t0.1(_0)
                _3 = construct t1.1(_2)
            }
        }";
    validates(opt_enum_none_entry);
    fails_provenance(&opt_enum_none_entry.replace(
        "_2 = construct t0.1(_0)",
        "_4 = intrinsic with_exposed_provenance(1:usize) _2 = construct t0.1(_4)",
    ));

    // Explicitly tagged outer enum wrapping tagged inner enum: R { variant(E) variant(u32) tag u8 }.
    let tagged_in_tagged = "type t::E { variant(u64) variant(raw_pointer) tag u8 }
        type t::R { term t0 = t::E variant(t0) variant(u32) tag u8 }
        fn t::f(_0: non_null, _1: bool, _2: bool) -> u8 {
            term t0 = t::E term t1 = t::R
            let _3: t0 let _4: t1 let _5: raw_pointer let _6: u8 let _7: u32 let _8: bool
            _3 = construct t0.1(_0)
            _4 = construct t1.0(_3)
            loop {
                _7 = variant_of _4
                _8 = eq u32 _7, 0:u32
                cond _8 {
                    _3 = extract _4.0.0
                    _7 = variant_of _3
                    _8 = eq u32 _7, 1:u32
                    cond _8 { _5 = extract _3.1.0 _6 = load *(_5: u8) cond _1 { return _6 } }
                }
                cond _2 { _3 = construct t0.0(7:u64) _4 = construct t1.0(_3) }
                else { _4 = construct t1.1(42:u32) }
            }
        }";
    validates(tagged_in_tagged);

    // Niche Option<(non_null, non_null)> reset to None on back edge guards the second pointer too.
    let opt_pair_reset = "type t::Pair { variant(non_null, non_null) }
        type t::Opt { term t0 = t::Pair variant() variant(t0) }
        fn t::f(_0: non_null, _1: non_null, _2: bool) -> u8 {
            term t0 = t::Pair term t1 = t::Opt
            let _3: t0 let _4: t1 let _5: u32 let _6: bool let _7: non_null let _8: u8
            _3 = construct t0.0(_0, _1)
            _4 = construct t1.1(_3)
            loop {
                _5 = variant_of _4
                _6 = eq u32 _5, 1:u32
                cond _6 {
                    _3 = extract _4.1.0
                    _7 = extract _3.0.1
                    _8 = load *(_7: u8)
                    cond _2 { return _8 }
                }
                _4 = construct t1.0()
            }
        }";
    validates(opt_pair_reset);
    fails_provenance(&opt_pair_reset.replace(
        "_3 = construct t0.0(_0, _1)",
        "_7 = intrinsic with_exposed_provenance(1:usize) _3 = construct t0.0(_0, _7)",
    ));

    // Uninitialized maybe_uninit E on loop entry does not crash and still refuses uninit reads.
    let mu_enum_loop = "type t::E { variant(u64) variant(raw_pointer) tag u8 }
        fn t::f(_0: non_null, _1: bool) -> u8 {
            term t0 = t::E term t1 = maybe_uninit t0
            let _2: t1 let _3: t0 let _4: raw_pointer let _5: u8 let _6: u32 let _7: bool
            _2 = 0:t1
            loop {
                _3 = intrinsic transmute<t1, t0>(_2)
                _6 = variant_of _3
                _7 = eq u32 _6, 1:u32
                cond _7 { _4 = extract _3.1.0 _5 = load *(_4: u8) return _5 }
                _3 = construct t0.1(_0)
                _2 = intrinsic transmute<t0, t1>(_3)
            }
        }";
    fails_provenance(mu_enum_loop);
    // When overwritten before any read, uninitialized maybe_uninit E validates cleanly.
    let mu_enum_scratch = "type t::E { variant(u64) variant(raw_pointer) tag u8 }
        fn t::f(_0: non_null, _1: bool) -> u8 {
            term t0 = t::E term t1 = maybe_uninit t0
            let _2: t1 let _3: t0 let _4: raw_pointer let _5: u8 let _6: u32 let _7: bool
            _2 = 0:t1
            loop {
                _3 = construct t0.1(_0)
                _2 = intrinsic transmute<t0, t1>(_3)
                _3 = intrinsic transmute<t1, t0>(_2)
                _6 = variant_of _3
                _7 = eq u32 _6, 1:u32
                cond _7 { _4 = extract _3.1.0 _5 = load *(_4: u8) cond _1 { return _5 } }
            }
        }";
    validates(mu_enum_scratch);

    // Conditionally valid pointer (`select(cond, valid_ptr, null)`) stored into E::Ptr
    // on a loop back edge downgrades the enum-guarded slot to `Nonzero` + `payload`.
    let select_nullable_enum_back = "type t::E { variant(u64) variant(raw_pointer) tag u8 }
        fn t::f(_0: non_null, _1: bool, _2: bool) -> u8 {
            term t0 = t::E
            let _3: t0 let _4: raw_pointer let _5: u8 let _6: u32 let _7: bool let _8: usize let _9: bool
            _3 = construct t0.1(_0)
            loop {
                _6 = variant_of _3
                _7 = eq u32 _6, 1:u32
                cond _7 {
                    _4 = extract _3.1.0
                    _8 = intrinsic addr(_4)
                    _9 = ne usize _8, 0:usize
                    cond _9 { _5 = load *(_4: u8) cond _2 { return _5 } }
                }
                cond _1 { _4 = _0 } else { _4 = 0:raw_pointer }
                _3 = construct t0.1(_4)
            }
        }";
    validates(select_nullable_enum_back);
    // Negative controls: forged nonzero pointer in the else arm, or dereferencing without the nonzero check.
    fails_provenance(&select_nullable_enum_back.replace(
        "else { _4 = 0:raw_pointer }",
        "else { _4 = intrinsic with_exposed_provenance(1:usize) }",
    ));
    fails_provenance(&select_nullable_enum_back.replace(
        "cond _9 { _5 = load *(_4: u8) cond _2 { return _5 } }",
        "_5 = load *(_4: u8) cond _2 { return _5 }",
    ));

    // Joined non-pointer enum (`cond c { A(1) } else { B(2) }`) entering a loop uses `Always` + `payload`
    // and discharges entry from `state.facts`, both at top level and after overwriting an outer-loop scratch slot.
    let joined_non_ptr_enum = "type t::E { variant(u64) variant(u32) variant(raw_pointer) tag u8 }
        fn t::f(_0: non_null, _1: bool) -> u8 {
            term t0 = t::E
            let _2: t0 let _3: raw_pointer let _4: u8 let _5: u32 let _6: bool
            cond _1 { _2 = construct t0.0(1:u64) } else { _2 = construct t0.1(2:u32) }
            loop {
                _5 = variant_of _2
                _6 = eq u32 _5, 2:u32
                cond _6 { _3 = extract _2.2.0 _4 = load *(_3: u8) return _4 }
                _2 = construct t0.2(_0)
            }
        }";
    validates(joined_non_ptr_enum);
    let joined_non_ptr_in_outer_loop = "type t::E { variant(u64) variant(u64) variant(raw_pointer) tag u8 }
        fn t::f(_0: non_null, _1: bool, _2: bool) -> u8 {
            term t0 = t::E
            let _3: t0 let _4: raw_pointer let _5: u8 let _6: u32 let _7: bool
            _3 = construct t0.0(0:u64)
            loop {
                cond _1 { _3 = construct t0.0(1:u64) } else { _3 = construct t0.1(2:u64) }
                block {
                    loop {
                        _6 = variant_of _3
                        _7 = eq u32 _6, 2:u32
                        cond _7 { _4 = extract _3.2.0 _5 = load *(_4: u8) cond _2 { return _5 } exit 1 }
                        _3 = construct t0.2(_0)
                    }
                }
                _4 = intrinsic with_exposed_provenance(1:usize)
                _3 = construct t0.2(_4)
            }
        }";
    validates(joined_non_ptr_in_outer_loop);
    // Smaller inactive variant (`u32`) inside an outer loop leaves stale LLVM payload bytes,
    // which must not downgrade the inner loop's `Always` + `payload` to `Nonzero`.
    let joined_smaller_variant_in_outer_loop = "type t::E { variant(u64) variant(u32) variant(raw_pointer) tag u8 }
        fn t::f(_0: non_null, _1: bool, _2: bool) -> u8 {
            term t0 = t::E
            let _3: t0 let _4: raw_pointer let _5: u8 let _6: u32 let _7: bool
            _3 = construct t0.0(0:u64)
            loop {
                cond _1 { _3 = construct t0.0(1:u64) } else { _3 = construct t0.1(2:u32) }
                block {
                    loop {
                        _6 = variant_of _3
                        _7 = eq u32 _6, 2:u32
                        cond _7 { _4 = extract _3.2.0 _5 = load *(_4: u8) cond _2 { return _5 } exit 1 }
                        _3 = construct t0.2(_0)
                    }
                }
            }
        }";
    validates(joined_smaller_variant_in_outer_loop);
    // Negative controls: one arm constructs Ptr with an unexposed pointer, or an outer-loop
    // `Validity::Never` scratch slot reaches the inner loop without being overwritten on every path.
    fails_provenance(&joined_non_ptr_enum.replace(
        "else { _2 = construct t0.1(2:u32) }",
        "else { _3 = intrinsic with_exposed_provenance(1:usize) _2 = construct t0.2(_3) }",
    ));
    fails_provenance(
        &joined_non_ptr_in_outer_loop.replace("else { _3 = construct t0.1(2:u64) }", "else {}"),
    );
}

#[test]
fn niche_option_joins_and_loop_resets_validate_and_reject_punning() {
    // Joining two Option<non_null> parameters keeps both MIR and LLVM origins aligned.
    let param_join = "type t::Opt { variant() variant(non_null) }
        fn t::f(_0: t0, _1: t0, _2: bool) -> u8 {
            term t0 = t::Opt
            let _3: t0 let _4: u32 let _5: bool let _6: non_null let _7: u8
            cond _2 { _3 = _0 } else { _3 = _1 }
            _4 = variant_of _3
            _5 = eq u32 _4, 1:u32
            cond _5 { _6 = extract _3.1.0 _7 = load *(_6: u8) return _7 }
            return 0:u8
        }";
    validates(param_join);

    // Joining maybe_uninit raw_pointer loaded from memory in both arms.
    let mu_load_join = "fn t::f(_0: non_null, _1: non_null, _2: bool) -> u8 {
        term t0 = maybe_uninit raw_pointer
        let _3: t0 let _4: raw_pointer let _5: u8
        cond _2 { _3 = load *(_0: t0) } else { _3 = load *(_1: t0) }
        _4 = intrinsic transmute<t0, raw_pointer>(_3)
        _5 = load *(_4: u8)
        return _5
    }";
    validates(mu_load_join);

    // Loop resetting a niche Option<non_null> to None (LLVM stores i64 0) on the back edge.
    let niche_reset = "type t::Opt { variant() variant(non_null) }
        fn t::f(_0: non_null, _1: bool) -> u8 {
            term t0 = t::Opt
            let _2: t0 let _3: u32 let _4: bool let _5: non_null let _6: u8
            _2 = construct t0.1(_0)
            loop {
                _3 = variant_of _2
                _4 = eq u32 _3, 1:u32
                cond _4 { _5 = extract _2.1.0 _6 = load *(_5: u8) cond _1 { return _6 } }
                _2 = construct t0.0()
            }
        }";
    validates(niche_reset);

    // Negative control: joining two loaded Option<non_null> arms where LLVM type-puns via i64.
    let load_join = "type t::Opt { variant() variant(non_null) }
        fn t::f(_0: non_null, _1: non_null, _2: bool) -> u8 {
            term t0 = t::Opt
            let _3: t0 let _4: u32 let _5: bool let _6: non_null let _7: u8
            cond _2 { _3 = load *(_0: t0) } else { _3 = load *(_1: t0) }
            _4 = variant_of _3
            _5 = eq u32 _4, 1:u32
            cond _5 { _6 = extract _3.1.0 _7 = load *(_6: u8) return _7 }
            return 0:u8
        }";
    let module = validates(load_join);
    let mut forged = module.clone();
    let mut replaced = 0;
    for line in module.lines() {
        let trimmed = line.trim();
        if trimmed.contains("call void @llvm.memcpy.p0.p0.i64(ptr align 8 ")
            && (trimmed.contains("ptr align 8 %a0, i64 8")
                || trimmed.contains("ptr align 8 %a1, i64 8"))
        {
            let rest = trimmed
                .strip_prefix("call void @llvm.memcpy.p0.p0.i64(ptr align 8 ")
                .unwrap();
            let (dst, rest) = rest.split_once(", ptr align 8 ").unwrap();
            let src = rest.split(',').next().unwrap();
            let tmp = format!("%pun{replaced}");
            forged = forged.replacen(
                line,
                &format!(
                    "  {tmp} = load i64, ptr {src}, align 8\n  store i64 {tmp}, ptr {dst}, align 8"
                ),
                1,
            );
            replaced += 1;
        }
    }
    assert_eq!(replaced, 2, "{module}");
    let all = verdicts(load_join, &forged);
    assert!(
        all.iter().any(|v| v.kind == Kind::Failed
            && v.findings
                .iter()
                .any(|f| f.why.contains("loads through a pointer without provenance"))),
        "{all:?}\n{forged}"
    );
}

#[test]
fn loop_and_aggregate_renewals_cannot_launder_missing_provenance() {
    // Scalar pointer loop where buggy LLVM stores ptrtoaddr i64 on both entry and back edge.
    let loop_mir = "fn t::f(_0: non_null, _1: bool) -> u8 {
        let _2: usize let _3: raw_pointer let _4: u8
        _2 = intrinsic addr(_0)
        _3 = address_of *(_0: u8)
        loop {
            cond _1 { _4 = load *(_3: u8) return _4 }
            _3 = address_of *(_0: u8)
        }
    }";
    let module = validates(loop_mir);
    let addr_reg = module
        .lines()
        .find(|l| l.contains("ptrtoaddr ptr %a0 to i64"))
        .unwrap()
        .trim()
        .split(" = ")
        .next()
        .unwrap();
    assert_eq!(module.matches("store ptr %a0,").count(), 2, "{module}");
    let forged = module.replace("store ptr %a0,", &format!("store i64 {addr_reg},"));
    let all = verdicts(loop_mir, &forged);
    assert!(
        all.iter()
            .any(|v| v.kind == Kind::Failed
                && v.findings.iter().any(|f| f.why.contains("provenance"))),
        "{all:?}\n{forged}"
    );

    // 3-field aggregate (form.leaves == None) cannot forge provenance across a join or loop.
    let agg_join = "type t::S { variant(raw_pointer, u64, u64) }
        fn t::f(_0: non_null, _1: bool) -> u8 {
            term t0 = t::S term t1 = [u8; 24]
            let _2: t0 let _3: t1 let _4: raw_pointer let _5: u8
            cond _1 { _2 = load *(_0: t0) }
            else { _3 = intrinsic repeat<t1>(0:u8) _2 = intrinsic transmute<t1, t0>(_3) }
            _4 = extract _2.0.0
            _5 = load *(_4: u8)
            return _5
        }";
    validates(&agg_join.replace(
        "_4 = extract _2.0.0\n            _5 = load *(_4: u8)\n            return _5",
        "cond _1 { _4 = extract _2.0.0 _5 = load *(_4: u8) return _5 } return 0:u8",
    ));
    fails_provenance(agg_join);

    let agg_loop = "type t::S { variant(raw_pointer, u64, u64) }
        fn t::f(_0: bool) -> u8 {
            term t0 = t::S term t1 = [u8; 24]
            let _1: t1 let _2: t0 let _3: raw_pointer let _4: u8
            _1 = intrinsic repeat<t1>(0:u8)
            _2 = intrinsic transmute<t1, t0>(_1)
            loop {
                _3 = extract _2.0.0
                _4 = load *(_3: u8)
                cond _0 { return _4 }
                _2 = intrinsic transmute<t1, t0>(_1)
            }
        }";
    fails_provenance(agg_loop);

    // Conditional Piece::Opaque from select on a 3-field struct cannot lose its guard at a join.
    let agg_select_join = "type t::S { variant(raw_pointer, u64, u64) }
        fn t::f(_0: non_null, _1: bool, _2: bool) -> u8 {
            term t0 = t::S term t1 = [u8; 24]
            let _3: t0 let _4: t1 let _5: t0 let _6: t0 let _7: raw_pointer let _8: u8
            _3 = load *(_0: t0)
            _4 = intrinsic repeat<t1>(0:u8)
            _5 = intrinsic transmute<t1, t0>(_4)
            _6 = intrinsic select<t0>(_1, _3, _5)
            cond _2 {} else { _6 = _3 }
            _7 = extract _6.0.0
            _8 = load *(_7: u8)
            return _8
        }";
    validates(&agg_select_join.replace(
        "_7 = extract _6.0.0\n            _8 = load *(_7: u8)\n            return _8",
        "cond _1 { _7 = extract _6.0.0 _8 = load *(_7: u8) return _8 } return 0:u8",
    ));
    fails_provenance(agg_select_join);
}

#[test]
fn joined_slice_length_correlates_with_nullable_pointer() {
    // Exact reproducer from issue #964.
    let mir = "type t::S { variant(raw_pointer, usize) }
        fn t::f(_0: non_null, _1: bool, _2: non_null) -> unit {
            term t0 = t::S
            let _3: raw_pointer let _4: t0 let _5: usize let _6: unit
            _3 = intrinsic offset(_0, 1:isize)
            cond _1 { _4 = construct t0.0(_3, 1:usize) }
            else { _4 = construct t0.0(0:raw_pointer, 0:usize) }
            _3 = extract _4.0.0
            _5 = extract _4.0.1
            _6 = bulk copy_nonoverlapping(_2, _3, _5)
            return 0:unit
        }";
    validates(mir);
    // Negative control: nonzero length in the null arm must fail.
    fails_provenance(&mir.replace("(0:raw_pointer, 0:usize)", "(0:raw_pointer, 1:usize)"));

    // Reversed arms.
    let reversed = mir
        .replace(
            "cond _1 { _4 = construct t0.0(_3, 1:usize) }",
            "cond _1 { _4 = construct t0.0(0:raw_pointer, 0:usize) }",
        )
        .replace(
            "else { _4 = construct t0.0(0:raw_pointer, 0:usize) }",
            "else { _4 = construct t0.0(_3, 1:usize) }",
        );
    validates(&reversed);
    fails_provenance(&reversed.replace("(0:raw_pointer, 0:usize)", "(0:raw_pointer, 1:usize)"));

    // Nested aggregate with sibling length and padding.
    let nested = "type t::S { variant(raw_pointer, u8, usize) }
        type t::Outer { term t0 = t::S variant(t0, bool) }
        fn t::f(_0: non_null, _1: bool, _2: non_null) -> unit {
            term t0 = t::S term t1 = t::Outer
            let _3: raw_pointer let _4: t0 let _5: t1 let _6: usize let _7: unit
            _3 = intrinsic offset(_0, 1:isize)
            cond _1 {
                _4 = construct t0.0(_3, 1:u8, 1:usize)
                _5 = construct t1.0(_4, 1:bool)
            } else {
                _4 = construct t0.0(0:raw_pointer, 0:u8, 0:usize)
                _5 = construct t1.0(_4, 0:bool)
            }
            _4 = extract _5.0.0
            _3 = extract _4.0.0
            _6 = extract _4.0.2
            _7 = bulk copy_nonoverlapping(_2, _3, _6)
            return 0:unit
        }";
    validates(nested);
    fails_provenance(&nested.replace(
        "(0:raw_pointer, 0:u8, 0:usize)",
        "(0:raw_pointer, 0:u8, 1:usize)",
    ));

    // Reassociation through extra locals before bulk copy.
    let reassoc = "type t::S { variant(raw_pointer, usize) }
        fn t::f(_0: non_null, _1: bool, _2: non_null) -> unit {
            term t0 = t::S
            let _3: raw_pointer let _4: t0 let _5: usize let _6: raw_pointer let _7: usize let _8: unit
            _3 = intrinsic offset(_0, 1:isize)
            cond _1 { _4 = construct t0.0(_3, 1:usize) }
            else { _4 = construct t0.0(0:raw_pointer, 0:usize) }
            _6 = extract _4.0.0
            _7 = extract _4.0.1
            _3 = _6
            _5 = _7
            _8 = bulk copy_nonoverlapping(_2, _3, _5)
            return 0:unit
        }";
    validates(reassoc);

    // Negative control: unrelated non-null pointer substituted in LLVM fails provenance.
    let unrelated_mir = "type t::S { variant(raw_pointer, usize) }
        fn t::f(_0: non_null, _1: bool, _2: non_null) -> unit {
            term t0 = t::S
            let _3: raw_pointer let _4: t0 let _5: usize let _6: usize let _7: raw_pointer let _8: unit
            _3 = intrinsic offset(_0, 1:isize)
            _6 = intrinsic addr(_3)
            _7 = intrinsic with_addr(_2, _6)
            cond _1 { _4 = construct t0.0(_3, 1:usize) }
            else { _4 = construct t0.0(0:raw_pointer, 0:usize) }
            _3 = extract _4.0.0
            _5 = extract _4.0.1
            _8 = bulk copy_nonoverlapping(_2, _3, _5)
            return 0:unit
        }";
    let module = validates(unrelated_mir);
    let gep_a2 = module
        .lines()
        .find(|l| l.contains("getelementptr i8, ptr %a2,"))
        .unwrap();
    let foreign = gep_a2.trim().split(" = ").next().unwrap();
    let yes_start = module.find("yes").unwrap();
    let yes_store = module[yes_start..]
        .lines()
        .find(|l| l.trim_start().starts_with("store ptr %"))
        .unwrap();
    let stored_reg = yes_store
        .trim()
        .strip_prefix("store ptr ")
        .unwrap()
        .split(',')
        .next()
        .unwrap();
    let wrong = module.replacen(
        yes_store,
        &yes_store.replace(
            &format!("store ptr {stored_reg},"),
            &format!("store ptr {foreign},"),
        ),
        1,
    );
    assert_ne!(wrong, module);
    let all = verdicts(unrelated_mir, &wrong);
    assert!(
        all.iter()
            .any(|v| v.kind == Kind::Failed
                && v.findings.iter().any(|f| f.why.contains("provenance"))),
        "{all:?}\n{wrong}"
    );

    // Joined Option<&[T]> (niche enum over (non_null, usize)) with length 0 in invalid-pointer arm (#964).
    let opt_slice = "type t::S { variant(non_null, usize) }
        type t::Opt { term t0 = t::S variant() variant(t0) }
        fn t::f(_0: non_null, _1: bool, _2: non_null) -> unit {
            term t0 = t::S term t1 = t::Opt
            let _3: non_null let _4: t0 let _5: t1 let _6: u32 let _7: bool let _8: usize let _9: unit
            _3 = intrinsic offset(_0, 1:isize)
            cond _1 {
                _4 = construct t0.0(_3, 1:usize)
                _5 = construct t1.1(_4)
            } else {
                _3 = intrinsic with_exposed_provenance(1:usize)
                _4 = construct t0.0(_3, 0:usize)
                _5 = construct t1.1(_4)
            }
            _6 = variant_of _5
            _7 = eq u32 _6, 1:u32
            cond _7 {
                _4 = extract _5.1.0
                _3 = extract _4.0.0
                _8 = extract _4.0.1
                _9 = bulk copy_nonoverlapping(_2, _3, _8)
            }
            return 0:unit
        }";
    validates(opt_slice);
    fails_provenance(&opt_slice.replace("0:usize)", "1:usize)"));
}

#[test]
fn unknown_hardware_intrinsic_is_refused_by_the_function_walk() {
    let mir = "fn t::f() -> u32 { return 1:u32 }";
    let module = translate(mir).replace(
        "entry:\n",
        "entry:\n  %extra = call <16 x i8> @llvm.x86.ssse3.pshuf.b.128.extra(<16 x i8> zeroinitializer, <16 x i8> zeroinitializer)\n",
    );
    let reports = walk(mir, &module).expect("the unsupported intrinsic is a function refusal");
    assert!(
        format!("{reports:?}").contains("pshuf.b.128.extra"),
        "{reports:?}"
    );
}

#[track_caller]
fn validates(mir: &str) -> String {
    let module = translate(mir);
    for it in verdicts(mir, &module) {
        assert_eq!(it.kind, Kind::Validated, "{it:?}\n{module}");
    }
    module
}

/// Checks that the module is fine, and that it isn't once this text is another. `goal` is what no longer holds.
#[track_caller]
fn catches(mir: &str, from: &str, to: &str, goal: &str) {
    let module = validates(mir);
    assert_eq!(module.matches(from).count(), 1, "{from}\n{module}");
    let wrong = module.replace(from, to);
    let all = verdicts(mir, &wrong);
    let failed: Vec<&Verdict> = all.iter().filter(|it| it.kind != Kind::Validated).collect();
    let [it] = failed[..] else {
        panic!("{failed:?}\n{wrong}");
    };
    assert_eq!(
        (it.kind, it.path.as_str()),
        (Kind::Failed, "t::f"),
        "{it:?}"
    );
    let found = it.findings.iter().find(|it| it.why.contains(goal));
    let Finding { why, place, .. } = found.unwrap_or_else(|| panic!("{it:?}"));
    let place = place.as_ref().expect("it is in a function");
    assert_eq!(place.function.as_deref(), Some("t::f"));
    let at = place.instruction.as_ref().expect("LLVM is somewhere");
    assert!(wrong.contains(&at.text), "{place}");
    // A counterexample, with a number for each unknown that the goal has.
    if why.ends_with(", whatever it is given") {
        return;
    }
    let (_, model) = why.split_once(", if ").expect("a counterexample");
    for own in model.split(", ") {
        assert!(own.contains(" is #"), "{why}");
    }
}

/// Two goals in one function that are wrong, and a value that LLVM never wrote, which the walk can't go past.
const SEVERAL: &str = "fn t::f(_0: non_null, _1: u32, _2: u32) -> u32 {
   let _3: u32 let _4: u32
   _3 = add.wrapping u32 _1, _2
   store *(_0: u32) = _3
   _4 = sub.wrapping u32 _1, _2
   store *(_0: u32) = _4
   store *(_0: u32) = 7:u32
   return _3
 }";

fn several() -> String {
    let module = translate(SEVERAL);
    let mut wrong = module.clone();
    for (from, to) in [
        ("add i32", "add nsw i32"),
        ("sub i32", "xor i32"),
        ("store i32 7,", "store i32 undef,"),
    ] {
        assert_eq!(wrong.matches(from).count(), 1, "{from}\n{module}");
        wrong = wrong.replace(from, to);
    }
    wrong
}

#[test]
fn each_mistake_has_its_place() {
    let mut reports = walk(SEVERAL, &several()).expect("both have rules");
    let written = Written {
        file: "t/src/f.rt".into(),
        // The fourth statement has no line that anybody knows.
        statements: vec![Some(3), Some(4), Some(5), None, Some(7), Some(8)],
        ..Written::default()
    };
    let lines = Lines([("t::f".to_string(), written)].into());
    reports.iter_mut().for_each(|it| it.add_lines(&lines));
    let (all, _) = settle(&[reports], 20, None).expect("the solvers answer");
    let own = all[0].iter().find(|it| it.path == "t::f");
    let own = own.expect("it is there");
    assert_eq!(own.kind, Kind::Failed);
    let found: Vec<_> = own
        .findings
        .iter()
        .map(|it| {
            let place = it.place.as_ref().expect("it is in a function");
            let at = place.instruction.as_ref().expect("LLVM is somewhere");
            let line = place.written.as_deref();
            assert_eq!(at.block, "entry");
            (it.goal.is_some(), place.statement, line, at.text.as_str())
        })
        .collect();
    let [add, sub, stop] = &found[..] else {
        panic!("{found:?}");
    };
    // An `add` runs before the next thing that MIR does, which is the store.
    assert_eq!((add.0, add.1, add.2), (true, Some(1), Some("t/src/f.rt:4")));
    assert!(add.3.contains("add nsw i32"), "{add:?}");
    assert_eq!((sub.0, sub.1, sub.2), (true, Some(3), None));
    assert!(sub.3.starts_with("store i32"), "{sub:?}");
    assert_eq!(
        (stop.0, stop.1, stop.2),
        (false, Some(4), Some("t/src/f.rt:7"))
    );
    assert!(stop.3.starts_with("store i32 undef"), "{stop:?}");
}

#[test]
fn a_solver_answers_a_dumped_goal_again() {
    let folder = std::env::temp_dir().join(format!("mir2llvm-tv-{}", std::process::id()));
    let all = verdicts(SEVERAL, &several());
    let count = dump(&folder, std::slice::from_ref(&all)).expect("it writes them");
    let goals: Vec<_> = all.iter().flat_map(|it| &it.findings).collect();
    let goals: Vec<_> = goals.iter().filter_map(|it| it.goal.as_ref()).collect();
    assert_eq!((count, goals.len()), (2, 2));
    for goal in goals {
        let path = folder.join(goal.file());
        let text = std::fs::read_to_string(&path).expect("it is there");
        assert!(text.contains("t::f"), "{text}");
        assert!(text.contains("; x0 is bytes 0..4 of _"), "{text}");
        for (solver, flags) in [("z3", &[][..]), ("bitwuzla", &["--lang", "smt2", "-m"][..])] {
            let output = Command::new(solver).args(flags).arg(&path).output();
            let output = output.expect("the shell has it");
            let said = String::from_utf8_lossy(&output.stdout);
            assert!(output.status.success(), "{solver}: {said}");
            let said: String = said.split_whitespace().collect();
            assert!(said.starts_with("sat((x0#"), "{solver}: {said}");
        }
    }
    std::fs::remove_dir_all(&folder).expect("it is ours");
}

/// `mir2llvm` says what the runtime does, and this has a list of its own, so a change there has to be made here too.
#[test]
fn a_declaration_that_says_more() {
    let mir = "fn t::f() -> u32 { abort oops }";
    let module = translate(mir);
    let from = "declare void @mir2llvm_abort() noreturn nounwind cold";
    assert_eq!(module.matches(from).count(), 1, "{module}");
    walk(mir, &module).expect("it is on the list");
    for to in [
        "declare void @mir2llvm_abort() noreturn nounwind cold memory(none)",
        "declare void @mir2llvm_abort() noreturn nounwind",
    ] {
        let why = walk(mir, &module.replace(from, to)).expect_err(to);
        assert!(why.contains(to), "{why}");
    }
}

/// The reader knows each operator, so none gets to the rules as text.
#[test]
fn an_operator_without_a_rule() {
    let mir = "fn t::f(_0: u32, _1: u32) -> bool { let _2: bool _2 = lt u32 _0, _1 return _2 }";
    let module = translate(mir);
    for (to, part) in [
        ("icmp oeq", "`icmp oeq`"),
        ("icmp samesign ult", "`icmp samesign`"),
        ("fcmp ord", "`fcmp ord`"),
        ("fcmp oeq", "`fcmp` of Int(32)"),
    ] {
        let why = walk(mir, &module.replace("icmp ult", to)).expect_err(to);
        assert!(why.contains(part), "{why}");
    }
}

#[test]
fn less_or_equal_for_less() {
    catches(
        "fn t::f(_0: u32, _1: u32) -> bool { let _2: bool _2 = lt u32 _0, _1 return _2 }",
        "icmp ult",
        "icmp ule",
        "the result",
    );
}

#[test]
fn an_element_past_the_end() {
    catches(
        "fn t::f(_0: non_null, _1: usize) -> u32 { term t0 = [u32; 4] let _2: u32 _2 = load *(_0: t0)[_1] return _2 }",
        "getelementptr [4 x i8], ptr %a0, i64 %a1",
        "getelementptr [4 x i8], ptr %a0, i64 4",
        "where MIR touches nothing",
    );
}

#[test]
fn a_field_at_another_offset() {
    catches(
        "fn t::f(_0: non_null) -> u32 { term t0 = t::Own let _1: u32 _1 = load *(_0: t0).0.1 return _1 }
         type t::Own { variant(u32, u32, u32) }",
        "i64 4",
        "i64 8",
        "where MIR touches nothing",
    );
}

/// The same, where MIR reads both fields, so that only the value is wrong.
#[test]
fn a_field_for_another() {
    catches(
        "fn t::f(_0: non_null) -> u32 {
           term t0 = t::Own let _1: u32 let _2: u32
           _2 = load *(_0: t0).0.0
           _1 = load *(_0: t0).0.1
           _1 = sub.wrapping u32 _1, _2
           return _1
         }
         type t::Own { variant(u32, u32, u32) }",
        "i64 4",
        "i64 0",
        "the result",
    );
}

#[test]
fn lanes_that_are_swapped() {
    catches(
        "fn t::f(_0: non_null) -> u32 {
           term t0 = simd [u32; 4]
           let _1: t0 let _2: t0
           _1 = load *(_0: t0)
           _2 = vector shuffle _1, _1, [3, 2, 1, 0]
           store *(_0: t0) = _2
           return 0:u32
         }",
        "i32 3, i32 2, i32 1, i32 0",
        "i32 3, i32 1, i32 2, i32 0",
        "a value that",
    );
}

#[test]
fn nsw_where_it_wraps() {
    catches(
        "fn t::f(_0: u32, _1: u32) -> u32 { let _2: u32 _2 = add.wrapping u32 _0, _1 return _2 }",
        "add i32",
        "add nsw i32",
        "`nsw`",
    );
}

#[test]
fn exact_where_there_is_a_rest() {
    catches(
        "fn t::f(_0: u32) -> u32 { let _1: u32 _1 = div.strict u32 _0, 3:u32 return _1 }",
        "udiv i32",
        "udiv exact i32",
        "`exact`",
    );
}

#[test]
fn a_range_without_the_last_tag() {
    catches(
        "fn t::f(_0: non_null) -> u32 { term t0 = t::Own let _1: u32 _1 = variant_at *(_0: t0) return _1 }
         type t::Own { variant() variant() variant() }",
        "!range !{i8 0, i8 3}",
        "!range !{i8 0, i8 2}",
        "`!range`",
    );
}

#[test]
fn noalias_on_equal_pointers() {
    catches(
        "fn t::f(_0: non_null, _1: non_null) -> u32 {
           let _2: u32
           store *(_0: u32) = 1:u32
           store *(_1: u32) = 2:u32
           _2 = load *(_0: u32)
           return _2
         }",
        "@f0.f(ptr %a0, ptr %a1) #0 {",
        "@f0.f(ptr noalias %a0, ptr noalias %a1) #0 {",
        "`noalias`",
    );
}

/// Without an alignment, LLVM takes the type's own.
#[test]
fn an_alignment_that_is_gone() {
    catches(
        "fn t::f(_0: non_null) -> u32 { let _1: u32 _1 = load *(_0: u32).unaligned return _1 }",
        "ptr %a0, align 1",
        "ptr %a0",
        "aligned to 4",
    );
}

/// The tag is in the middle of a type that is aligned to 4. If it were taken to be aligned to 8, then nothing after it would be checked,
/// as the field before it says otherwise.
#[test]
fn a_tag_that_is_aligned_to_less() {
    catches(
        "fn t::f(_0: non_null) -> u32 {
           term t0 = t::Own
           let _1: u32 let _2: u64
           _2 = load *(_0: t0).0.0
           _1 = variant_at *(_0: t0)
           return _1
         }
         type t::Pair { variant(u32, u32) valid 0 99 }
         type t::Own { term t0 = t::Pair variant(u64, u32, t0) variant() }",
        "align 1",
        "align 8",
        "aligned to 8",
    );
}

#[test]
fn a_memcpy_between_places_that_overlap() {
    catches(
        "fn t::f(_0: non_null, _1: non_null) -> u32 {
           term t0 = [u64; 8]
           let _2: t0
           _2 = load *(_0: t0)
           store *(_1: t0) = _2
           return 0:u32
         }",
        "ptr align 8 %a1, ptr align 8 %v1",
        "ptr align 8 %a1, ptr align 8 %a0",
        "overlap",
    );
}

/// Another function isn't a copy, whatever its arguments are.
#[test]
fn a_call_for_a_copy() {
    let mir = "fn t::f(_0: non_null, _1: non_null) -> u32 {
           term t0 = [u64; 8]
           let _2: t0
           _2 = load *(_0: t0)
           store *(_1: t0) = _2
           return 0:u32
         }";
    let module = translate(mir);
    let from =
        "call void @llvm.memcpy.p0.p0.i64(ptr align 8 %a1, ptr align 8 %v1, i64 64, i1 false)";
    assert_eq!(module.matches(from).count(), 1, "{module}");
    let odd = module.replace(from, "call fastcc void @noop(ptr %a1, ptr %a0, i64 64)");
    let noop = "define internal fastcc void @noop(ptr %a0, ptr %a1, i64 %a2) #0 {\nentry:\n  ret void\n}\n";
    let odd = odd.replace("; t::f\n", &format!("{noop}\n; t::f\n"));
    let all = verdicts(mir, &odd);
    let found = all
        .iter()
        .find(|it| it.path == "t::f")
        .expect("it is there");
    assert_eq!(found.kind, Kind::Failed, "{found:?}");
}

/// A trampoline emitted only by an FFI backend has no MIR item for the TV walk to pair with.
/// Keeping it externally callable therefore fails closed instead of silently extending the
/// validated surface.
#[test]
fn an_untracked_public_trampoline_is_rejected() {
    let mir = "fn t::f() -> u32 { return 0:u32 }";
    let module = translate(mir);
    let extra = r#"
define i32 @slab_c_trampoline() #0 {
entry:
  ret i32 0
}
"#;
    let all = verdicts(mir, &(module + extra));
    let trampoline = all
        .iter()
        .find(|it| it.name == "slab_c_trampoline")
        .expect("the extra public function is reported");
    assert_eq!(trampoline.kind, Kind::Failed, "{trampoline:?}");
    assert!(
        trampoline
            .findings
            .iter()
            .any(|it| it.why.contains("isn't an export")),
        "{trampoline:?}"
    );
}

#[test]
fn noalias_on_what_is_compared() {
    catches(
        "fn t::f(_0: non_null, _1: non_null, _2: non_null) -> u32 {
           let _3: i8
           _3 = bulk compare_bytes(_0, _1, 1:usize)
           store *(_2: u8) = 1:u8
           return 0:u32
         }",
        "@f0.f(ptr %a0, ptr %a1, ptr %a2) #0 {",
        "@f0.f(ptr noalias %a0, ptr %a1, ptr %a2) #0 {",
        "`noalias`",
    );
}

/// Rattle compares no bytes at null, and C doesn't.
#[test]
fn a_memcmp_that_may_be_of_no_bytes() {
    let mir = |size: &str| {
        format!(
            "fn t::f(_0: raw_pointer, _1: raw_pointer, _2: usize) -> u32 {{
               let _3: i8
               _3 = bulk compare_bytes(_0, _1, {size})
               return 0:u32
             }}"
        )
    };
    let (from, to) = ("call i32 @mir2llvm_compare_bytes(", "call i32 @memcmp(");
    catches(&mir("_2"), from, to, "first pointer isn't null");
    catches(&mir("_2"), from, to, "second pointer isn't null");
    catches(&mir("_2"), from, to, "has bytes to compare");
    catches(&mir("0:usize"), from, to, "has bytes to compare");
    // More bytes are never at null.
    catches(&mir("1:usize"), "i64 1)", "i64 0)", "has bytes to compare");
}

#[test]
fn a_memcpy_of_one_place_to_itself() {
    catches(
        "fn t::f(_0: non_null, _1: non_null) -> u32 {
           term t0 = [u64; 8]
           let _2: t0
           _2 = load *(_0: t0)
           store *(_1: t0) = _2
           return 0:u32
         }",
        "ptr align 8 %a1, ptr align 8 %v1, i64 64",
        "ptr align 8 %a1, ptr align 8 %a1, i64 64",
        "`memcpy` between places that don't overlap",
    );
}

#[test]
fn a_pointer_fetch_of_another_width_operation_or_order() {
    let mir = "fn t::f(_0: non_null) -> raw_pointer {
        let _1: raw_pointer
        _1 = intrinsic fetch.add.wrapping.acquire_release<raw_pointer>(_0, 7:usize)
        return _1
    }";
    let module = validates(mir);
    // The same number in a narrower MIR type must not pass by zero extension.
    let all = verdicts(&mir.replace("7:usize", "7:u32"), &module);
    let found = all.iter().find(|it| it.path == "t::f").expect("the fetch");
    assert_eq!(found.kind, Kind::Refused, "{found:?}");
    assert!(
        found.findings[0].why.contains("expects usize, got u32"),
        "{found:?}"
    );

    for (from, to, why) in [
        // Keep the use of the old value well typed too.
        (
            "i64 7 acq_rel\n  %v2 = inttoptr i64",
            "i32 7 acq_rel\n  %v2 = inttoptr i32",
            "an atomic next",
        ),
        ("atomicrmw add", "atomicrmw sub", "another atomic"),
        ("acq_rel", "acquire", "another order"),
    ] {
        assert_eq!(module.matches(from).count(), 1, "{from}\n{module}");
        let all = verdicts(mir, &module.replace(from, to));
        let found = all.iter().find(|it| it.path == "t::f").expect("the fetch");
        assert_eq!(found.kind, Kind::Failed, "{found:?}");
        assert!(
            found.findings.iter().any(|it| it.why.contains(why)),
            "{found:?}"
        );
    }
    catches(
        mir,
        "i64 7 acq_rel",
        "i64 1 acq_rel",
        "an operand of an atomic",
    );
    catches(mir, "inttoptr i64 %v1", "inttoptr i64 7", "the result");
}

#[test]
fn unordered_float_comparisons() {
    for (op, from, to) in [
        ("eq", "fcmp oeq", "fcmp ueq"),
        ("lt", "fcmp olt", "fcmp ult"),
    ] {
        let mir = format!(
            "fn t::f(_0: f64, _1: f64) -> bool {{ let _2: bool _2 = {op} f64 _0, _1 return _2 }}"
        );
        let module = validates(&mir);
        assert_eq!(module.matches(from).count(), 1, "{module}");
        let why = walk(&mir, &module.replace(from, to)).expect_err(to);
        assert!(why.contains(&format!("`{to}`")), "{why}");
    }
}

#[test]
fn ties_away_instead_of_even() {
    catches(
        "fn t::f(_0: f64) -> f64 { let _1: f64 _1 = to_whole.strict.ties_even f64 _0 return _1 }",
        "llvm.roundeven.f64",
        "llvm.round.f64",
        "the result",
    );
}

#[test]
fn a_nan_returned_without_canonicalizing() {
    catches(
        "fn t::f(_0: f64) -> f64 { let _1: f64 _1 = canonical f64 _0 return _1 }",
        "ret double %v2",
        "ret double %a0",
        "the result",
    );
}

#[test]
fn min_and_max_prefer_a_nan() {
    for op in ["min", "max"] {
        // Testing the second operand for NaN reverses the preference without changing the ordered comparison.
        catches(
            &format!(
                "fn t::f(_0: f64, _1: f64) -> f64 {{ let _2: f64 _2 = {op}.strict f64 _0, _1 return _2 }}"
            ),
            "fcmp uno double %a0, %a0",
            "fcmp uno double %a1, %a1",
            "the result",
        );
    }
}

#[test]
fn minimum_and_maximum_model_nan_and_signed_zero() {
    for (op, intrinsic, other) in [
        ("minimum", "llvm.minimum.f64", "llvm.maximum.f64"),
        ("maximum", "llvm.maximum.f64", "llvm.minimum.f64"),
    ] {
        let mir = format!(
            "fn t::f(_0: f64, _1: f64) -> f64 {{ let _2: f64 _2 = {op}.strict f64 _0, _1 return _2 }}"
        );
        let module = validates(&mir);
        assert_eq!(module.matches(intrinsic).count(), 1, "{module}");
        let all = verdicts(&mir, &module.replace(intrinsic, other));
        let found = all
            .iter()
            .find(|it| it.path == "t::f")
            .expect("the function");
        assert_eq!(found.kind, Kind::Failed, "{found:?}");
    }
}

#[test]
fn minimum_requires_canonical_and_min_keeps_first_tie() {
    let min =
        "fn t::f(_0: f64, _1: f64) -> f64 { let _2: f64 _2 = min.strict f64 _0, _1 return _2 }";
    let module = validates(min);
    let select = module
        .lines()
        .find(|line| line.contains("select i1") && line.contains("double %a1"))
        .expect("the min select");
    let swapped = select.replace(", double %a1, double %a0", ", double %a0, double %a1");
    assert_ne!(select, swapped);
    let all = verdicts(min, &module.replace(select, &swapped));
    assert!(all.iter().any(|it| it.kind == Kind::Failed), "{all:?}");

    let minimum =
        "fn t::f(_0: f64, _1: f64) -> f64 { let _2: f64 _2 = minimum.strict f64 _0, _1 return _2 }";
    let module = validates(minimum);
    let intrinsic = module
        .lines()
        .find(|line| line.contains("@llvm.minimum.f64"))
        .and_then(|line| line.split(" = ").next())
        .expect("the minimum intrinsic result");
    let ret = module
        .lines()
        .find(|line| line.starts_with("  ret double "))
        .expect("the return");
    let dropped = ret.replacen(ret.split_whitespace().last().unwrap(), intrinsic, 1);
    let all = verdicts(minimum, &module.replace(ret, &dropped));
    assert!(all.iter().any(|it| it.kind == Kind::Failed), "{all:?}");
}

#[test]
fn minimum_and_maximum_model_each_simd_lane() {
    let mir = "fn t::f(_0: t0, _1: t0) -> t0 {
        term t0 = simd [f32; 4]
        let _2: t0
        _2 = vector each_lane minimum.strict f32 _0, _1
        _2 = vector each_lane maximum.strict f32 _2, _1
        return _2
    }";
    let module = validates(mir);
    let wrong = module.replace("llvm.minimum.v4f32", "llvm.maximum.v4f32");
    assert_ne!(module, wrong);
    let all = verdicts(mir, &wrong);
    assert!(all.iter().any(|it| it.kind == Kind::Failed), "{all:?}");
}

/// `rint` rounds as the thread does.
#[test]
fn a_rounding_that_the_thread_chooses() {
    let mir = "fn t::f(_0: non_null) -> u32 {
           let _1: f64
           _1 = load *(_0: f64)
           _1 = to_whole.strict.ties_even f64 _1
           store *(_0: f64) = _1
           return 0:u32
         }";
    let module = validates(mir);
    let wrong = module.replace("llvm.roundeven.", "llvm.rint.");
    assert_ne!(module, wrong);
    let all = verdicts(mir, &wrong);
    let found = all
        .iter()
        .find(|it| it.path == "t::f")
        .expect("it is there");
    assert_eq!(found.kind, Kind::Refused, "{found:?}");
}

/// The three words of an array, added up. An induction over the rounds has to see each of these.
const LOOP: &str = "fn t::f(_0: non_null) -> u32 {
   term t0 = [u32; 3]
   let _1: usize let _2: u32 let _3: bool let _4: u32
   _1 = 0:usize
   _2 = 0:u32
   block {
     loop {
       _3 = lt usize _1, 3:usize
       cond _3 { } else { exit 1 }
       _4 = load *(_0: t0)[_1]
       _2 = add.wrapping u32 _2, _4
       _1 = add.strict usize _1, 1:usize
     }
   }
   return _2
 }";

#[test]
fn a_loop_that_starts_with_something_else() {
    catches(
        LOOP,
        "store i32 0, ptr",
        "store i32 1, ptr",
        "LLVM's memory for _2",
    );
}

#[test]
fn a_loop_with_another_step() {
    catches(
        LOOP,
        "add nuw i64 %v15, 1",
        "add nuw i64 %v15, 2",
        "LLVM's memory for _1",
    );
}

#[test]
fn a_store_that_is_gone() {
    let mir = "fn t::f(_0: non_null) -> u32 { store *(_0: u32) = 1:u32 return 0:u32 }";
    let wrong = translate(mir).replace("  store i32 1, ptr %a0, align 4\n", "");
    let all = verdicts(mir, &wrong);
    let found = all
        .iter()
        .find(|it| it.path == "t::f")
        .expect("it is there");
    assert_eq!(found.kind, Kind::Failed, "{found:?}");
}

/// Whatever has no rule is refused by name, and never skipped.
#[test]
fn what_has_no_rule() {
    let mir =
        "fn t::f(_0: u32, _1: u32) -> u32 { let _2: u32 _2 = add.wrapping u32 _0, _1 return _2 }";
    let module = translate(mir);
    let odd = module.replace("add i32", "frobnicate i32");
    let why = walk(mir, &odd).expect_err("nobody knows it");
    assert!(why.contains("`frobnicate`"), "{why}");
    let odd = module.replace(
        "  %v1 = call fastcc",
        "  %v0 = alloca i32, align 4\n  %v1 = tail call fastcc",
    );
    let why = walk(mir, &odd).expect_err("the callee may touch it");
    assert!(why.contains("`tail`"), "{why}");
    // Each says something that nothing here checks.
    for (from, to) in [
        (
            " \"no-builtin-free\" }",
            " \"no-builtin-free\" \"target-cpu\"=\"x86-64\" noreturn }",
        ),
        (
            "@f0.f(i32 %a0, i32 %a1)\n",
            "@f0.f(i32 zeroext %a0, i32 %a1)\n",
        ),
        (
            "@f0.f(i32 %a0, i32 %a1)\n",
            "@f0.f(i32 align 64 %a0, i32 %a1)\n",
        ),
    ] {
        assert_eq!(module.matches(from).count(), 1, "{from}\n{module}");
        walk(mir, &module.replace(from, to)).expect_err(to);
    }
    let branch = "fn t::f(_0: bool) -> u32 { let _1: u32 cond _0 { _1 = 1:u32 } else { _1 = 2:u32 } return _1 }";
    let odd = translate(branch);
    assert_eq!(odd.matches("  store i32 1,").count(), 1, "{odd}");
    let odd = odd.replace(
        "  store i32 1,",
        "  %own = alloca i32, align 4\n  store i32 1,",
    );
    let all = verdicts(branch, &odd);
    let found = all.iter().find(|it| it.kind == Kind::Refused);
    let found = found.expect("the other way lacks it");
    assert!(found.findings[0].why.contains("`alloca`"), "{found:?}");
    // Two pointers may be apart in each round, and not in two of them.
    let odd = translate(LOOP).replace("@f0.f(ptr %a0) #0 {", "@f0.f(ptr noalias %a0) #0 {");
    let all = verdicts(LOOP, &odd);
    let found = all.iter().find(|it| it.kind == Kind::Refused);
    let found = found.expect("a round isn't compared with another");
    assert!(found.findings[0].why.contains("`noalias`"), "{found:?}");
    let odd = module.replace(
        "; t::f",
        "@stray = internal global [4 x i8] zeroinitializer, align 4\n; t::f",
    );
    let all = verdicts(mir, &odd);
    let found = all
        .iter()
        .find(|it| it.name == "stray")
        .expect("it is there");
    assert_eq!(found.kind, Kind::Unreached, "{found:?}");
}

/// LLVM pads a struct that isn't packed, so the same parts are elsewhere.
#[test]
fn a_table_without_its_padding() {
    let mir = "fn t::f() -> non_null { term t0 = impl \"t::Own\" let _0: non_null _0 = table_pointer t0 return _0 }
               impl \"t::Own\" { trait t::Trait term t0 = u32 part t0 }";
    let module = validates(mir);
    let wrong = module.replace("{ i32, i64, i64 } {", "<{ i32, i64, i64 }> <{");
    let wrong = wrong.replace("i64 4, i64 4 }", "i64 4, i64 4 }>");
    let all = verdicts(mir, &wrong);
    let found = all.iter().find(|it| it.kind == Kind::Failed);
    let found = found.expect("the size is at another offset");
    assert!(found.name.starts_with("table."), "{found:?}");
    let wrong = module.replace("i64 4, i64 4 }", "i64 4, i64 4 }, align 1");
    let all = verdicts(mir, &wrong);
    let found = all.iter().find(|it| it.kind == Kind::Failed);
    let found = found.expect("its loads need 8");
    assert!(found.name.starts_with("table."), "{found:?}");
}

/// `mir2llvm-fuzz` found it: 255 is past all lanes, so MIR gives a 0, and LLVM's lane is only an arm of a `select` that isn't taken.
#[test]
fn a_swizzle_with_a_known_index_past_the_end() {
    let lanes = ["255:u8"; 16].join(", ");
    let mir = format!(
        "fn t::f(_0: non_null) -> u8 {{
           term t0 = [u8; 16] term t1 = simd [u8; 16]
           let _1: t0 let _2: t1 let _3: t1 let _4: u8
           _1 = load *(_0: t0)
           _2 = vector from_array _1
           _1 = construct t0.0({lanes})
           _3 = vector from_array _1
           _3 = vector swizzle _2, _3
           _1 = vector to_array _3
           _4 = extract _1.0.3
           return _4
         }}"
    );
    validates(&mir);
    catches(
        &mir,
        "%v43 = select i1 %v41, i8 %v42, i8 0",
        "%v43 = select i1 %v41, i8 %v42, i8 1",
        "the result",
    );
}

/// `mir2llvm-fuzz` found it: with one number in all lanes, the lane at any index is that number, which is still fine where nothing
/// looked it up.
#[test]
fn a_swizzle_of_one_number() {
    let lanes = ["_1"; 16].join(", ");
    let mir = format!(
        "fn t::f(_0: non_null, _1: u8) -> u8 {{
           term t0 = [u8; 16] term t1 = simd [u8; 16]
           let _2: t0 let _3: t1 let _4: t1 let _5: u8
           _2 = load *(_0: t0)
           _4 = vector from_array _2
           _2 = construct t0.0({lanes})
           _3 = vector from_array _2
           _4 = vector swizzle _3, _4
           _2 = vector to_array _4
           _5 = extract _2.0.3
           _5 = bit_xor u8 _5, _1
           store *(_0: u8) = _1
           return _5
         }}"
    );
    validates(&mir);
}

/// `mir2llvm-fuzz` found it: LLVM has the number of the variant from its tag, so the index is another term than MIR's. Only a solver
/// sees that both lead to the same byte, which is set, and it has to know which tags there are.
#[test]
fn a_byte_at_an_index_that_has_two_forms() {
    let mir = "type t::S { variant() variant(i32) discriminants [-85, -79] tag i64 align 8 }
        fn t::f(_0: bool, _1: u8, _2: u32, _3: i32) -> u8 {
           term t0 = t::S term t1 = [u8; 64] term t2 = maybe_uninit t1
           let _4: t0 let _5: t0 let _6: t0 let _7: non_null let _8: u32 let _9: usize let _10: usize let _11: non_null let _12: non_null let _13: unit let _14: u8
           _5 = construct t0.0() _4 = _5
           cond _0 { _6 = construct t0.0() _4 = _6 }
           with_storage _7: t0 {
             store *(_7: t0) = _4
             _8 = variant_at *(_7: t0)
           }
           _8 = bit_xor u32 _8, _2
           _8 = bit_and u32 _8, 63:u32
           _9 = cast u32 -> usize _8
           _8 = bit_and u32 _2, 31:u32
           _10 = cast u32 -> usize _8
           with_storage _11: t2 {
             _13 = bulk fill_bytes(_11, _1, 64:usize)
             _12 = address_of *(_11: t1)[_10]
             store *(_12: i32).unaligned = _3
             _14 = load *(_11: t1)[_9]
           }
           _14 = bit_xor u8 _14, _1
           return _14
         }";
    validates(mir);
    catches(
        mir,
        "= icmp eq i64 %v8, 18446744073709551537",
        "= icmp eq i64 %v8, 18446744073709551531",
        "the result",
    );
}

/// A local and a part of another have one value on each way, so only the order in which they are set says whose each `alloca` is.
/// `_3` is the pair and `_4` the length, so where `_4` is set first the numbers are in the other order. `_7`, the pair's first part,
/// is the number of a variant, for which LLVM has another term than MIR, so that the length is known before the pair is.
fn set_together(first: &str, second: &str) -> String {
    let arm = |n: u32| format!("{first} {second}").replace("LENGTH", &format!("{n}:u64"));
    format!(
        "type t::S {{ variant(u32, u64) }}
         type t::E {{ variant() variant(i32) discriminants [-85, -79] tag i64 align 8 }}
         fn t::f(_0: u8, _1: u64, _2: non_null) -> u64 {{
           term t0 = t::S term t1 = t::E
           let _3: t0 let _4: u64 let _5: u64 let _6: u64 let _7: u32 let _8: u32
           _7 = variant_at *(_2: t1)
           switch _0 {{ 0 => {{ {} }} 1 => {{ {} }} otherwise => {{ {} }} }}
           _8 = extract _3.0.0
           _5 = extract _3.0.1
           _5 = bit_xor u64 _5, _1
           _6 = bit_and u64 _4, _1
           _5 = add.wrapping u64 _5, _6
           _6 = cast u32 -> u64 _8
           _5 = add.wrapping u64 _5, _6
           return _5
         }}",
        arm(3),
        arm(4),
        arm(9)
    )
}

const LENGTH: &str = "_4 = LENGTH";

#[test]
fn locals_that_are_set_to_one_value_in_each_arm() {
    for first in ["7:u32", "_7"] {
        let pair = format!("_3 = construct t0.0({first}, LENGTH)");
        validates(&set_together(LENGTH, &pair));
        validates(&set_together(&pair, LENGTH));
    }
    // Neither takes the other's `alloca` where one of them has something else on a way.
    let mir = set_together(LENGTH, "_3 = construct t0.0(7:u32, LENGTH)");
    let module = validates(&mir);
    let stores: Vec<&str> = module
        .lines()
        .filter(|it| it.contains("store i64 4, "))
        .collect();
    assert_eq!(stores.len(), 2, "{module}");
    for store in stores {
        catches(
            &mir,
            store,
            &store.replace("i64 4", "i64 5"),
            "LLVM's memory for _",
        );
    }
}

/// `mir2llvm-fuzz` found it, as seed 22: `memcmp` gets the address of an element, by an index that has another term than MIR's. It isn't
/// null, as no storage goes around the end of the address space.
#[test]
fn an_element_of_a_storage_is_never_null() {
    let mir = include_str!("fixtures/storage_compare.mir");
    let module = validates(mir);
    let call = module.lines().find(|it| it.contains("call i32 @memcmp("));
    let call = call.expect("it compares");
    let (before, after) = call.split_once("(ptr ").expect("a pointer");
    let (_, after) = after.split_once(',').expect("another one");
    let null = format!("{before}(ptr null,{after}");
    catches(mir, call, &null, "`memcmp`'s first pointer isn't null");
}

/// What Rattle's `allocate` says of a block: `0 < address` and `address + size < 2^64`. So the end isn't null either, and the next
/// byte may be. A block without bytes may be the last address.
#[test]
fn where_a_storage_ends() {
    for (size, step, may_be_null) in [
        (32, 0, false),
        (32, 31, false),
        (32, 32, false),
        (32, 33, true),
        (0, 0, false),
        (0, 1, true),
    ] {
        let mir = format!(
            "fn t::f(_0: non_null, _1: non_null) -> i8 {{
               term t0 = [u8; {size}] let _2: non_null let _3: i8 let _4: unit
               with_storage _2: t0 {{
                 _4 = bulk fill_bytes(_2, 0:u8, {size}:usize)
                 _3 = bulk compare_bytes(_0, _1, 12:usize)
               }}
               return _3
             }}"
        );
        let module = validates(&mir);
        let start = module.split("@llvm.lifetime.start.p0(ptr ").nth(1);
        let own = start
            .and_then(|it| it.split(')').next())
            .expect("a storage");
        let call = module.lines().find(|it| it.contains("call i32 @memcmp("));
        let call = call.expect("it compares");
        assert!(call.contains("(ptr %a0,"), "{call}");
        let other = call.replace("(ptr %a0,", "(ptr %inside,");
        let step_to = format!("  %inside = getelementptr [1 x i8], ptr {own}, i64 {step}\n{other}");
        let all = verdicts(&mir, &module.replace(call, &step_to));
        let why: Vec<&str> = all
            .iter()
            .flat_map(|it| &it.findings)
            .map(|it| it.why.as_str())
            .collect();
        // MIR compares something else, so it is wrong wherever that is.
        assert!(!why.is_empty());
        assert_eq!(
            why.iter().any(|it| it.contains("first pointer isn't null")),
            may_be_null,
            "{step} of {size}: {why:?}"
        );
    }
}

/// `mir2llvm-fuzz` found it, as function 40 of seed 90017: LLVM's index has another term than MIR's, and is itself read at such an index. Only a solver sees that all of
/// them lead to the same bytes, which are set, and it has to know so of each load that an address depends on.
#[test]
fn a_byte_at_an_index_that_was_read_at_another() {
    catches(
        include_str!("fixtures/storage_indices.mir"),
        "%v37, 15",
        "%v37, 14",
        "which may have no value",
    );
}

/// MIR never set the byte that LLVM reads.
#[test]
fn a_byte_that_nothing_set() {
    catches(
        "fn t::f(_0: u8) -> u8 {
           term t0 = [u8; 2] term t1 = maybe_uninit t0 let _1: non_null let _2: u8
           with_storage _1: t1 { store *(_1: t0)[1:usize] = _0 _2 = load *(_1: t0)[1:usize] }
           _2 = bit_xor u8 _2, _0
           return _2
         }",
        "%v3 = getelementptr [1 x i8], ptr %v1, i64 1",
        "%v3 = getelementptr [1 x i8], ptr %v1, i64 0",
        "which may have no value",
    );
}
