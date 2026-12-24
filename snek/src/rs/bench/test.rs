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
    let benchmark = format!("{name}[port]");
    Row {
        name: name.to_owned(),
        cost,
        other: other.map(|cost| Other {
            benchmark: format!("{name}[original]"),
            cost,
        }),
        benchmark,
    }
}

fn report(base: Option<String>, benchmarks: Vec<Row>) -> Report {
    Report {
        unit: Unit::Instructions,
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
