//! That the check sees each kind of mistake that a translator could make. Each control is a small function of MIR and the module that
//! `mir2llvm` writes for it, with one thing wrong in that text. The solvers have to give numbers for which it goes wrong.

use mir2llvm::{Facts, Options, Request, Target};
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
    let (mut all, _) = settle(&[reports], 20).expect("the solvers answer");
    all.remove(0)
}

fn translate(mir: &str) -> String {
    let request = Request {
        exports: &["t::f".to_string()],
        ..Request::default()
    };
    let options = Options {
        target: Target::LinuxX64,
        facts: Facts::ALL,
        ..Options::default()
    };
    mir2llvm::translate(&parse(mir).expect("it is MIR"), &request, &options)
        .expect("it has a translation")
        .text
}

/// Checks that the module is fine, and that it isn't once this text is another. `goal` is what no longer holds.
#[track_caller]
fn catches(mir: &str, from: &str, to: &str, goal: &str) {
    let module = translate(mir);
    for it in verdicts(mir, &module) {
        assert_eq!(it.kind, Kind::Validated, "{it:?}\n{module}");
    }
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
    let (all, _) = settle(&[reports], 20).expect("the solvers answer");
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
    let module = translate(mir);
    for it in verdicts(mir, &module) {
        assert_eq!(it.kind, Kind::Validated, "{it:?}\n{module}");
    }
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
            "{ nounwind }",
            "{ nounwind \"target-cpu\"=\"x86-64\" noreturn }",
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
    let module = translate(mir);
    for it in verdicts(mir, &module) {
        assert_eq!(it.kind, Kind::Validated, "{it:?}\n{module}");
    }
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

/// Both are read by hand, so neither may take the check down with it.
#[test]
fn mir_with_a_local_that_it_lacks_is_refused() {
    let mir = |statement: &str| {
        format!(
            "fn t::f(_0: u32) -> u32 {{ term t0 = simd [u8; 16] let _1: u32 let _2: t0 {statement} return _0 }}"
        )
    };
    let module = translate(&mir("_1 = add.wrapping u32 _0, 1:u32"));
    walk(&mir("_1 = add.wrapping u32 _0, 1:u32"), &module).expect("both have rules");
    for statement in [
        "_9 = add.wrapping u32 _0, 1:u32",
        "_9 = vector to_bitmask _2",
        "_9 = call t::f(_0)",
        "_9 = read_constant t0.t::Step.0",
        "_1 = _9",
        "loop { _9 = _0 }",
    ] {
        let module = match statement.starts_with("loop") {
            true => translate(&mir("loop { _1 = _0 }")),
            false => module.clone(),
        };
        let reports = walk(&mir(statement), &module).expect("the other function is fine");
        let shown = format!("{reports:?}");
        assert!(
            shown.contains("there is no local _9") || shown.contains("no such local"),
            "{statement}: {shown}"
        );
    }
}

#[test]
fn a_call_that_lacks_arguments_is_refused() {
    let mir = "fn t::f(_0: non_null, _1: non_null) -> u32 { term t0 = [u64; 32] let _2: t0
        _2 = load *(_0: t0) store *(_1: t0) = _2 return 0:u32 }";
    let module = translate(mir);
    let shown = |module: &str| format!("{:?}", walk(mir, module).expect("the export is fine"));
    assert!(!shown(&module).contains("Refused"), "{module}");
    let all = [
        "ptr align 8 %v1, ptr align 8 %a0, i64 256, i1 false",
        "ptr align 8 %a1, ptr align 8 %v1, i64 256, i1 false",
    ];
    for whole in all {
        assert_eq!(module.matches(whole).count(), 1, "{module}");
        let arguments: Vec<&str> = whole.split(", ").collect();
        for count in 0..arguments.len() {
            let found = shown(&module.replace(whole, &arguments[..count].join(", ")));
            let why = format!("`llvm.memcpy.p0.p0.i64` has {count} arguments, and not 4");
            assert!(found.contains(&why), "{why}: {found}");
        }
    }
}
