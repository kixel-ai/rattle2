use super::*;

/// What swole's `--report` has of each benchmark.
fn measures(rows: &[(&str, &[(&str, f64)])]) -> String {
    let head = |all: &[(&str, f64)]| {
        let all = all.iter().map(|(name, value)| {
            (
                (*name).to_owned(),
                serde_json::json!({ "value": value, "unit": "" }),
            )
        });
        serde_json::json!({ "head": all.collect::<serde_json::Map<_, _>>(), "threaded": true })
    };
    let all = rows.iter().map(|(name, it)| ((*name).to_owned(), head(it)));
    serde_json::json!({ "benchmarks": all.collect::<serde_json::Map<_, _>>(), "mode": "sim" })
        .to_string()
}

fn counted(cost: u64) -> Cost {
    Cost {
        cost,
        elapsed: None,
    }
}

fn row(name: &str, cost: Cost, other: Option<Cost>) -> Row {
    Row::new(
        name.into(),
        format!("{name}[port]"),
        cost,
        Other {
            benchmark: format!("{name}[original]"),
            cost: other.unwrap_or(counted(25)),
        },
        None,
        other.is_none(),
    )
    .unwrap()
}

fn report(base: Option<String>, benchmarks: Vec<Row>) -> Report {
    Report {
        unit: Unit::Instructions,
        text_bytes: benchmarks
            .iter()
            .map(|it| {
                (
                    it.name.clone(),
                    Size {
                        head: 1234,
                        base: base.as_ref().map(|_| 1000),
                    },
                )
            })
            .collect(),
        base,
        benchmarks,
        without: vec!["spike".to_owned()],
    }
}

#[test]
fn a_count_is_of_instructions() {
    let text = measures(&[
        (
            "cases.rs::f[a/port]",
            &[("instructions", 12.0), ("instructions/item", 3.0)],
        ),
        ("cases.rs::g", &[("instructions", 7.0)]),
    ]);
    let costs = costs_in(&text, false).unwrap();
    assert_eq!(
        costs,
        Costs::from([
            ("f[a/port]".to_owned(), counted(12)),
            ("g".to_owned(), counted(7))
        ])
    );
    let error = costs_in(&text, true).unwrap_err().to_string();
    assert_eq!(error, "swole gave no `user time` of cases.rs::f[a/port]");
    let twice = measures(&[
        ("a.rs::f", &[("instructions", 1.0)]),
        ("b.rs::f", &[("instructions", 2.0)]),
    ]);
    assert!(
        costs_in(&twice, false)
            .unwrap_err()
            .to_string()
            .contains("two that are called f")
    );
}

/// Four threads that do the same work in a quarter of the time save nothing.
#[test]
fn more_threads_are_no_faster() {
    let of = |user, elapsed| {
        [
            ("user time", user),
            ("system time", 100.0),
            ("time", elapsed),
        ]
    };
    let text = measures(&[
        ("t.rs::one", &of(900.0, 1000.0)),
        ("t.rs::four", &of(1100.0, 300.0)),
    ]);
    let costs = costs_in(&text, true).unwrap();
    let four = Cost {
        cost: 1200,
        elapsed: Some(300),
    };
    assert_eq!(costs["four"], four);
    let mut report = report(None, vec![row("a", four, Some(costs["one"]))]);
    report.unit = Unit::CpuNanoseconds;
    let text = report.text().unwrap();
    assert!(text.contains("CPU ns") && text.contains("+20.0%"));
    assert!(text.contains("elapsed: original  elapsed: port"));
    assert!(text.contains("port / original: 1.20"));
}

#[test]
fn each_crate_has_its_own_mean() {
    let rows = vec![
        row("a", counted(50), Some(counted(100))),
        row("a", counted(200), Some(counted(100))),
        row("b", counted(300), Some(counted(100))),
    ];
    let text = report(None, rows).text().unwrap();
    let (a, b) = text.split_once("\n\nb ").unwrap();
    assert!(a.contains("-50.0%") && a.contains("+100.0%"));
    assert!(a.ends_with("port / original: 1.00, the geometric mean of 2"));
    assert!(b.contains("port / original: 3.00, the geometric mean of 1"));
    assert!(b.ends_with("Nothing to compare with: spike\n"));
}

#[test]
fn a_benchmark_that_the_commit_lacks_is_new() {
    let text = report(Some("c".repeat(40)), vec![row("a", counted(50), None)])
        .text()
        .unwrap();
    assert!(text.contains("cccccccccccc") && text.contains("new") && !text.contains("mean"));
    // Only a clock has this.
    assert!(!text.contains("elapsed"));
}

fn parse(flags: &str) -> Result<Bench, clap::Error> {
    use clap::Parser;
    let args = "snek rs bench"
        .split_whitespace()
        .chain(flags.split_whitespace());
    let crate::Task::Rs {
        task: crate::rs::Task::Bench(it),
    } = crate::Cli::try_parse_from(args)?.command
    else {
        unreachable!()
    };
    Ok(it)
}

#[test]
fn only_instruction_comparisons_can_gate() {
    for flags in [
        "--max-regression 0",
        "--base HEAD --wall --max-regression 0",
        "--base HEAD --max-regression NaN",
        "--base HEAD --max-regression inf",
        "--base HEAD --max-regression -1",
        "--allow-new a",
        "--base HEAD --max-regression 0 --allow-regression a=NaN",
        "--permanent moq_wire",
    ] {
        assert!(parse(flags).is_err(), "{flags}");
    }
    assert!(parse("--base HEAD --wall").is_ok());
}

fn comparison(name: &str, head: u64, base: Option<u64>) -> Row {
    Row::new(
        "bit_loops".into(),
        name.into(),
        counted(head),
        Other {
            benchmark: "rust".into(),
            cost: counted(50),
        },
        base.map(counted),
        true,
    )
    .unwrap()
}

fn gate(rows: Vec<Row>, flags: &str) -> Result<()> {
    let words = parse(&format!("--base HEAD --max-regression 0.5 {flags}")).unwrap();
    report(Some("abcd".into()), rows).gate(&words)
}

#[test]
fn counts_gate_per_benchmark_including_the_boundary() {
    let rows = || {
        vec![
            comparison("fast", 1, Some(200)),
            comparison("slow", 202, Some(200)),
        ]
    };
    gate(vec![comparison("same", 201, Some(200))], "").unwrap();
    let failure = gate(rows(), "").unwrap_err().to_string();
    assert!(failure.contains("slow: base 200, head 202, +1.0000%"));
    assert!(failure.contains("just rs-inspect bit_loops --base abcd"));
    gate(rows(), "--allow-regression slow=1").unwrap();
    let stale = gate(
        vec![comparison("slow", 201, Some(200))],
        "--allow-regression slow=1",
    )
    .unwrap_err();
    assert!(stale.to_string().contains("remove --allow-regression"));
    for flags in [
        "--allow-regression slow=0.9",
        "--allow-regression fast=1",
        "--allow-regression slow=1 --allow-regression slow=2",
        "--allow-new slow",
    ] {
        assert!(gate(rows(), flags).is_err(), "{flags}");
    }
}

#[test]
fn new_benchmarks_require_individual_explicit_admission() {
    let rows = || vec![comparison("a", 10, None), comparison("b", 20, None)];
    let failure = gate(rows(), "").unwrap_err().to_string();
    for name in ["a", "b"] {
        assert!(failure.contains(&format!("{name} missing from abcd")));
    }
    assert!(gate(rows(), "--allow-new a").is_err());
    assert!(gate(rows(), "--allow-new a --allow-regression b=5").is_err());
    gate(rows(), "--allow-new a --allow-new b").unwrap();
}

#[test]
fn show_both_ratios_and_library_size() {
    let report = report(Some("abcd".into()), vec![comparison("loop", 100, Some(80))]);
    let text = report.text().unwrap();
    for part in [
        "port / original",
        "port / base",
        "2.0000",
        "1.2500",
        ".text: 1234 bytes (base 1000 bytes)",
    ] {
        assert!(text.contains(part), "{text}");
    }
    let json = serde_json::to_value(report).unwrap();
    let row = &json["benchmarks"][0];
    assert_eq!(row["port_over_base"], 1.25);
    assert_eq!(row["port_over_original"], 2.0);
    assert_eq!(
        json["text_bytes"]["bit_loops"],
        serde_json::json!({"head":1234,"base":1000})
    );
}

#[test]
fn allowances_select_one_crate_even_when_port_names_repeat() {
    let rows = || {
        let mut new = comparison("shared", 10, None);
        new.name = "wait".into();
        vec![new, comparison("shared", 202, Some(200))]
    };
    let error = gate(rows(), "--allow-new shared").unwrap_err();
    assert!(error.to_string().contains("ambiguous"));
    assert!(gate(rows(), "--allow-new wait::shared").is_err());
    gate(
        rows(),
        "--allow-new wait::shared --allow-regression bit_loops::shared=1",
    )
    .unwrap();
    assert!(
        gate(
            vec![comparison("shared", 10, None)],
            "--allow-new shared --allow-new bit_loops::shared"
        )
        .is_err()
    );
}
