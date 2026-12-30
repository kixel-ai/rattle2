//! Validate real split output and corrupt one unit at a time.
use mir2llvm::{Facts, NativeOptions, NativeTarget, Request, UnprovedProgram};
use mir2llvm_tv::{
    llvm, subject,
    verdict::{Kind, settle},
};
use rattle_ir::parse::parse;

fn units(mir: &str, exports: &[&str]) -> Vec<String> {
    let program = parse(mir).unwrap();
    let exports: Vec<_> = exports.iter().map(|s| s.to_string()).collect();
    let modules = mir2llvm::translate_units(
        UnprovedProgram::new(&program).assume_proven_for_testing(),
        &Request {
            exports: &exports,
            ..Request::default()
        },
        &NativeOptions {
            facts: Facts::ALL,
            ..NativeOptions::new(NativeTarget::LinuxX64)
        },
        4.try_into().unwrap(),
    )
    .unwrap();
    let texts: Vec<_> = modules.into_iter().map(|it| it.text).collect();
    let reports = subject::walk_units(&program, &texts, &exports).unwrap();
    let (all, _) = settle(&[reports], 20, None).unwrap();
    assert!(
        all[0].iter().all(|it| it.kind == Kind::Validated),
        "{all:?}"
    );
    texts
}

fn rejects(texts: &[String], from: &str, to: &str, why: &str) {
    let mut wrong = texts.to_vec();
    let text = wrong
        .iter_mut()
        .find(|it| it.contains(from))
        .unwrap_or_else(|| panic!("missing {from}"));
    *text = text.replacen(from, to, 1);
    let error = llvm::parse_units(&wrong).expect_err("must reject");
    assert!(error.contains(why), "{error}");
}

#[test]
fn functions_tables_and_statics_have_one_home_and_identical_copies() {
    let mir = include_str!("../../mir2llvm/tests/small.mir");
    let exports = [
        "small::exclusive",
        "small::saturated",
        "small::steps",
        "small::through",
    ];
    let texts = units(mir, &exports);
    rejects(
        &texts,
        "define hidden fastcc",
        "define internal fastcc",
        "hidden linkage",
    );
    rejects(
        &texts,
        "define available_externally hidden fastcc",
        "define hidden fastcc",
        "duplicate strong",
    );
    rejects(
        &texts,
        " = external hidden global [4 x i8]",
        " = external hidden global [8 x i8]",
        "global declaration",
    );
    let table = texts
        .iter()
        .flat_map(|s| s.lines())
        .find(|l| l.contains("available_externally hidden constant"))
        .unwrap();
    rejects(
        &texts,
        table,
        &table.replace("i64 ", "i32 "),
        "copy of table.",
    );
    // Without the program's own names, another program in the same image could have the same ones.
    rejects(
        &texts,
        "define internal fastcc i32 @p",
        "define internal fastcc i32 @q",
        "isn't in the program's namespace",
    );
    let other: Vec<_> = texts
        .iter()
        .enumerate()
        .map(|(at, it)| match at {
            1 => it.replace("@p", "@p0"),
            _ => it.clone(),
        })
        .collect();
    assert_ne!(other, texts);
    let error = llvm::parse_units(&other).expect_err("a unit of another program");
    assert!(
        error.contains("isn't in the program's namespace"),
        "{error}"
    );
    let copy = texts
        .iter()
        .flat_map(|s| s.split("\n}\n"))
        .find(|f| f.contains("define available_externally hidden") && f.contains("ret i32 5"))
        .unwrap();
    rejects(
        &texts,
        copy,
        &copy.replace("ret i32 5", "ret i32 6"),
        "copy of",
    );
    // A consistent mistranslation passes the linkage checks. The MIR walk must catch it.
    let wrong: Vec<_> = texts
        .iter()
        .map(|s| s.replace("ret i32 5", "ret i32 6"))
        .collect();
    let exports = exports.map(String::from);
    let reports = subject::walk_units(&parse(mir).unwrap(), &wrong, &exports).unwrap();
    let (all, _) = settle(&[reports], 20, None).unwrap();
    assert!(
        all[0]
            .iter()
            .any(|v| v.kind == Kind::Failed && v.path == "small::five"),
        "{all:?}"
    );
}

#[test]
fn cross_unit_prototype_matches_the_definition() {
    // Two large exports ensure at least one lives outside the unit with their C wrappers.
    let long = "_0 = add.wrapping u32 _0, 1:u32 ".repeat(65);
    let mir = format!(
        "fn t::a(_0: u32) -> u32 {{ {long} return _0 }}
                       fn t::b(_0: u32) -> u32 {{ {long} return _0 }}"
    );
    let texts = units(&mir, &["t::a", "t::b"]);
    let decl = texts[0]
        .lines()
        .find(|l| l.starts_with("declare hidden fastcc"))
        .unwrap();
    rejects(
        &texts,
        decl,
        &decl.replace("(i32)", "(i64)"),
        "mismatched cross-unit",
    );
    rejects(&texts, decl, &decl.replace("fastcc ", ""), "fastcc");
    rejects(&texts, decl, "", "missing declaration");
    let name = decl.split_once('@').unwrap().1.split_once('(').unwrap().0;
    let body = texts
        .iter()
        .find_map(|text| {
            let start = text.find(&format!("define hidden fastcc i32 @{name}("))?;
            Some(text[start..].split_once("\n}\n").unwrap().0)
        })
        .unwrap();
    rejects(
        &texts,
        &format!("{body}\n}}\n"),
        "",
        "missing strong definition",
    );
}
