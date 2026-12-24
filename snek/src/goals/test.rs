use super::*;
use alloc::format;
use std::println;

/// What Rattle printed of crates with planted bugs.
const REFUSED: [(&str, &str, usize, usize); 10] = [
    (
        "by_hand",
        include_str!("../../tests/refused/by_hand.txt"),
        2,
        4,
    ),
    (
        "kixel_net",
        include_str!("../../tests/refused/kixel_net.txt"),
        2,
        2,
    ),
    (
        "moq_coding",
        include_str!("../../tests/refused/moq_coding.txt"),
        6,
        5,
    ),
    (
        "track_parts",
        include_str!("../../tests/refused/track_parts.txt"),
        11,
        9,
    ),
    ("h264", include_str!("../../tests/refused/h264.txt"), 16, 4),
    (
        "alone1",
        include_str!("../../tests/refused/alone1.txt"),
        2,
        0,
    ),
    ("lost", include_str!("../../tests/refused/lost.txt"), 2, 0),
    (
        "clause",
        include_str!("../../tests/refused/clause.txt"),
        1,
        0,
    ),
    (
        "unanswered",
        include_str!("../../tests/refused/unanswered.txt"),
        1,
        1,
    ),
    (
        "closure",
        include_str!("../../tests/refused/closure.txt"),
        2,
        6,
    ),
];

fn named<'a>(report: &'a Report, function: &str, goal: &str) -> &'a Goal {
    let goals = report.problems.iter().flat_map(|it| &it.goals);
    let mut found = goals.filter(|it| it.function.as_deref() == Some(function) && it.goal == goal);
    found.next().unwrap()
}

fn recorded(name: &str) -> &'static str {
    REFUSED.iter().find(|it| it.0 == name).unwrap().1
}

/// Whether some record has this line, or the part of it that isn't its form.
fn has(report: &Report, line: &str) -> bool {
    let inside = line.trim_start();
    report.unparsed.iter().any(|it| it.contains(inside))
        || report.problems.iter().any(|it| {
            it.text.contains(line)
                && (it.goals.is_empty()
                    || it.details.iter().any(|it| it.contains(inside))
                    || !it
                        .text
                        .split_once('^')
                        .is_some_and(|it| it.1.contains(line))
                    || it.goals.iter().any(|goal| {
                        let at = goal
                            .line
                            .map(|it| format!(", line {it}"))
                            .unwrap_or_default();
                        inside == format!("goal {}{at} : {}", goal.goal, goal.claim)
                            || inside == format!("by hand {} : {}", goal.goal, goal.claim)
                            || goal.hints.iter().any(|it| inside == format!("-- {it}"))
                            || goal
                                .hypotheses
                                .iter()
                                .any(|it| format!("{} : {}", it.name, it.claim).contains(inside))
                    }))
        })
}

fn check_nothing_is_lost(name: &str, text: &str) {
    let report = parse(text);
    // What stopped being known before a goal is only in the text of its problem.
    let removals = text
        .lines()
        .filter_map(|it| it.split_once("-- no longer known: "));
    let removed: Vec<_> = removals.flat_map(|it| it.1.split(", ")).collect();
    let mut in_removed = false;
    for line in text
        .lines()
        .filter(|it| !it.is_empty() && !it.starts_with("found "))
    {
        let inside = line.trim_start();
        let is_way = inside.starts_with(['|', '}']) || line.starts_with("       ");
        if !is_way {
            in_removed = inside
                .split_once(" :")
                .is_some_and(|it| removed.contains(&it.0));
        }
        if !in_removed && !inside.starts_with("-- no longer known: ") {
            assert!(has(&report, line), "{name} lost: {line}");
        }
    }
}

#[test]
fn every_line_of_real_failures_is_read() {
    for (name, text, problems, goals) in REFUSED {
        let report = parse(text);
        println!("{name}");
        assert_eq!(report.unparsed, [""; 0], "{name}");
        assert_eq!(report.problems.len(), problems, "{name}");
        assert_eq!(
            report
                .problems
                .iter()
                .map(|it| it.goals.len())
                .sum::<usize>(),
            goals,
            "{name}"
        );
        let printed = ["\n    goal ", "\n    by hand "].map(|it| text.matches(it).count());
        assert_eq!(printed.iter().sum::<usize>(), goals, "{name}");
        check_nothing_is_lost(name, text);
    }
}

#[test]
fn a_goal_has_its_place_and_what_is_known_there() {
    let report = parse(recorded("kixel_net"));
    let first = named(&report, "path-impl-Path-cut", "loop-at-smaller");
    assert_eq!(first.file.as_deref(), Some("/crates/kixel_net/src/path.rt"));
    assert_eq!(first.line, Some(290));
    assert!(
        first
            .claim
            .starts_with("(path-impl-Path-cut.loop-at-measure {")
    );
    let fact = |goal: &Goal, name: &str| {
        let facts: Vec<_> = goal
            .hypotheses
            .iter()
            .filter(|it| it.name == name)
            .cloned()
            .collect();
        assert!(facts.len() < 2, "{name} is known twice");
        facts.first().map(|it| it.claim.clone())
    };
    // The first time that it was printed, it said the opposite.
    assert_eq!(
        fact(first, "if-n-eq0").as_deref(),
        Some("{ is : ¬ (args.n ≡ 0); }")
    );
    assert_eq!(
        fact(first, "if-byte-eq92").as_deref(),
        Some("{ is : element-bytes.value ≡ 92; }")
    );
    assert_eq!(fact(first, "index"), None);
    // All ways of a join belong to it.
    let join = fact(first, "after-if-byte-eq47").unwrap();
    assert!(
        join.starts_with("{ left : ℕ; branch :\n| inl way\n") && join.ends_with("\n}"),
        "{join}"
    );

    let second = named(&report, "path-impl-Path-cut", "loop-at-preserved-2");
    assert_eq!(
        fact(second, "if-byte-eq92").as_deref(),
        Some("{ is : ¬ (element-bytes.value ≡ 92); }")
    );
    assert!(fact(second, "at").is_some() && fact(first, "at").is_none());
}

#[test]
fn a_hint_belongs_to_its_goal() {
    let report = parse(recorded("closure"));
    let goal = named(&report, "f", "map-requires-overflow_add-result");
    assert_eq!(goal.hints.len(), 3);
    assert!(goal.hints[0].starts_with("change the statement"));
    // The contract of its closure is no fact of `f`.
    assert_eq!(goal.hypotheses.len(), 3);
    assert_eq!(goal.hypotheses[1].claim, "{ o : option-Option-Value ℕ; }");
}

#[test]
fn an_error_in_a_proof_has_its_place_and_message() {
    let report = parse(recorded("alone1"));
    let place = report.problems[1].place.clone().unwrap();
    assert_eq!(
        (place.file.as_str(), place.line, place.column),
        ("/crates/track_parts/proofs/Ledgers.antt", 353, 94)
    );
    assert!(
        report.problems[1].details[0]
            .trim_start()
            .starts_with("expected type `More")
    );
    assert_eq!(report.problems[1].function, None);
}

#[test]
fn what_has_no_known_form_is_shown_as_it_is() {
    let text = recorded("unanswered");
    for (from, to, shown) in [
        (
            "goal overflow_add-result, line 1 :",
            "goal overflow_add-result, row 1 :",
            "row 1",
        ),
        (
            "goal overflow_add-result, line 1 :",
            "goal overflow_add-result, line one :",
            "line one",
        ),
        (
            "goal overflow_add-result, line 1 :",
            "aim overflow_add-result, line 1 :",
            "aim overflow",
        ),
        ("      args : {", "      args {", "args {"),
        ("lib.rt:1:1", "lib.rt:1", "lib.rt:1"),
        ("found 1 error", "found 2 errors", "found 2 errors"),
        (
            "error: `f`",
            "thread 'main' panicked\nerror: `f`",
            "panicked",
        ),
        ("found 1 error", "Killed", "a function has goals"),
        (
            "    goal overflow_add-result, line 1 : (args.x + 1) < (2 ^ 8)\n",
            "",
            "none is above",
        ),
    ] {
        let broken = text.replacen(from, to, 1);
        assert_ne!(broken, text);
        let report = parse(&broken);
        if shown != "a function has goals" {
            assert!(
                report.unparsed.iter().any(|it| it.contains(shown)),
                "{to}: {:?}",
                report.unparsed
            );
        }
        if !to.is_empty() {
            check_nothing_is_lost(to, &broken);
        }
    }
    assert_eq!(parse("found 0 errors\nBus error\n").unparsed, ["Bus error"]);
    assert_eq!(parse(""), Report::default());
}

#[test]
fn no_garbled_line_is_lost() {
    let mut state = 1_u64;
    let mut random = |below: usize| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (state >> 33) as usize % below
    };
    for (name, text, ..) in REFUSED {
        // Without removals, each fact has to be in a record.
        let kept = text
            .lines()
            .filter(|it| !it.contains("-- no longer known: "));
        let lines: Vec<_> = kept.collect();
        for _ in 0..(100_000 / text.len()).clamp(2, 40) {
            let mut lines: Vec<String> = lines.iter().map(|it| (*it).to_owned()).collect();
            for _ in 0..1 + random(3) {
                let at = random(lines.len());
                lines[at] = match random(4) {
                    0 => format!("what is {}", lines[at]),
                    1 => lines[at].trim_start().to_owned(),
                    2 => format!("    {}", lines[at]),
                    _ => lines[random(lines.len())].clone(),
                };
            }
            check_nothing_is_lost(name, &lines.join("\n"));
        }
    }
}

#[test]
fn nothing_below_an_odd_place_is_lost() {
    let broken = recorded("unanswered").replacen("lib.rt:1:1", "lib.rt", 1);
    assert!(
        parse(&broken)
            .unparsed
            .iter()
            .any(|it| it.contains("goal overflow_add-result"))
    );
}

#[test]
fn a_failed_test_is_read_whole() {
    let report = of_tests("f: failed\n0 passed, 1 failed\n");
    assert!(report.unparsed.is_empty());
    assert_eq!(
        report.problems[0].details,
        ["f: failed", "0 passed, 1 failed"]
    );
}

#[test]
fn it_says_how_many_errors_rattle_left_out() {
    let mut text = String::new();
    for _ in 0..100 {
        text.push_str("error: no\n\n");
    }
    text.push_str("found 130 errors\n");
    let report = parse(&text);
    assert_eq!((report.omitted, report.unparsed.len()), (30, 0));
}

#[test]
fn facts_that_no_goal_follows_are_shown() {
    let text = recorded("kixel_net");
    let (before, last) = text.rsplit_once("    goal ").unwrap();
    let broken = std::format!("{before}{}", last.split_once('\n').unwrap().1);
    let report = parse(&broken);
    assert!(
        report
            .unparsed
            .iter()
            .any(|it| it.starts_with("      if-byte-eq92 : ")),
        "{:?}",
        report.unparsed
    );

    let broken = recorded("closure").replacen("    given ", "    given nothing of ", 1);
    assert_ne!(broken, recorded("closure"));
    assert!(
        parse(&broken)
            .unparsed
            .iter()
            .any(|it| it.starts_with("    given nothing of "))
    );
}

/// A goal of `f` below what it may use.
const OPEN: &str = "error: `f` has goals that its tactic doesn't prove
 --> /crates/a/src/lib.rt:1:1
  |
1 | fn f() {}
  | ^
      x : { is : 1 ≡ 1; }
    goal first, line 1 : 1 < 2
      -- a hint
";

#[test]
fn a_goal_that_cant_be_read_is_never_a_detail() {
    // In the contract of a closure, only goals that we misread could be.
    let contract = "    -- the contract of f.closure:\n";
    let text = OPEN.replace("    goal ", &format!("{contract}    goal "));
    let report = parse(&text);
    assert_eq!(
        report.unparsed,
        [
            "      x : { is : 1 ≡ 1; }",
            "    goal first, line 1 : 1 < 2",
            "a function has goals, and none is above"
        ]
    );
    assert_eq!(report.problems[0].details.len(), 2);

    // And below an error that says nothing of goals.
    let text = OPEN.replace("has goals that its tactic doesn't prove", "is new to us");
    assert_eq!(parse(&text).unparsed, ["    goal first, line 1 : 1 < 2"]);
    let text = "error: no\n    by hand block : 1 < 2\n    goal of all this\n";
    let report = parse(text);
    assert_eq!(report.unparsed, ["    by hand block : 1 < 2"]);
    assert_eq!(report.problems[0].details, ["goal of all this"]);
}

#[test]
fn a_block_by_hand_has_no_facts_of_the_goal_above_it() {
    let report = parse(&format!("{OPEN}    by hand block : 1 < 2\n"));
    assert!(report.unparsed.is_empty(), "{:?}", report.unparsed);
    let goals = &report.problems[0].goals;
    assert_eq!((goals.len(), goals[0].hypotheses.len()), (2, 1));
    assert!(goals[1].hypotheses.is_empty());

    let report = parse(recorded("by_hand"));
    let goals = &report.problems[1].goals;
    let facts: Vec<_> = goals.iter().map(|it| it.hypotheses.len()).collect();
    assert_eq!(facts, [4, 6, 0, 0]);

    // So a fact that only one of those follows was of a goal that isn't there.
    let report = parse(&OPEN.replace("    goal first, line 1", "    by hand first"));
    assert_eq!(report.unparsed, ["      x : { is : 1 ≡ 1; }"]);
}

#[test]
fn what_belongs_to_a_line_that_cant_be_read_goes_nowhere_else() {
    let more = "    goal second, line two : 2 < 3\n      -- its hint\n";
    let report = parse(&format!("{OPEN}{more}"));
    assert_eq!(report.unparsed, ["    goal second, line two : 2 < 3"]);
    assert_eq!(report.problems[0].goals[0].hints, ["a hint"]);
    assert_eq!(report.problems[0].details, ["  -- its hint"]);

    let ways = "      | inl way\n";
    let more = format!("      y {{ }}\n{ways}    goal ");
    let report = parse(&OPEN.replace("    goal ", &more));
    assert_eq!(report.unparsed, ["      y { }", "      | inl way"]);
    assert_eq!(
        report.problems[0].goals[0].hypotheses[0].claim,
        "{ is : 1 ≡ 1; }"
    );
}

#[test]
fn a_fact_that_is_gone_is_gone_wherever_it_was_printed() {
    let twice = "      x : { is : 1 ≡ 1; }\n      x : { is : 2 ≡ 2; }\n      y : ℕ\n";
    let gone = "      -- no longer known: w, x\n    goal ";
    let text = OPEN.replace(
        "      x : { is : 1 ≡ 1; }\n    goal ",
        &format!("{twice}{gone}"),
    );
    let report = parse(&text);
    assert!(report.unparsed.is_empty(), "{:?}", report.unparsed);
    let names: Vec<_> = report.problems[0].goals[0]
        .hypotheses
        .iter()
        .map(|it| it.name.as_str())
        .collect();
    assert_eq!(names, ["y"]);
}

#[test]
fn what_cant_be_read_is_whole_and_in_order() {
    let text = format!("one\r\n{OPEN}      y : ℕ\n  two\n\nfound +1 errors\n");
    assert_eq!(
        parse(&text).unparsed,
        ["one\r", "      y : ℕ", "  two", "found +1 errors"]
    );
}

#[test]
fn a_wrong_count_leaves_nothing_out() {
    let mut text = "error: no\n\n".repeat(100);
    text.push_str("found 130 errors\nfound 0 errors\n");
    let report = parse(&text);
    assert_eq!(report.omitted, 30);
    assert_eq!(report.unparsed, ["found 0 errors"]);
    let report = parse("error: no\n\nfound 130 errors\n");
    assert_eq!((report.omitted, report.unparsed.len()), (0, 1));
    let report = parse(&format!(
        "{}found 101 errors\n",
        "error: no\n\n".repeat(101)
    ));
    assert_eq!((report.omitted, report.unparsed.len()), (0, 1));
}
