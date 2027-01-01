use crate::backend::{Backend, Inputs, Ran, execute};
use crate::check::{Failure, Setup, Wrong};
use crate::extremes::Matrix;
use crate::shrink::shrink;
use crate::tree::{self, Case, Node, Wasm};
use crate::{check_mir, mir, rt};
use mir2llvm::{Facts, NativeOptions, NativeTarget, Request, UnprovedProgram};
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

/// A new folder for a test, which it leaves only if it fails.
fn folder(name: &str) -> PathBuf {
    let it = std::env::temp_dir().join(format!("mir2llvm-fuzz-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&it).expect("a folder");
    it
}

fn leaves<'t>(body: &'t [Node], into: &mut Vec<&'t str>) {
    for it in body {
        match it {
            Node::Leaf(text) => into.push(text),
            Node::Nest(_, bodies) => bodies.iter().for_each(|it| leaves(it, into)),
        }
    }
}

/// So a reduction can take any of them out, and no other reads what nothing set.
#[test]
fn each_piece_sets_its_own_variables_first() {
    for seed in 0..20 {
        let cases = mir::cases(seed, 40, &mut mir::items());
        let mut all = Vec::new();
        cases.iter().for_each(|it| leaves(&it.body, &mut all));
        assert!(all.len() > 100);
        for text in all {
            for variable in tree::variables(text) {
                if tree::is_pooled(variable) || variable == "answer:u64" {
                    continue;
                }
                let name = format!("‹{variable}›");
                let line = text.lines().find(|it| it.contains(&name));
                let line = line.expect("a line with it").trim_start();
                let is_set = line.starts_with(&format!("{name} = "))
                    && line.matches(&name).count() == 1
                    || line.contains(&format!("with_storage {name}: "))
                    || line.contains(&format!("{{ {name} = "));
                assert!(is_set, "{name} in {line}\n{text}");
            }
        }
    }
}

/// A seed of the gate that lacks one would test less than it says.
#[test]
fn all_kinds_are_made_and_validated() {
    let mut items = mir::items();
    let all: Vec<Case> = (0..24)
        .flat_map(|seed| mir::cases(seed, 256, &mut items))
        .collect();
    let of = |wanted: &dyn Fn(&Case) -> bool| {
        let cases: Vec<&Case> = all.iter().filter(|it| wanted(it)).collect();
        mir::program(&cases, &items)
    };
    let modeled = of(&|it| it.is_modeled);
    let on_wasm = of(&|it| it.is_modeled && it.wasm != Wasm::Refused);
    for what in [
        " = cast usize -> isize ",
        "intrinsic transmute<",
        " valid ",
        "intrinsic addr(",
        "intrinsic with_addr(",
        "intrinsic expose_provenance(",
        "intrinsic with_exposed_provenance(",
        " = neg isize ",
        "intrinsic distance(",
        "intrinsic fence()",
        "static_pointer ",
        "to_whole.strict.ties_away ",
        "sha256_rounds ",
        "sha256_schedule ",
    ] {
        assert!(modeled.contains(what), "{what}");
        assert!(on_wasm.contains(what), "{what} on wasm32");
    }
    // One for each of LLVM's: `trunc nuw`, `trunc nsw`, and both of them or a test of the sign.
    for (from, to) in [('u', 'u'), ('i', 'i'), ('u', 'i'), ('i', 'u')] {
        let sizes = ["128", "64", "32", "16", "8"];
        let narrows = |text: &str| {
            sizes.iter().enumerate().any(|(at, own)| {
                let mut less = sizes[at + 1..].iter();
                less.any(|it| text.contains(&format!(" = cast {from}{own} -> {to}{it} ")))
            })
        };
        assert!(narrows(&modeled) && narrows(&on_wasm), "{from} to {to}");
    }
    let rattle = rt::cases(1, 64, &mut rt::items());
    for wasm in [Wasm::Same, Wasm::Word, Wasm::Refused] {
        let is_there = |it: &Case| it.wasm == wasm && it.is_modeled;
        assert!(rattle.iter().any(is_there), "{wasm:?}");
    }
}

/// Each is still a program that all backends know.
#[test]
fn every_reduction_translates() {
    let mut items = mir::items();
    let cases = mir::cases(3, 10, &mut items);
    let mut count = 0;
    for case in &cases {
        for body in tree::smaller(&case.body) {
            let less = Case {
                body,
                ..case.clone()
            };
            let text = mir::program(&[&less], &items);
            let program = rattle_ir::parse::parse(&text);
            let program = program.unwrap_or_else(|it| panic!("{it}\n{text}"));
            let exports = [less.name.clone()];
            let request = Request {
                exports: &exports,
                ..Request::default()
            };
            let options = NativeOptions {
                facts: Facts::ALL,
                ..NativeOptions::new(NativeTarget::LinuxX64)
            };
            let done = mir2llvm::translate(
                UnprovedProgram::new(&program).assume_proven_for_testing(),
                &request,
                options,
            );
            done.unwrap_or_else(|it| panic!("{it}\n{text}"));
            let done = mir2rs::translate_for_testing(&program, &exports);
            done.unwrap_or_else(|it| panic!("{it}\n{text}"));
            count += 1;
        }
    }
    assert!(count > 80, "{count}");
}

#[test]
fn a_seed_always_gives_the_same() {
    let mir = |seed| {
        let mut items = mir::items();
        let cases = mir::cases(seed, 16, &mut items);
        mir::program(&cases.iter().collect::<Vec<_>>(), &items)
    };
    let rattle = |seed| {
        let mut items = rt::items();
        let cases = rt::cases(seed, 16, &mut items);
        rt::program(&cases.iter().collect::<Vec<_>>(), &items)
    };
    assert_eq!(mir(7), mir(7));
    assert_ne!(mir(7), mir(8));
    assert_eq!(rattle(7), rattle(7));
    assert_ne!(rattle(7), rattle(8));
}

/// What a wrong optimization would do.
fn lies(backend: Backend, text: String) -> String {
    match backend {
        Backend::Optimized => text.replace("= xor i16 ", "= or i16 "),
        _ => text,
    }
}

#[test]
fn a_miscompilation_is_found_and_made_small() {
    let folder = folder("lies");
    let mut items = mir::items();
    let cases = mir::cases(0, 12, &mut items);
    let mut setup = Setup::new(folder.clone(), false, false).expect("a host");
    setup.tamper = Some(lies);
    let wrong = Wrong::Answer(Backend::Optimized.name());
    let probe = |cases: &[&Case], inputs: &Inputs, only: Option<&Wrong>| -> Result<(), Failure> {
        check_mir(&setup, cases, &items, inputs, only)
    };
    let inputs = Inputs::Numbers(vec![0, 1, 0x1234_5678_9abc_def0, u64::MAX]);
    let all: Vec<&Case> = cases.iter().collect();
    let failure = probe(&all, &inputs, Some(&wrong)).expect_err("it has another answer");
    assert_eq!(failure.wrong, wrong);
    let named = failure.case.expect("a function that is wrong");
    let shrunk = shrink(&cases, &inputs, &failure, &probe).expect("a smaller one");
    assert_eq!(shrunk.case.name, cases[named].name);
    assert_eq!(shrunk.inputs.len(), 1);
    assert_eq!(shrunk.failure.wrong, wrong);
    assert_eq!(tree::size(&shrunk.case.body), 1, "{:?}", shrunk.case.body);
    std::fs::remove_dir_all(folder).expect("the folder is there");
}

/// There it is several instructions, for which the validator has a rule.
#[test]
fn rounding_ties_away_is_validated_on_wasm() {
    let folder = folder("ties");
    let mut items = mir::items();
    let all: Vec<Case> = (0..24)
        .flat_map(|seed| mir::cases(seed, 256, &mut items))
        .collect();
    let mut cases: Vec<&Case> = all.iter().collect();
    cases.retain(|it| {
        it.is_modeled
            && it.wasm != Wasm::Refused
            && tree::text(&it.body).contains("to_whole.strict.ties_away ")
    });
    assert!(!cases.is_empty());
    let setup = Setup::new(folder.clone(), true, false).expect("a host");
    let inputs = Inputs::Numbers(vec![0]);
    let only = Wrong::Validation("wasm32");
    check_mir(&setup, &cases, &items, &inputs, Some(&only)).expect("no wrong verdict");
    std::fs::remove_dir_all(folder).expect("the folder is there");
}

/// Has wasm32 go on where it has to trap.
fn no_guards(backend: Backend, text: String) -> String {
    match backend {
        Backend::WasmOptimized => {
            text.replace("call void @llvm.trap()\n  unreachable", "ret i64 0")
        }
        _ => text,
    }
}

/// It runs on wasm32 what holds only at 64 bits, both where that is right and where that has to trap.
#[test]
fn a_missing_trap_is_found() {
    let folder = folder("traps");
    let mut items = mir::items();
    let mut cases = mir::cases(1, 256, &mut items);
    cases.retain(|it| matches!(it.wasm, Wasm::TrapsOutside(..)));
    let cases: Vec<&Case> = cases.iter().collect();
    assert!(cases.len() > 5, "{}", cases.len());
    let inputs = Inputs::Numbers(vec![0, 1, 0x1234_5678_9abc_def0, u64::MAX]);
    let mut setup = Setup::new(folder.clone(), true, false).expect("a host");
    check_mir(&setup, &cases, &items, &inputs, None).expect("the same answers");
    setup.tamper = Some(no_guards);
    let wrong = Wrong::Answer(Backend::WasmOptimized.name());
    let failure = check_mir(&setup, &cases, &items, &inputs, Some(&wrong)).expect_err("no trap");
    assert!(
        failure.details.ends_with("and not trap"),
        "{}",
        failure.details
    );
    std::fs::remove_dir_all(folder).expect("the folder is there");
}

/// One that crashes or hangs still says after which call.
#[test]
fn a_program_that_stops_early() {
    let folder = folder("stops");
    let run = |script: &str| -> Ran {
        let mut shell = Command::new("sh");
        let limit = Duration::from_millis(500);
        execute(shell.args(["-c", script]), &folder, None, limit).expect("a shell")
    };
    let fine = run("echo 1; echo 2");
    assert_eq!((fine.answers.len(), fine.stopped), (2, None));
    let crashed = run("echo 1; echo why >&2; exit 3");
    assert_eq!(crashed.answers, ["1"]);
    let why = crashed.stopped.expect("it failed");
    assert!(why.contains('3') && why.contains("why"), "{why}");
    let hung = run("echo 1; exec sleep 60");
    assert_eq!(hung.answers, ["1"]);
    let why = hung.stopped.expect("it hung");
    assert!(why.contains("still runs"), "{why}");
    std::fs::remove_dir_all(folder).expect("the folder is there");
}

/// Each is right for all but the extremes: the second of two equal numbers, or the other operator for a NaN and two zeros.
fn wrong_extremes(backend: Backend, text: String) -> String {
    match backend {
        Backend::Optimized => text.replace("= fcmp ogt ", "= fcmp oge "),
        _ => text,
    }
}

fn wrong_minimum(backend: Backend, text: String) -> String {
    match backend {
        Backend::Optimized => text.replace("@llvm.minimum.", "@llvm.minimumnum."),
        _ => text,
    }
}

/// `--extremes` compares with Rattle's interpreter too, which needs the toolchain.
#[test]
fn a_wrong_tie_or_nan_is_found() {
    let folder = folder("extremes");
    for (tamper, operator) in [
        (wrong_extremes as crate::backend::Tamper, "min"),
        (wrong_minimum, "minimum"),
    ] {
        for lanes in [0, 4] {
            let matrix = Matrix::new(lanes);
            let mut setup = Setup::new(folder.clone(), false, true).expect("a host");
            setup.tamper = Some(tamper);
            let failure = matrix.check(&setup, None).expect_err("another answer");
            assert_eq!(failure.wrong, Wrong::Answer(Backend::Optimized.name()));
            let case = &matrix.cases()[failure.case.expect("a function that is wrong")];
            assert_eq!(case.name, format!("fuzz::{operator}_f32_{lanes}"));
        }
    }
    std::fs::remove_dir_all(folder).expect("the folder is there");
}
