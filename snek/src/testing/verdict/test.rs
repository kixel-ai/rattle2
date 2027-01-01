use super::*;

fn names(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|it| (*it).to_owned()).collect()
}

#[test]
fn only_tests_that_passed_count() {
    let output = "running 3 tests\ntest a ... ok\n\ntest result: ok. 3 passed; 0 failed\n\
                  test result: ok. 14 passed; 0 failed\ntest result: FAILED. 7 passed; 1 failed\n\
                  said test result: ok. 9 passed\n";
    assert_eq!(passed_in(output), 17);
    assert_eq!(
        passed_in("test result: ok. 0 passed; 0 failed; 5 ignored"),
        0
    );
}

#[test]
fn a_crate_passes_only_with_a_test_that_ran() {
    let counts = [("a", 3), ("none", 0), ("bad", 2)];
    let ended = Ended {
        counts: counts.map(|it| (it.0.to_owned(), it.1)).into(),
        failed: names(&["bad"]),
    };
    let all = names(&["a", "none", "bad", "gone"]);
    let (passed, problems) = judge(&all, &ended, false);
    assert_eq!(passed, ["a"]);
    assert_eq!(
        problems,
        ["gone has no test that ran", "none has no test that ran"]
    );
    // A build runs none.
    let (passed, problems) = judge(&names(&["a", "gone"]), &Ended::default(), true);
    assert_eq!((passed.len(), problems.len()), (2, 0));
}

const REPORT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<testsuites name="nextest-run" tests="7" failures="1" errors="0" uuid="x" timestamp="y" time="1">
    <testsuite name="a" tests="2" skipped="1" errors="0" failures="0">
        <testcase name="t &lt;testsuite " classname="a" time="1"/>
    </testsuite>
    <testsuite name="a::interpreter" tests="3" skipped="0" errors="0" failures="0"/>
    <testsuite name="b::interpreter" tests="2" skipped="0" errors="0" failures="1">
        <testcase name="t"><failure message="x">left == right</failure></testcase>
    </testsuite>
</testsuites>"#;

#[test]
fn a_report_has_to_agree_with_nextest() {
    let all = names(&["a", "b"]);
    let ended = of_report(REPORT, 100, &all).unwrap();
    let counts: Vec<_> = ended
        .counts
        .iter()
        .map(|it| (it.0.as_str(), *it.1))
        .collect();
    assert_eq!(counts, [("a", 4), ("b", 1)]);
    assert_eq!(ended.failed, names(&["b"]));

    let good = REPORT.replace("failures=\"1\"", "failures=\"0\"");
    assert!(of_report(&good, 0, &all).unwrap().failed.is_empty());
    for (report, status, all) in [
        (REPORT, 0, &all),
        (&good, 100, &all),
        (REPORT, 100, &names(&["b"])),
        (&REPORT.replace("skipped", "ignored"), 100, &all),
        (&REPORT.replace("tests=\"3\"", "tests=\"many\""), 100, &all),
        (&REPORT.replace("left", "<![CDATA[left]]>"), 100, &all),
    ] {
        assert!(of_report(report, status, all).is_err(), "{status} {report}");
    }
}

#[test]
fn rustdoc_tests_what_is_fenced_or_indented() {
    for text in [
        "/// ```",
        "fn f() {}\n    //! ```rust",
        "///     let a = 1;",
        "///\tlet a = 1;",
        "///   ~~~",
        "/// ```no_run",
        "/// ```compile_fail,E0594",
        "/// ```text,should_panic",
        "/// ```{.wide}",
        // What comes after another language, with an end that only ends its own.
        "/// ```text\n/// a\n/// ```\n/// ```\n/// b();\n/// ```",
        "/// ~~~sh\n/// ```\n/// ~~~\n/// ```\n/// b();",
        // A comment ends its fences.
        "/// ```text\nfn f() {}\n/// ```\n/// b();\n/// ```",
        "//! ```text\n/// ```\n/// b();",
    ] {
        assert!(has_example(text), "{text}");
    }
    for text in [
        "// ```",
        "/// A `word`.",
        "///    three more",
        "let a = \"``` \";",
        "/// ```text\n///     a -> b\n/// ```\n/// more",
        "/// ````text\n/// ```\n/// a\n/// ````",
        "/// ~~~plain\n/// ```\n/// ~~~",
        "//! ```sh\n//! ls\n//! ```\n\n/// ```toml\n/// a = 1\n/// ```",
        "/// ```json\n/// {}\n/// ```",
        "/// ```ignore\n/// a();\n/// ```",
        "/// ```rust,ignore\n/// a();\n/// ```",
        "/// ```a``` is code.",
        "/// é",
    ] {
        assert!(!has_example(text), "{text}");
    }
}

#[test]
fn a_full_disk_is_no_answer() {
    assert!(is_out_of_room(
        "error: No space left on device (os error 28)"
    ));
    assert!(is_out_of_room(
        "process didn't exit successfully (signal: 9, SIGKILL: kill)"
    ));
    assert!(!is_out_of_room("assertion `left == right` failed"));
}

#[test]
fn only_its_own_refusal_counts() {
    let output = "error: rattle/spike: Rattle proved `spike` only for x86_64-linux, which is 64-bit little-endian\n";
    assert!(is_refusal("spike", output));
    assert!(!is_refusal("slab", output));
    assert!(!is_refusal("spike", "error: linking failed"));
    let atomic = "mir2rs requires 64-bit atomics to have the alignment of u64";
    let floats = "mir2rs requires SSE2 on 32-bit x86 to avoid x87 double rounding";
    assert!(is_refusal("boundary", atomic));
    assert!(!is_refusal("boundary", floats));
    assert!(is_refusal("mir2rs_portability", floats));
    assert!(!is_refusal("mir2rs_portability", atomic));
    let wasm = "mir2rs refuses wasm32 +simd128 on this rustc (https://github.com/kixel-ai/snek/issues/887)";
    assert!(is_refusal("wire_simd", wasm));
    assert!(!is_refusal("wire_simd", floats));
    assert!(!is_refusal("boundary", wasm));
}

#[test]
fn one_model_is_left_out_on_one_host() {
    assert!(is_skipped("asan", "fanout", "wakes", true));
    assert_eq!(
        is_skipped("asan", "fanout", "wakes", false),
        cfg!(all(target_os = "macos", target_arch = "aarch64"))
    );
    assert!(!is_skipped("asan", "fanout", "model", true));
    assert!(!is_skipped("asan", "lock_free", "swaps", true));
    assert_eq!(
        is_skipped("asan", "lock_free", "swaps", false),
        cfg!(all(target_os = "macos", target_arch = "aarch64"))
    );
}
