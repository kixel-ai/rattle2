//! That modules for wasm32 are read with addresses of 32 bits, and that LLVM traps just where a strict operator has no result with those:
//! small functions are validated, a mistake in each is seen, and what only a proof for 64 bits says is refused by name.

use mir2llvm::{Request, Wasm32Options};
use mir2llvm_tv::subject;
use mir2llvm_tv::verdict::{Kind, Verdict, settle};
use rattle_ir::parse::parse;

fn translate(mir: &str) -> String {
    try_translate(mir).expect("it has a translation")
}

fn try_translate(mir: &str) -> Result<String, String> {
    let request = Request {
        exports: &["t::f".to_string()],
        ..Request::default()
    };
    // It takes no facts, as Rattle proves them for 64 bits alone.
    let options = Wasm32Options::default();
    mir2llvm::translate(&parse(mir).expect("it is MIR"), &request, options).map(|it| it.text)
}

fn unguarded_module(mir: &str) -> String {
    let stripped = mir
        .replace(" valid 1 4294967295", " valid 0 4294967295")
        .replace(
            " valid 1 18446744073709551615",
            " valid 0 18446744073709551615",
        )
        .replace(
            " valid 2 18446744073709551615",
            " valid 0 18446744073709551615",
        );
    try_translate(&stripped).expect("it has an unguarded translation")
}

fn verdicts(mir: &str, module: &str) -> Vec<Verdict> {
    let program = parse(mir).expect("it is MIR");
    let reports = subject::walk(&program, module, &["t::f".to_string()]);
    let reports = reports.unwrap_or_else(|why| panic!("{why}\n{module}"));
    let (mut all, _) = settle(&[reports], 20, None).expect("the solvers answer");
    all.remove(0)
}

fn checker_rejects(mir: &str, module: &str, goal: &str) {
    let program = parse(mir).expect("it is MIR");
    match subject::walk(&program, module, &["t::f".to_string()]) {
        Err(error) => assert!(error.contains(goal), "{error}"),
        Ok(reports) => {
            let (all, _) = settle(&[reports], 20, None).expect("the solvers answer");
            let all = all.into_iter().flatten().collect::<Vec<_>>();
            assert!(
                all.iter().any(|it| {
                    matches!(it.kind, Kind::Refused | Kind::Failed)
                        && it.findings.iter().any(|finding| finding.why.contains(goal))
                }),
                "checker did not reject {goal}: {all:?}"
            );
        }
    }
}

#[track_caller]
fn validates(mir: &str) -> String {
    let module = translate(mir);
    assert!(module.contains("wasm32-unknown-unknown"), "{module}");
    let all = verdicts(mir, &module);
    assert!(all.iter().any(|it| it.path == "t::f"), "{all:?}");
    for it in all {
        assert_eq!(it.kind, Kind::Validated, "{it:?}\n{module}");
    }
    module
}

#[test]
fn repr_valid_construct_is_checked_as_unsigned() {
    let mir =
        "fn t::f(_0: usize) -> t0 { term t0 = t::N let _1: t0 _1 = construct t0.0(_0) return _1 }
               type t::N { variant(usize) valid 1 4294967295 }";
    let module = validates(mir);
    assert!(module.contains("icmp ne i32"), "{module}");
    fails(
        mir,
        &module.replace("icmp ne i32", "icmp eq i32"),
        "repr.valid",
    );
}

#[test]
fn repr_valid_transmute_and_store_are_checked() {
    let mir = "fn t::f(_0: u32, _1: non_null) -> t0 {
        term t0 = t::T
        let _2: t0 _2 = intrinsic transmute<u32, t0>(_0)
        store *(_1: t0) = _2
        return _2
    }
    type t::T { variant(u32) valid 1 4294967295 }";
    let module = validates(mir);
    assert_eq!(module.matches("icmp ne i32").count(), 2, "{module}");
    fails(
        mir,
        &module.replace("icmp ne i32", "icmp eq i32"),
        "repr.valid",
    );
}

#[test]
fn repr_valid_static_aggregate_is_refused() {
    let mir = "fn t::f() -> non_null {
        let _0: non_null _0 = static_pointer t::S
        return _0
    }
    static t::S: t0 { term t0 = t::T initial construct t0.0(0:u32) }
    type t::T { variant(u32) valid 1 4294967295 }";
    let error = try_translate(mir).expect_err("invalid repr.valid static");
    assert!(error.contains("static 0 outside repr.valid"), "{error}");
    checker_rejects(mir, &unguarded_module(mir), "static 0 outside repr.valid");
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
    let module = validates(nested);
    assert_eq!(module.matches("icmp ne i32").count(), 1, "{module}");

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
    let module = validates(store);
    assert_eq!(module.matches("icmp ne i32").count(), 2, "{module}");
    fails(
        store,
        &module.replace("icmp ne i32", "icmp eq i32"),
        "repr.valid",
    );
}

#[test]
fn repr_valid_transmute_refuses_enums_and_checks_memory_values() {
    let enum_mir = "fn t::f(_0: u32) -> t0 {
        term t0 = t::E
        let _1: t0 _1 = intrinsic transmute<u32, t0>(_0) return _1
    }
    type t::N { variant(u32) valid 1 4294967295 }
    type t::E { term t0 = t::N variant(t0) variant() }";
    let error = try_translate(enum_mir).expect_err("enum transmute");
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
    validates(option);
    let bounded = option.replace(
        "valid 1 18446744073709551615",
        "valid 2 18446744073709551615",
    );
    let error = try_translate(&bounded).expect_err("bounded Option transmute");
    assert!(
        error.contains("unsupported wasm32 repr.valid transmute into enum"),
        "{error}"
    );
    checker_rejects(
        &bounded,
        &translate(option),
        "unsupported wasm32 repr.valid transmute into enum",
    );

    for source in ["raw_pointer", "f32"] {
        let mir = format!(
            "fn t::f(_0: {source}) -> t0 {{ term t0 = t::N let _1: t0 _1 = intrinsic transmute<{source}, t0>(_0) return _1 }}\n             type t::N {{ variant(u32) valid 1 4294967295 }}"
        );
        let module = validates(&mir);
        assert!(module.contains("load i32"), "{source}: {module}");
    }
}

/// Checks that the module is fine, and that something in it fails once this text is another.
#[track_caller]
fn catches(mir: &str, from: &str, to: &str, goal: &str) {
    let module = validates(mir);
    assert_eq!(module.matches(from).count(), 1, "{from}\n{module}");
    fails(mir, &module.replace(from, to), goal);
}

#[track_caller]
fn fails(mir: &str, wrong: &str, goal: &str) {
    let all = verdicts(mir, wrong);
    let mut found = all.iter().filter(|it| it.kind == Kind::Failed);
    assert!(
        found.any(|it| it.findings.iter().any(|it| it.why.contains(goal))),
        "{all:?}\n{wrong}"
    );
}

#[track_caller]
fn refuses(mir: &str, module: &str, goal: &str) {
    let all = verdicts(mir, module);
    let mut found = all.iter().filter(|it| it.kind == Kind::Refused);
    assert!(
        found.any(|it| it.findings.iter().any(|it| it.why.contains(goal))),
        "{all:?}\n{module}"
    );
}

#[test]
fn an_element_of_a_slice() {
    catches(
        "fn t::f(_0: non_null, _1: usize) -> u64 { term t0 = [u64; 4] let _2: u64 _2 = load *(_0: t0)[_1] return _2 }",
        "getelementptr [8 x i8], ptr %a0, i32 %a1",
        "getelementptr [4 x i8], ptr %a0, i32 %a1",
        "where MIR touches nothing",
    );
}

/// `mir2llvm` writes a known offset with 64 bits here too.
#[test]
fn a_field_after_a_pointer() {
    let mir = "fn t::f(_0: non_null) -> usize {
           term t0 = t::Own let _1: usize let _2: usize
           _1 = load *(_0: t0).0.1
           _2 = load *(_0: t0).0.2
           _1 = sub.wrapping usize _1, _2
           return _1
         }
         type t::Own { variant(raw_pointer, usize, usize) }";
    catches(mir, "i64 8", "i64 4", "the result");
    // An index is cut to the 32 bits of an address, or its sign goes on.
    let module = translate(mir);
    for same in ["i64 4294967304", "i32 8"] {
        for it in verdicts(mir, &module.replace("i64 8", same)) {
            assert_eq!(it.kind, Kind::Validated, "{same}: {it:?}");
        }
    }
}

#[test]
fn addresses_that_wrap_around() {
    let mir = "fn t::f(_0: raw_pointer, _1: usize) -> isize {
           let _2: isize let _3: raw_pointer
           _2 = truncating_cast usize -> isize _1
           _3 = intrinsic offset(_0, _2)
           _2 = intrinsic distance(_3, _0)
           _2 = add.wrapping isize _2, 2147483647:isize
           return _2
         }";
    catches(mir, "2147483647", "2147483646", "the result");
}

/// Only a fetch takes a word in place of a pointer. All five operations touch four bytes.
#[test]
fn pointer_atomics() {
    let mir = "fn t::f(_0: non_null, _1: raw_pointer, _2: usize) -> raw_pointer {
        let _3: raw_pointer let _4: unit
        _3 = intrinsic atomic_load.acquire_release<raw_pointer>(_0)
        _3 = intrinsic swap.acquire_release<raw_pointer>(_0, _3)
        _3 = intrinsic compare_exchange.acquire_release<raw_pointer>(_0, _3, _1)
        _4 = intrinsic atomic_store.acquire_release<raw_pointer>(_0, _3)
        _3 = intrinsic fetch.min.strict.seq_cst<raw_pointer>(_0, _2)
        return _3
    }";
    catches(mir, "atomicrmw umin", "atomicrmw min", "another atomic");
}

/// A call passes one of up to 8 bytes in registers here, and the address of a larger one, which a target of 64 bits would pass so too.
#[test]
fn values_of_a_few_words() {
    for fields in [
        "usize, usize",
        "u8, u8, u8, u8, u8",
        "u32, u32, u32",
        "raw_pointer, u8, u8, u8",
        "u64, usize",
    ] {
        validates(&format!(
            "fn t::f(_0: non_null, _1: non_null) -> unit {{
               term t0 = t::Own let _2: t0
               _2 = load *(_0: t0)
               _2 = call t::g(_2)
               store *(_1: t0) = _2
               return 0:unit
             }}
             fn t::g(_0: t0) -> t0 {{ term t0 = t::Own return _0 }}
             type t::Own {{ variant({fields}) }}"
        ));
    }
}

const STATIC: &str = "fn t::f() -> isize {
   term t0 = t::Own let _0: raw_pointer let _1: isize
   _0 = static_pointer t::OWN
   _1 = load *(_0: t0).0.1
   return _1
 }
 static t::OWN: t0 { term t0 = t::Own initial construct t0.0(static t::NUMBER 0, 6:isize, 7:u8) }
 static t::NUMBER: u32 { initial 5:u32 }
 type t::Own { variant(raw_pointer, isize, u8) }";

#[test]
fn a_static_with_an_address() {
    catches(
        STATIC,
        "\\06\\00\\00\\00",
        "\\06\\00\\00\\01",
        "byte 7 of t::OWN",
    );
}

/// MIR has a negative `isize` with 64 bits. `mir2llvm` refuses each for now, so these are the modules for other numbers with that one in
/// its place.
#[test]
fn negative_words() {
    let minus_two = "18446744073709551614:isize";
    let module = translate(STATIC).replace("\\06\\00\\00\\00", "\\FE\\FF\\FF\\FF");
    let mir = STATIC.replace("6:isize", minus_two);
    for it in verdicts(&mir, &module) {
        assert_eq!(it.kind, Kind::Validated, "{it:?}\n{module}");
    }
    let mir = "fn t::f(_0: isize) -> isize {
           let _1: isize
           switch _0 { 6 => { _1 = 5:isize } 3 => { _1 = 2:isize } otherwise => { _1 = _0 } }
           return _1
         }";
    let module = validates(mir);
    let (from, to) = ("i32 6, label", "i32 4294967294, label");
    assert_eq!(module.matches(from).count(), 1, "{module}");
    let (mir, module) = (
        mir.replace("6 =>", "18446744073709551614 =>"),
        module.replace(from, to),
    );
    for it in verdicts(&mir, &module) {
        assert_eq!(it.kind, Kind::Validated, "{it:?}\n{module}");
    }
    let all = verdicts(&mir, &module.replace(to, "i32 4294967293, label"));
    assert!(all.iter().any(|it| it.kind == Kind::Failed), "{all:?}");
    // Its low 32 bits are those of 6, and it isn't 6.
    refuses(
        &mir.replace("18446744073709551614", "4294967302"),
        &module,
        "isn't a isize here",
    );
}

/// Rattle counted it by layouts for 64 bits.
#[test]
fn an_address_further_into_a_static() {
    let mir = STATIC.replace("t::NUMBER 0", "t::NUMBER 2");
    let module = translate(STATIC);
    refuses(
        &mir,
        &module,
        "an address 2 bytes into the static t::NUMBER",
    );
}

const DISPATCH: &str = "fn t::f(_0: bool) -> usize {
   term t0 = impl \"t::One\" term t1 = impl \"t::Two\"
   let _1: non_null let _2: usize let _3: usize
   cond _0 { _1 = table_pointer t0 } else { _1 = table_pointer t1 }
   _2 = size_from table(_1).0
   _3 = align_from table(_1).0
   _2 = add.wrapping usize _2, _3
   return _2
 }
 impl \"t::One\" { trait t::Trait term t0 = usize part t0 }
 impl \"t::Two\" { trait t::Trait term t0 = u64 part t0 }";

#[test]
fn the_size_in_a_table() {
    let module = validates(DISPATCH);
    assert!(module.contains("{ i32, i32, i32 }"), "{module}");
    let (from, to) = ("i32 4, i32 4 }", "i32 8, i32 4 }");
    catches(DISPATCH, from, to, "isn't what its type needs");
}

#[test]
fn bulk_operations() {
    for (operation, from, to, goal) in [
        (
            "copy_bytes(_0, _1, _2)",
            "llvm.memmove.",
            "llvm.memcpy.",
            "MIR does a bulk operation next",
        ),
        (
            "copy_nonoverlapping(_0, _1, _2)",
            "i32 %a2, i1",
            "i32 1, i1",
            "an operand of",
        ),
        ("fill_bytes(_0, 7:u8, _2)", "i8 7", "i8 6", "an operand of"),
    ] {
        catches(
            &format!(
                "fn t::f(_0: raw_pointer, _1: raw_pointer, _2: usize) -> unit {{ let _3: unit _3 = bulk {operation} return _3 }}"
            ),
            from,
            to,
            goal,
        );
    }
    let mir = "fn t::f(_0: raw_pointer, _1: raw_pointer, _2: usize) -> i8 {
           let _3: i8 _3 = bulk compare_bytes(_0, _1, _2) return _3
         }";
    catches(
        mir,
        "call i32 @mir2llvm_compare_bytes(",
        "call i32 @memcmp(",
        "has bytes to compare",
    );
}

#[test]
fn an_array_that_a_loop_fills() {
    let mir = "fn t::f(_0: non_null, _1: usize) -> unit {
           term t0 = [usize; 100] let _2: t0
           _2 = intrinsic repeat<t0>(_1)
           store *(_0: t0) = _2
           return 0:unit
         }";
    let module = validates(mir);
    assert!(module.contains("phi i64"), "{module}");
    catches(mir, ", 400\n", ", 396\n", "LLVM never wrote byte 396");
}

/// `mir2llvm-fuzz` found it: 0 - 1 traps, but no round starts with the 0 that the loop does.
#[test]
fn a_loop_that_would_trap_with_its_first_number() {
    let mir = "fn t::f() -> u32 {
           let _0: u32 let _1: bool
           _0 = 0:u32
           block { loop {
             _1 = eq u32 _0, 0:u32
             cond _1 { exit 1 }
             _0 = sub.strict u32 _0, 1:u32
           } }
           return _0
         }";
    validates(mir);
    catches(
        mir,
        "store i32 0, ptr %v1",
        "store i32 1, ptr %v1",
        "LLVM's memory for _0",
    );
}

/// WebAssembly has one thread here, so what is a thread's own is a plain global.
#[test]
fn a_thread_local() {
    catches(
        "fn t::f() -> raw_pointer { let _0: raw_pointer _0 = thread_local_pointer t::OWN return _0 }
         thread_local t::OWN: usize { }",
        "internal global",
        "internal thread_local global",
        "another thread local",
    );
}

const INTEGERS: [&str; 12] = [
    "u8", "i8", "u16", "i16", "u32", "i32", "u64", "i64", "u128", "i128", "usize", "isize",
];

/// Where a solver has to look at all inputs, those that have a result and those that trap.
#[test]
fn each_strict_operator_of_each_type() {
    let mut statements: Vec<(String, String)> = Vec::new();
    for ty in INTEGERS {
        let mut both = |op: &str| {
            let it = format!(
                "fn t::NAME(_0: {ty}, _1: {ty}) -> {ty} {{ _0 = {op} {ty} _0, _1 return _0 }}"
            );
            statements.push((format!("{op} {ty}"), it));
        };
        for op in ["add", "sub", "mul", "div", "rem", "shl", "shr"] {
            both(&format!("{op}.strict"));
        }
        // These trap only for a divisor of zero.
        for op in ["div", "rem"] {
            for mode in ["wrapping", "saturating"] {
                both(&format!("{op}.{mode}"));
            }
        }
        for amount in ["u8", "u32", "u64", "isize"] {
            let it = format!(
                "fn t::NAME(_0: {ty}, _1: {amount}) -> {ty} {{ _0 = shl.strict {ty} _0, _1 return _0 }}"
            );
            statements.push((format!("{ty} by {amount}"), it));
        }
        if ty.starts_with('i') {
            for op in ["neg", "abs.strict"] {
                let it = format!("fn t::NAME(_0: {ty}) -> {ty} {{ _0 = {op} {ty} _0 return _0 }}");
                statements.push((format!("{op} {ty}"), it));
            }
        } else {
            for op in ["funnel_shl", "funnel_shr"] {
                let it = format!(
                    "fn t::NAME(_0: {ty}, _1: usize) -> {ty} {{ _0 = intrinsic {op}(_0, _0, _1) return _0 }}"
                );
                statements.push((format!("{op} {ty}"), it));
            }
        }
        for to in INTEGERS {
            let it = format!(
                "fn t::NAME(_0: {ty}) -> {to} {{ let _1: {to} _1 = cast {ty} -> {to} _0 return _1 }}"
            );
            statements.push((format!("{ty} -> {to}"), it));
        }
        for float in ["f32", "f64"].iter().filter(|_| !ty.ends_with("128")) {
            for how in ["cast", "truncating_cast"] {
                let it = format!(
                    "fn t::NAME(_0: {float}) -> {ty} {{ let _1: {ty} _1 = {how} {float} -> {ty} _0 return _1 }}"
                );
                statements.push((format!("{float} -> {ty}"), it));
            }
        }
    }
    let mut mir = String::new();
    let mut exports = Vec::new();
    for (index, (_, it)) in statements.iter().enumerate() {
        mir += &it.replace("NAME", &format!("f{index}"));
        mir.push('\n');
        exports.push(format!("t::f{index}"));
    }
    let request = Request {
        exports: &exports,
        ..Request::default()
    };
    let options = Wasm32Options::default();
    let program = parse(&mir).expect("it is MIR");
    let module = mir2llvm::translate(&program, &request, options).expect("it has a translation");
    let reports = subject::walk(&program, &module.text, &exports).expect("both have rules");
    let (all, _) = settle(&[reports], 20, None).expect("the solvers answer");
    for it in &all[0] {
        let index = it.path.strip_prefix("t::f").and_then(|it| it.parse().ok());
        let name = index.map(|it: usize| &statements[it]);
        assert_eq!(it.kind, Kind::Validated, "{name:?}: {it:?}");
    }
    for (path, name) in exports.iter().zip(&statements) {
        assert!(all[0].iter().any(|it| it.path == *path), "{name:?}");
    }
}

/// With numbers that are known, one test always holds or never does.
#[test]
fn operators_on_constants() {
    for (statement, traps) in [
        ("_0 = add.strict usize 4294967294:usize, 1:usize", false),
        ("_0 = add.strict usize 4294967295:usize, 1:usize", true),
        ("_0 = sub.strict usize 0:usize, 1:usize", true),
        ("_0 = mul.strict usize 65536:usize, 65535:usize", false),
        ("_0 = mul.strict usize 65536:usize, 65536:usize", true),
        ("_0 = div.strict usize _0, 3:usize", false),
        ("_0 = div.strict usize _0, 0:usize", true),
        ("_0 = shl.strict usize _0, 31:usize", false),
        ("_0 = shl.strict usize _0, 32:usize", true),
        ("_0 = cast u64 -> usize 4294967295:u64", false),
        ("_0 = cast u64 -> usize 4294967296:u64", true),
    ] {
        let mir = format!("fn t::f(_0: usize) -> usize {{ {statement} return _0 }}");
        let module = validates(&mir);
        // Whatever comes after a test that never holds isn't looked at.
        let at = module.find("  ret i32 ").expect("it returns");
        let wrong = format!("{}  ret i32 7{}", &module[..at], &module[at + 13..]);
        let wrong = match wrong[at + 11..].find('\n') {
            Some(end) => format!("{}{}", &wrong[..at + 11], &wrong[at + 11 + end..]),
            None => wrong,
        };
        let is_fine = verdicts(&mir, &wrong)
            .iter()
            .all(|it| it.kind == Kind::Validated);
        assert_eq!(is_fine, traps, "{statement}\n{wrong}");
    }
}

/// Later operators, memory and loops go on from where a test holds.
#[test]
fn what_comes_after_a_test() {
    for mir in [
        // An element past one that is counted, whose size is counted too.
        "fn t::f(_0: non_null, _1: usize, _2: usize) -> u64 {
           term t0 = [u64; 4] let _3: usize let _4: u64
           _3 = add.strict usize _1, _2
           _4 = load *(_0: t0)[_3]
           _3 = mul.strict usize _3, _2
           store *(_0: t0)[_1] = _4
           _4 = cast usize -> u64 _3
           return _4
         }",
        "fn t::f(_0: usize) -> usize {
           let _1: usize let _2: bool
           _1 = 0:usize
           block { loop {
             _2 = lt usize _1, _0
             cond _2 {} else { exit 1 }
             _1 = add.strict usize _1, 3:usize
             exit 0
           } }
           return _1
         }",
        "fn t::f(_0: bool, _1: isize) -> isize {
           cond _0 { _1 = neg isize _1 } else { _1 = abs.strict isize _1 }
           _1 = sub.strict isize _1, 1:isize
           return _1
         }",
        "fn t::f(_0: u32) -> u32 {
           let _1: bool
           _1 = lt u32 _0, 9:u32
           cond _1 { _0 = sub.strict u32 _0, 1:u32 return _0 } else { unreachable }
         }",
        "fn t::f(_0: usize) -> usize { _0 = add.strict usize _0, 1:usize abort oops }",
        DISPATCH_STRICT,
    ] {
        let module = validates(mir);
        assert!(module.contains("label %trap\n"), "{module}");
    }
    validates(STATIC_STRICT);
}

const DISPATCH_STRICT: &str = "fn t::f(_0: bool, _1: u64) -> u64 {
   term t0 = impl \"t::One\" term t1 = impl \"t::Two\"
   let _2: non_null let _3: u64 let _4: usize let _5: u64
   cond _0 { _2 = table_pointer t0 } else { _2 = table_pointer t1 }
   _3 = call method table(_2).t::Trait.0(_1)
   _4 = size_from table(_2).0
   _5 = cast usize -> u64 _4
   _3 = mul.strict u64 _3, _5
   return _3
 }
 fn t::one(_0: u64) -> u64 { _0 = add.strict u64 _0, 1:u64 return _0 }
 fn t::two(_0: u64) -> u64 { _0 = sub.strict u64 _0, 1:u64 return _0 }
 impl \"t::One\" { trait t::Trait term t0 = usize part t0 method t::one }
 impl \"t::Two\" { trait t::Trait term t0 = u64 part t0 method t::two }";

const STATIC_STRICT: &str = "fn t::f(_0: isize) -> isize {
   term t0 = t::Own let _1: raw_pointer let _2: isize
   _1 = static_pointer t::OWN
   _2 = load *(_1: t0).0.1
   _2 = mul.strict isize _2, _0
   store *(_1: t0).0.1 = _2
   return _2
 }
 static t::OWN: t0 { term t0 = t::Own initial construct t0.0(5:u32, 6:isize) }
 type t::Own { variant(u32, isize) }";

const ADD: &str = "fn t::f(_0: usize, _1: usize) -> usize { let _2: usize _2 = add.strict usize _0, _1 return _2 }";
const GOES_ON: &str = "has a result where LLVM goes on";
const TRAPS: &str = "has a result where LLVM traps";
/// What follows MIR's operator is no test of it.
const NO_TEST: &str = "MIR does a return next, and LLVM `br i1";

#[test]
fn a_test_that_is_missing() {
    const TWICE: &str = "_0 = add.strict usize _2, _2 return _0";
    // The condition isn't looked at, or there is no branch at all.
    catches(ADD, "br i1 %v4,", "br i1 true,", GOES_ON);
    fails(ADD, &translate(&ADD.replace("strict", "wrapping")), GOES_ON);
    let after = ADD.replace("return _2", TWICE);
    let less = ADD
        .replace("strict", "wrapping")
        .replace("return _2", TWICE);
    fails(&after, &translate(&less), GOES_ON);
}

#[test]
fn a_test_of_something_else() {
    // Inverted, both are wrong. A signed overflow is another one.
    for goal in [GOES_ON, TRAPS] {
        catches(ADD, "xor i1 %v3, true", "xor i1 %v3, false", goal);
        let from = "call { i32, i1 } @llvm.uadd.with.overflow.i32(";
        catches(ADD, from, &from.replace("uadd", "sadd"), goal);
    }
    let shift = ADD.replace("add", "shl");
    catches(
        &shift,
        "icmp ule i32 %a1, 31",
        "icmp ule i32 %a1, 32",
        GOES_ON,
    );
    catches(
        &shift,
        "icmp ule i32 %a1, 31",
        "icmp ule i32 %a1, 30",
        TRAPS,
    );
    // The two ways of the branch.
    let module = validates(ADD);
    let branch = "label %holds5, label %trap";
    assert_eq!(module.matches(branch).count(), 1, "{module}");
    fails(
        ADD,
        &module.replace(branch, "label %trap, label %holds5"),
        NO_TEST,
    );
}

/// MIR's own `abort` is another thing than a trap, and what traps never goes on.
#[test]
fn a_block_that_does_not_trap() {
    for to in ["call void @mir2llvm_abort()", "fence seq_cst"] {
        catches(ADD, "call void @llvm.trap()", to, NO_TEST);
    }
    let trap = "  call void @llvm.trap()\n  unreachable";
    catches(ADD, trap, "  ret i32 0", NO_TEST);
    // MIR traps nowhere here.
    let mir = "fn t::f(_0: usize) -> usize { abort oops }";
    catches(
        mir,
        "call void @mir2llvm_abort()",
        "call void @llvm.trap()",
        "MIR does an abort next",
    );
    let mir = "fn t::f(_0: usize) -> usize { return _0 }";
    let module = validates(mir).replace(
        "  ret i32 %a0\n",
        "  %v1 = icmp ne i32 %a0, 0\n  br i1 %v1, label %holds2, label %trap\nholds2:\n  ret i32 %a0\ntrap:\n  call void @llvm.trap()\n  unreachable\n",
    );
    assert!(module.contains("holds2"), "{module}");
    fails(mir, &module, "MIR does a return next");
}

/// Puts the first line with this right after the function's start, before any test.
#[track_caller]
fn too_early(mir: &str, part: &str) -> String {
    let module = validates(mir);
    let (head, tail) = module.split_at(module.find("@f0.f(").expect("the function"));
    let own = tail.lines().find(|it| it.contains(part));
    let line = format!("{}\n", own.unwrap_or_else(|| panic!("{part}\n{module}")));
    let start = "entry:\n";
    let tail = tail
        .replacen(&line, "", 1)
        .replacen(start, &format!("{start}{line}"), 1);
    format!("{head}{tail}")
}

/// A trap that comes after undefined behaviour may never come.
#[test]
fn undefined_before_a_test() {
    for (op, ty, part, goal) in [
        ("div.strict", "usize", " = udiv i32", "`udiv` isn't by zero"),
        (
            "rem.strict",
            "isize",
            " = srem i32",
            "the quotient of `srem` fits",
        ),
        ("div.wrapping", "u64", " = udiv i64", "`udiv` isn't by zero"),
        (
            "shl.strict",
            "usize",
            " = shl i32",
            "`shl` is by less than 32",
        ),
        (
            "shr.strict",
            "i64",
            " = ashr i64",
            "`ashr` is by less than 64",
        ),
    ] {
        let mir = format!(
            "fn t::f(_0: {ty}, _1: {ty}) -> {ty} {{ let _2: {ty} _2 = {op} {ty} _0, _1 return _2 }}"
        );
        fails(&mir, &too_early(&mir, part), goal);
    }
    let mir = "fn t::f(_0: f64) -> usize { let _1: usize _1 = truncating_cast f64 -> usize _0 return _1 }";
    fails(
        mir,
        &too_early(mir, " = fptoui double"),
        "`fptoui` is of a number that fits",
    );
    // MIR only reads there if it has the sum.
    let mir = "fn t::f(_0: non_null, _1: usize) -> u32 {
           let _2: u32 let _3: usize
           _3 = add.strict usize _1, _1
           _2 = load *(_0: u32)
           return _2
         }";
    fails(
        mir,
        &too_early(mir, " = load i32"),
        "where MIR touches nothing",
    );
    // A flag gives poison there.
    let mir = ADD.replace("strict", "wrapping");
    catches(
        &mir,
        "add i32",
        "add nuw i32",
        "`nuw` is on a `add` that fits",
    );
}

#[test]
fn a_write_and_a_test_in_another_order() {
    let mir = |first: &str, second: &str| {
        format!(
            "fn t::f(_0: non_null, _1: usize, _2: usize) -> usize {{ let _3: usize {first} {second} return _3 }}"
        )
    };
    let (add, store) = ("_3 = add.strict usize _1, _2", "store *(_0: usize) = _2");
    let (early, late) = (mir(store, add), mir(add, store));
    fails(&early, &validates(&late), "doesn't write where MIR does");
    fails(&late, &validates(&early), NO_TEST);
}

/// LLVM has one test for all lanes, and each of a cast's or a division's tests is needed.
#[test]
fn tests_of_several_things() {
    let mir = "fn t::f(_0: non_null) -> unit {
           term t0 = simd [u32; 4] let _1: t0
           _1 = load *(_0: t0)
           _1 = vector each_lane div.strict u32 _1, _1
           _1 = vector each_lane add.strict u32 _1, _1
           store *(_0: t0) = _1
           return 0:unit
         }";
    let module = validates(mir);
    let all = "@llvm.vector.reduce.and.v4i1(";
    assert_eq!(
        module.matches(&format!("call i1 {all}")).count(),
        2,
        "{module}"
    );
    let any = all.replace("and", "or");
    fails(mir, &module.replace(all, &any), GOES_ON);

    let cast = "fn t::f(_0: i64) -> usize { let _1: usize _1 = cast i64 -> usize _0 return _1 }";
    // The other test, of the high bits, says it too.
    let module = validates(cast);
    assert_eq!(module.matches("icmp sge i64 %a0, 0").count(), 1, "{module}");
    let same = module.replace("icmp sge i64 %a0, 0", "icmp sge i64 0, 0");
    for it in verdicts(cast, &same) {
        assert_eq!(it.kind, Kind::Validated, "{it:?}\n{same}");
    }
    catches(cast, "zext i32", "sext i32", TRAPS);
    let cast = "fn t::f(_0: isize) -> u64 { let _1: u64 _1 = cast isize -> u64 _0 return _1 }";
    catches(cast, "icmp sge i32 %a0, 0", "icmp sge i32 %a0, -1", GOES_ON);
    let cast = "fn t::f(_0: u64) -> isize { let _1: isize _1 = cast u64 -> isize _0 return _1 }";
    catches(
        cast,
        "icmp eq i64 %v2, %a0",
        "icmp ule i64 %v2, %a0",
        GOES_ON,
    );
    catches(cast, "icmp sge i32 %v1, 0", "icmp sge i32 %v1, 1", TRAPS);
    let div = "fn t::f(_0: isize, _1: isize) -> isize { let _2: isize _2 = div.strict isize _0, _1 return _2 }";
    catches(div, "icmp eq i32 %a1, -1", "icmp eq i32 %a1, 1", GOES_ON);
    catches(div, "icmp eq i32 %a1, -1", "icmp eq i32 %a1, 1", TRAPS);

    for (float, end, most) in [
        ("f64", "0x41F0000000000000", "0x41E0000000000000"),
        ("f32", "0x41F0000000000000", "0x41E0000000000000"),
    ] {
        let mir = format!(
            "fn t::f(_0: {float}) -> u32 {{ let _1: u32 _1 = cast {float} -> u32 _0 return _1 }}"
        );
        catches(&mir, end, most, GOES_ON);
        catches(&mir, "fcmp oge", "fcmp ogt", GOES_ON);
        // No register has this number in 32 bits.
        if float == "f32" {
            let module = translate(&mir).replace(end, "0x41EFFFFFFFFFFFFF");
            let why = subject::walk(
                &parse(&mir).expect("it is MIR"),
                &module,
                &["t::f".to_string()],
            );
            assert!(
                why.expect_err("no such float")
                    .contains("no rule for the constant")
            );
        }
    }
}

/// An offset by the layout for 64 bits, after a test that is right.
#[test]
fn a_wrong_offset_after_a_test() {
    let mir = "fn t::f(_0: non_null, _1: usize) -> usize {
           term t0 = t::Own term t1 = [t0; 8] let _2: usize
           _1 = add.strict usize _1, 1:usize
           _2 = load *(_0: t1)[_1].0.1
           return _2
         }
         type t::Own { variant(raw_pointer, usize) }";
    catches(
        mir,
        "getelementptr [8 x i8]",
        "getelementptr [16 x i8]",
        "where MIR touches nothing",
    );
    catches(mir, ", i64 4\n", ", i64 8\n", "where MIR touches nothing");
}

/// The message of a panic goes nowhere, and what `report` gives is 0.
#[test]
fn a_report() {
    let mir = "fn t::f(_0: raw_pointer, _1: usize) -> isize {
           let _2: isize let _3: isize
           _2 = intrinsic system_call.report(_0, _1)
           _3 = add.strict isize _2, 5:isize
           return _3
         }";
    catches(mir, "i32 0, i32 5)", "i32 1, i32 5)", "the result");
}

/// A constant that 32 bits don't hold is refused and never cut, also beside the module of the one that is left.
#[test]
fn constants_of_64_bits() {
    let mir =
        |bits: &str| format!("fn t::f() -> usize {{ let _0: usize _0 = {bits}:usize return _0 }}");
    let module = translate(&mir("5"));
    refuses(&mir("4294967301"), &module, "isn't a usize here");
}

/// The reader takes just what `mir2llvm` writes for this target.
#[test]
fn a_module_of_another_width() {
    let mir = "fn t::f() -> u32 { abort oops }";
    let program = parse(mir).expect("it is MIR");
    let module = translate(mir);
    for (from, to) in [
        ("p:32:32", "p:64:64"),
        ("wasm32-unknown-unknown", "wasm64-unknown-unknown"),
        ("wasm32-unknown-unknown", "x86_64-unknown-linux-gnu"),
        ("@mir2llvm_allocate(i32,", "@mir2llvm_allocate(i64,"),
        (
            "declare i32 @memcmp",
            "declare void @mir2llvm_wake(ptr, i32) nounwind\ndeclare i32 @memcmp",
        ),
    ] {
        assert_eq!(module.matches(from).count(), 1, "{from}\n{module}");
        let odd = module.replace(from, to);
        let why = subject::walk(&program, &odd, &["t::f".to_string()]).expect_err(to);
        assert!(why.contains("no rule for the line"), "{why}");
    }
}

/// Rattle takes `usize` for `u64`, so its proof lets a call have one for the other.
#[test]
fn calls_with_types_of_another_width() {
    let callee = "fn t::g(_0: u64) -> u64 { return _0 }";
    let mir = |own: &str| {
        format!("fn t::f(_0: {own}) -> u64 {{ let _1: u64 _1 = call t::g(_0) return _1 }} {callee}")
    };
    validates(&mir("u64"));
    let odd = mir("usize");
    refuses(&odd, &translate(&odd), "a call of t::g has other types");
}

/// A pointer's callee has the call's types for Rattle, which has to be so with 32 bits too.
#[test]
fn calls_by_a_pointer() {
    let mir = |own: &str, given: &str| {
        format!(
            "fn t::f(_0: bool, _1: u64) -> u64 {{
               let _2: raw_pointer let _3: {own}
               cond _0 {{ _2 = function_pointer t::one }} else {{ _2 = function_pointer t::two }}
               _3 = truncating_cast u64 -> {own} _1
               _1 = call indirect _2(_3)
               return _1
             }}
             fn t::one(_0: u64) -> u64 {{ _0 = add.strict u64 _0, 1:u64 return _0 }}
             fn t::two(_0: {given}) -> u64 {{ return 2:u64 }}"
        )
    };
    validates(&mir("u64", "u64"));
    for (call, given) in [("u64", "usize"), ("usize", "u64")] {
        let odd = mir(call, given);
        refuses(&odd, &translate(&odd), "which has other types with 32 bits");
    }
    // Rattle tells these apart, so its proof has no such call.
    validates(&mir("u64", "i64"));
}

const METHOD: &str = "fn t::f(_0: bool, _1: u64) -> u64 {
   term t0 = impl \"t::One\" term t1 = impl \"t::Two\"
   let _2: non_null let _3: u64
   cond _0 { _2 = table_pointer t0 } else { _2 = table_pointer t1 }
   _3 = call method table(_2).t::Trait.0(_1)
   return _3
 }
 fn t::one(_0: u64) -> u64 { return _0 }
 fn t::two(_0: u64) -> u64 { _0 = add.wrapping u64 _0, 1:u64 return _0 }
 impl \"t::One\" { trait t::Trait term t0 = usize part t0 method t::one }
 impl \"t::Two\" { trait t::Trait term t0 = u64 part t0 method t::two }";

#[test]
fn a_method_with_types_of_another_width() {
    let module = validates(METHOD);
    let odd = METHOD.replace("fn t::two(_0: u64)", "fn t::two(_0: usize)");
    let odd = odd.replace("_0 = add.wrapping u64 _0, 1:u64 return _0", "return 1:u64");
    refuses(&odd, &translate(&odd), "a call of t::two has other types");
    // Without its case, the same is no less than with 64 bits.
    let case = module
        .lines()
        .find(|it| it.trim_start().starts_with("switch "))
        .expect("a switch");
    let last = case.rfind(" i32 ").expect("a case");
    let less = format!("{} ]", &case[..last]);
    let all = verdicts(&odd, &module.replace(case, &less));
    assert!(
        all.iter().any(|it| it
            .findings
            .iter()
            .any(|it| it.why.contains("has no case for the table"))),
        "{all:?}\n{less}"
    );
}

/// The proof that nothing gets there is for 64 bits alone.
#[test]
fn what_is_never_reached_with_64_bits() {
    catches(
        "fn t::f(_0: bool) -> u32 { cond _0 { return 1:u32 } else { unreachable } }",
        "call void @llvm.trap()",
        "ret i32 2",
        "MIR does `unreachable` next",
    );
    catches(
        "fn t::f(_0: u64) -> usize { let _1: usize _1 = intrinsic transmute<u64, usize>(_0) return _1 }",
        "call void @mir2llvm_abort()",
        "ret i32 2",
        "MIR does a `transmute` between two sizes next",
    );
}

#[test]
fn a_static_indexed_after_a_branch() {
    let mir = "fn t::f(_0: bool) -> u8 {
        term t0 = [u8; 2] let _1: non_null let _2: usize let _3: u8
        _1 = static_pointer t::TABLE
        cond _0 { _2 = 0:usize } else { _2 = 1:usize }
        _3 = load *(_1: t0)[_2]
        return _3
    }
    static t::TABLE: t0 { term t0 = [u8; 2] initial construct t0.0(1:u8, 2:u8) }";
    catches(mir, "\\01\\02", "\\01\\03", "byte 1 of t::TABLE");
}

#[test]
fn nearest_with_ties_away_from_zero() {
    for ty in ["f32", "f64"] {
        let mir = format!(
            "fn t::f(_0: {ty}) -> {ty} {{
            let _1: {ty} _1 = to_whole.strict.ties_away {ty} _0 return _1
        }}"
        );
        catches(&mir, "fcmp oge", "fcmp ogt", "the result");
        catches(&mir, "1.0,", "0x4000000000000000,", "the result");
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

/// What Rattle's `allocate` says of a block: `0 < address` and `address + size < 2^32`. So the end isn't null either, and the next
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
        let step_to = format!("  %inside = getelementptr [1 x i8], ptr {own}, i32 {step}\n{other}");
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
        "%v44, 15",
        "%v44, 14",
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
        "%v3 = getelementptr [1 x i8], ptr %v1, i32 1",
        "%v3 = getelementptr [1 x i8], ptr %v1, i32 0",
        "which may have no value",
    );
}
