use super::*;
use clap::Parser;

#[derive(Parser)]
struct Cli {
    #[command(flatten)]
    words: Bench,
}

const TOTALS: [u64; 2] = [7, 9];

fn program(other: Option<Other>) -> Program {
    Program {
        folder: "x/a".to_owned(),
        entries: ["a::f", "a::g"].map(str::to_owned).into(),
        cases: [b"f", b"g"].map(|it| Digest::of(it)).into(),
        totals: TOTALS.into(),
        native: Digest::of(b"native"),
        hosted: false,
        other,
    }
}

fn other(is_native: bool, has: [bool; 2]) -> Option<Other> {
    let program = Digest::of(b"other");
    let has = has.into();
    Some(Other {
        program,
        is_native,
        is_base: is_native,
        has,
    })
}

/// What the scripts print for two entries of a native program, and of the other.
fn costs(native: [u64; 2], other: Option<[u64; 2]>, totals: [u64; 2]) -> Vec<Measured> {
    let mut text = String::new();
    for (program, costs) in [Some(native), other].into_iter().flatten().enumerate() {
        let totals = if program == 0 { TOTALS } else { totals };
        for (entry, (cost, total)) in costs.iter().zip(totals).enumerate() {
            writeln!(text, "{program} {entry} 1 {} 100 {total}", cost + 100).unwrap();
        }
    }
    bench::measured(&text).unwrap()
}

fn compared(native: [u64; 2], llvm: [u64; 2]) -> Report {
    let program = program(other(false, [true; 2]));
    let measured = costs(native, Some(llvm), TOTALS);
    report(Unit::Instructions, None, &[program], &[measured]).unwrap()
}

/// A change that speeds up one compiler's build and slows the other's shows in each table as what it is.
#[test]
fn each_table_has_only_its_own_compiler() {
    let (before, after) = (
        compared([100, 100], [100, 100]),
        compared([50, 100], [400, 100]),
    );
    let costs = |it: &Table| it.entries.iter().map(|it| it.cost.cost).collect::<Vec<_>>();
    let llvm = |it: &Report| costs(it.snek_rs_rustc.as_ref().unwrap());
    assert_eq!(
        (costs(&before.rattle_native), llvm(&before)),
        (vec![100; 2], vec![100; 2])
    );
    assert_eq!(
        (costs(&after.rattle_native), llvm(&after)),
        (vec![50, 100], vec![400, 100])
    );
    // The geometric mean of 1/8 and 1.
    let ratio = after.native_to_llvm.unwrap();
    assert!((ratio - 0.125_f64.sqrt()).abs() < 1e-12, "{ratio}");

    let json = serde_json::to_value(&after).unwrap();
    let names: Vec<_> = json
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        names,
        [
            "backend",
            "native_to_llvm",
            "rattle_native",
            "snek_rs_rustc",
            "unit",
        ]
    );
    let entry = serde_json::json!({ "path": "a::f", "cost": 50 });
    assert_eq!(json["rattle_native"]["entries"][0], entry);

    let text = after.text().unwrap();
    let (native, rest) = text.split_once("\n\n`snek rs` → `rustc`").unwrap();
    assert!(native.starts_with("Rattle-native: instructions") && !native.contains("400"));
    let (llvm, ratio) = rest.split_once("\n\n").unwrap();
    assert!(llvm.contains("400") && !llvm.contains(" 50"));
    assert!(ratio.starts_with(
        "Rattle-native / LLVM: 0.35, the geometric mean of 2 entries. Above 1, Rattle-native"
    ));
    assert_eq!(ratio.lines().count(), 1);
}

#[test]
fn mixed_measurements_name_the_backend_of_each_entry() {
    let native = program(None);
    let mut hosted = program(None);
    hosted.hosted = true;
    hosted.entries = vec!["b::f".into(), "b::g".into()];
    let measured = costs([5, 7], None, TOTALS);
    let result = report(
        Unit::Instructions,
        None,
        &[native, hosted],
        &[measured.clone(), measured],
    )
    .unwrap();
    assert_eq!(result.backend, "mixed");
    let text = result.text().unwrap();
    let (native, hosted) = text.split_once("tested (mir2llvm)").unwrap();
    assert!(native.contains("a::f") && !native.contains("b::f"));
    assert!(hosted.contains("b::f") && !hosted.contains("a::f"));
}

#[test]
fn a_compiler_that_changes_an_answer_is_no_faster() {
    let try_with = |other, totals| {
        let program = program(other);
        let measured = costs([5, 5], Some([5, 5]), totals);
        report(Unit::Instructions, None, &[program], &[measured])
    };
    assert!(try_with(other(false, [true; 2]), TOTALS).is_ok());
    let error = try_with(other(false, [true; 2]), [7, 8]).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("LLVM's binary gives other answers for a::g")
    );

    let mut own = program(None);
    own.totals = vec![7, 8];
    let measured = costs([5, 5], None, TOTALS);
    let error = report(Unit::Instructions, None, &[own], &[measured]).unwrap_err();
    assert!(error.to_string().contains("`snek prove --write a`"));
}

#[test]
fn a_commit_may_lack_an_entry_or_answer_otherwise() {
    let of = |has, totals| {
        let program = program(other(true, has));
        let measured = costs([50, 100], Some([100, 100]), totals);
        report(
            Unit::Instructions,
            Some("c".repeat(40)),
            &[program],
            &[measured],
        )
        .unwrap()
    };
    let faster = of([true, false], TOTALS);
    assert!(faster.snek_rs_rustc.is_none() && faster.native_to_llvm.is_none());
    let bases: Vec<_> = faster
        .rattle_native
        .entries
        .iter()
        .map(|it| it.base.map(|it| it.cost))
        .collect();
    assert_eq!(bases, [Some(100), None]);
    let text = faster.text().unwrap();
    assert!(
        text.contains("-50.0%") && text.contains("new") && text.contains("against cccccccccccc\n")
    );
    assert!(text.contains("now / base: 0.500, the geometric mean of 1 entries"));

    let other = of([true, true], [8, 9]);
    let text = other.text().unwrap();
    assert!(text.contains("other answers") && text.contains("same"));
    assert!(text.contains("now / base: 1.000, the geometric mean of 1 entries"));
}

/// Time by the clock is beside the CPU's, and never what a ratio is of.
#[test]
fn a_ratio_is_of_cpu_time() {
    let program = program(other(false, [true; 2]));
    let text = "0 0 1 50 0 7 50 0\n0 1 1 50 0 9 50 0\n1 0 1 100 0 7 25 0\n1 1 1 100 0 9 25 0\n";
    let measured = bench::measured(text).unwrap();
    let report = report(Unit::CpuNanoseconds, None, &[program], &[measured]).unwrap();
    assert!((report.native_to_llvm.unwrap() - 0.5).abs() < 1e-12);
    let text = report.text().unwrap();
    assert!(text.starts_with("Rattle-native: CPU ns") && text.contains("CPU ns  elapsed: ns\n"));
    let json = serde_json::to_value(&report).unwrap();
    assert_eq!(json["unit"], "cpu_nanoseconds");
    let entry = serde_json::json!({ "path": "a::f", "cost": 100, "elapsed": 25 });
    assert_eq!(json["snek_rs_rustc"]["entries"][0], entry);
}

#[test]
fn a_base_and_another_compiler_are_two_questions() {
    let parse = |words: &str| Cli::try_parse_from(words.split(' ')).map(|it| it.words);
    let words = parse("bench a b --base HEAD~1 --wall --json").unwrap();
    assert_eq!(
        (words.crates.len(), words.base.as_deref()),
        (2, Some("HEAD~1"))
    );
    assert!(words.wall && words.json && parse("bench --compare-rs --wall").unwrap().compare_rs);
    assert!(parse("bench --base HEAD --compare-rs").is_err());
}

#[test]
fn work_that_is_done_at_once_keeps_its_order() {
    let all: Vec<u64> = (0..50).collect();
    let done = at_once(
        &all,
        |it| if *it == 9 { bail!("no") } else { Ok(it * 2) },
        drive::JOBS,
    );
    let done: Vec<_> = done.into_iter().map(Result::ok).collect();
    let expected = all.iter().map(|it| (*it != 9).then_some(it * 2));
    assert_eq!(done, expected.collect::<Vec<_>>());
}

#[test]
fn numbers_have_commas() {
    let shown = [0, 999, 1000, 1_234_567].map(grouped);
    assert_eq!(shown, ["0", "999", "1,000", "1,234,567"]);
}
