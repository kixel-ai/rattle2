use super::*;
use snek::goals;

fn outcome(crate_name: &str, printed: &str, is_narrow: bool) -> Outcome {
    let report = goals::parse(printed);
    assert!(report.unparsed.is_empty());
    let failure = Failure {
        step: format!("{crate_name}.trial"),
        crate_name: crate_name.to_owned(),
        has_tests: false,
        broken: None,
        report,
        log: ".tmp/snek/log/it.trial.txt".to_owned(),
        text: printed.to_owned(),
    };
    Outcome {
        ok: false,
        runner_warning: None,
        foreign_image_unchecked: false,
        dependencies: Default::default(),
        is_narrow,
        ran: vec!["it.trial".to_owned()],
        reused: 0,
        crates: Vec::new(),
        failures: vec![failure],
        notes: Vec::new(),
        wrote: Vec::new(),
        deleted: Vec::new(),
        differs: Vec::new(),
        outdated: BTreeSet::new(),
    }
}

fn text(crate_name: &str, printed: &str, is_narrow: bool) -> String {
    outcome(crate_name, printed, is_narrow).text(&BTreeMap::new())
}

const CLOSURE: &str = include_str!("../../tests/refused/closure.txt");
const TRACK_PARTS: &str = include_str!("../../tests/refused/track_parts.txt");

#[test]
fn a_goal_has_its_facts_and_how_to_answer_it() {
    let text = text("closure", CLOSURE, true);
    let expected = "  goal loop-i-init, line 3 : ";
    let (before, after) = text.split_once(expected).unwrap();
    assert!(before.contains("\n    known.args : { n : ℕ; }\n"), "{text}");
    // A fact stands once, above the first goal that may use it.
    let (between, _) = after.split_once("  goal overflow_add-i").unwrap();
    assert!(between.contains("known.loop-i-test : { is : loop-i.i < args.n; }"));
    assert!(!between.contains("known.args "));
    // What is no longer known is said, and a fact with another type is there again.
    let (_, last) = text.split_once("  goal loop-i-smaller").unwrap();
    let (last, _) = last.split_once("  goal returns").unwrap();
    assert!(last.contains("-- no longer known: i\n"), "{last}");
    assert!(last.contains("known.loop-i-test : { is : args.n ≤ loop-i.i; }"));
    // Rattle shows how to answer the first, and the others are the same with their names.
    for goal in ["loop-i-init", "overflow_add-i", "returns"] {
        for line in [
            format!("from Rattle.closure.crate.needs use g-{goal}-goal\n"),
            format!("pub g-{goal} {{𝓁}} : g-{goal}-goal {{𝓁}}\n"),
            format!("g-{goal} known = grind_qf\n"),
        ] {
            assert_eq!(text.matches(&line).count(), 1, "{line}{text}");
        }
    }
    // So has what the goals are about.
    assert!(text.contains("\n  given loop-i-measure : g-loop-i-measure → ℕ\n"));
    assert!(text.contains("-- the contract of `f-closure-1-FnOnce-call_once`"));
    assert!(text.contains("\n    abbrev pub g {𝓁} : g-given {𝓁, _}\n"));
    assert!(text.contains(".tmp/snek/log/it.trial.txt"));
}

#[test]
fn goals_show_their_own_source_line_when_available() {
    let printed = "error: `f` has goals that are still open
    --> crates/sample/src/lib.rt:1:1
    goal overflow, line 2 : a + b fits
    goal bounds, line 3 : i < len
    goal past_end, line 4 : unknown
";
    for available in [true, false] {
        let mut result = outcome("sample", printed, false);
        let mut reads = 0;
        let report = &mut result.failures[0].report;
        attach_sources(report, |file| {
            assert_eq!(file, "crates/sample/src/lib.rt");
            reads += 1;
            available.then(|| "first\n    let x = a + b;   \n  values[i]\n".to_owned())
        });
        assert_eq!(reads, 1);
        move_outside(
            report,
            &BTreeMap::from([("sample".into(), "rattle/sample".into())]),
        );
        let text = result.text(&BTreeMap::new());
        let value = serde_json::to_value(&result).unwrap();
        let goals = &value["failures"][0]["problems"][0]["goals"];
        assert_eq!(goals[0]["file"], "rattle/sample/src/lib.rt");
        assert!(goals[2].get("source_line").is_none());
        if available {
            assert!(
                text.contains("  goal overflow, line 2 : a + b fits\n    | let x = a + b;\n"),
                "{text}"
            );
            assert_eq!(text.matches("    | ").count(), 2);
            assert_eq!(goals[0]["source_line"], "let x = a + b;");
            assert_eq!(goals[1]["source_line"], "values[i]");
        } else {
            assert!(!text.contains("    | "));
            assert!(goals[0].get("source_line").is_none());
        }
    }
}

#[test]
fn a_whole_crate_shows_only_its_first_goals_in_full() {
    let (broad, narrow) = (
        text("track_parts", TRACK_PARTS, false),
        text("track_parts", TRACK_PARTS, true),
    );
    let goals = goals::parse(TRACK_PARTS).problems;
    let goals = goals.iter().flat_map(|it| &it.goals);
    // Each goal is named in both.
    let mut count = 0;
    for goal in goals {
        let name = format!("  goal {}", goal.goal);
        assert!(broad.contains(&name) && narrow.contains(&name), "{name}");
        count += 1;
    }
    assert!(count > BROAD.goals);
    assert!(broad.contains("the log has what ") && !narrow.contains("the log has what "));
    let signatures = |text: &str| text.matches("-goal {𝓁}\n").count();
    assert!(signatures(&broad) <= BROAD.goals && signatures(&narrow) > BROAD.goals);
    let facts = |text: &str| -> Vec<usize> {
        let lines = text.lines().filter(|it| it.starts_with("    known."));
        lines.map(|it| it.chars().count()).collect()
    };
    assert!(facts(&broad).len() < facts(&narrow).len());
    assert!(facts(&broad).iter().all(|it| *it < 300));
    assert!(facts(&narrow).iter().any(|it| *it > 300));
    assert!(!broad.contains("known.this-call") && narrow.contains("known.this-call"));
    // It says how to see the others, whose functions are those that the narrow run is about.
    let (_, hint) = broad.split_once("track_parts has goals without").unwrap();
    let counts = hint.lines().skip(1).map_while(|it| it.strip_prefix("  "));
    let counts: Vec<_> = counts.map(|it| it.split_once(": ").unwrap()).collect();
    let total: usize = counts.iter().map(|it| it.1.parse::<usize>().unwrap()).sum();
    assert!(counts.len() > 1);
    assert_eq!(total, count - BROAD.goals);
    let names: Vec<_> = counts.iter().map(|it| it.0).collect();
    let command = format!("just check track_parts --only {}\n", names.join(","));
    assert!(broad.contains(&command), "{broad}");
    assert!(!narrow.contains("just check"));
}

#[test]
fn each_crate_with_hidden_goals_has_a_command_of_its_own() {
    let mut both = outcome("track_parts", TRACK_PARTS, false);
    let closure = CLOSURE.replace("/closure/", "/other/");
    let other = outcome("other", &closure, false).failures.remove(0);
    both.failures.push(other);
    let text = both.text(&BTreeMap::new());
    assert!(text.contains("just check other --only f,g\n"), "{text}");
    assert_eq!(text.matches("just check track_parts --only ").count(), 1);

    // No trial has a function that is a test.
    both.failures[1].has_tests = true;
    let text = both.text(&BTreeMap::new());
    assert!(!text.contains("just check other"), "{text}");
    assert!(
        text.contains("other has goals without their facts above:\n  f: 1\n  g: 5\n"),
        "{text}"
    );
}

#[test]
fn a_fact_by_hand_keeps_only_what_rattle_says_of_it() {
    let text = text(
        "lock_free",
        include_str!("../../tests/refused/by_hand.txt"),
        true,
    );
    let name = "exchange-impl-Exchange-Block-into_inner";
    assert!(text.contains(&format!("pub {name}-from_raw_parts-requires {{𝓁}} : ")));
    assert!(!text.contains(&format!(
        "from Rattle.lock_free.crate.needs use {name}-take-self-goal"
    )));
    assert!(!text.contains(&format!("pub {name}-{name}")), "{text}");
}

#[test]
fn an_answer_for_a_generic_function_takes_its_generics() {
    let mut run = outcome("track_parts", TRACK_PARTS, true);
    let name = "table-impl-Table-T-insert";
    let problems = &mut run.failures[0].report.problems;
    problems.retain(|it| it.function.as_deref() == Some(name));
    let mut second = problems[0].goals[0].clone();
    second.goal = "second".to_owned();
    problems[0].goals.push(second);
    let text = run.text(&BTreeMap::new());
    for line in [
        format!("from Rattle.track_parts.crate.needs use {name}-second-goal\n"),
        format!("pub {name}-second {{𝓁}} : {name}-second-goal {{𝓁}}\n"),
        format!("{name}-second generics known = grind_qf\n"),
    ] {
        assert!(text.contains(&line), "{line}{text}");
    }
}

#[test]
fn an_advice_in_another_form_is_left_as_it_is() {
    let printed = CLOSURE.replace("pub g-loop-i-init {𝓁}", "pub g-loop-i-init {𝓁 𝓂}");
    let text = text("closure", &printed, true);
    assert!(text.contains("pub g-loop-i-init {𝓁 𝓂}"));
    assert!(!text.contains("g-returns-goal"), "{text}");
}

#[test]
fn a_failure_without_an_error_names_its_status_and_command() {
    let command = ["stdlib/rattle", "trial", "it's", ""].map(ToOwned::to_owned);
    assert_eq!(
        ended("it.trial", 17, &command),
        "it.trial exited with status 17, from this command in the sandbox: stdlib/rattle trial 'it'\\''s' ''"
    );
}

#[test]
fn a_rejected_claim_says_why_in_a_run_and_in_the_ledger() {
    let why = LedgerRejection::EmptyNeeds {
        folder: "rattle/it".to_owned(),
    };
    let line = || Line::new("rattle/it".to_owned(), Some(Target::Mir), Err(why.clone()));
    let mut run = outcome("it", "", true);
    run.crates.push(line());
    let none = BTreeMap::new();
    for text in [run.text(&none), ledger(&[line()], &none)] {
        assert!(
            text.contains("REJECTED") && text.contains(&why.to_string()),
            "{text}"
        );
    }
    let json = serde_json::to_value(line()).unwrap();
    assert_eq!(json["rejection"], why.to_string());
}

/// Only a run can make a proven standing, so this has the word that comes after one.
#[test]
fn the_rust_with_stand_ins_has_a_word_of_its_own() {
    let line = |standing| Line::new("rattle/it".to_owned(), Some(Target::Mir), Ok(standing));
    // Nothing is conditional on contracts where nothing is proven.
    for it in [Standing::Unknown, Standing::rejected(), Standing::Unproved] {
        assert_eq!(line(it).with_rust(true).rust, None);
    }
    let mut line = line(Standing::Unproved);
    line.rust = Some(rattle_lower::stand_ins::CONDITIONAL);
    let text = ledger(std::slice::from_ref(&line), &BTreeMap::new());
    let word = "its Rust, which is only tested: conditional (stand-ins.axioms)";
    assert!(text.contains(word), "{text}");
    let json = serde_json::to_value(&line).unwrap();
    assert_eq!(json["rust"], "conditional (stand-ins.axioms)");
}

#[test]
fn a_goal_by_hand_loses_no_facts() {
    let text = text(
        "lock_free",
        include_str!("../../tests/refused/by_hand.txt"),
        true,
    );
    let (_, after) = text.split_once("  goal from_raw_parts-requires").unwrap();
    assert!(!after.contains("no longer known"), "{after}");
}

#[test]
fn a_cut_falls_between_letters() {
    assert_eq!(cut("ℕ → ℕ", Some(2)), "ℕ  …");
    assert_eq!(cut("ℕ → ℕ", Some(5)), "ℕ → ℕ");
    assert_eq!(cut("ℕ → ℕ", None), "ℕ → ℕ");
}

#[test]
fn what_someone_may_have_meant_is_below_a_miss() {
    let mut it = outcome("it", "error: no function's name starts with `f`\n\n", true);
    it.failures[0].report.problems[0]
        .details
        .push("this crate has `g-f`".to_owned());
    // Another crate may lack it too, and have something else.
    let mut other = outcome("it", "error: no function's name starts with `f`\n\n", true);
    other.failures[0].report.problems[0]
        .details
        .push("rattle/other has `h-f`".to_owned());
    it.failures.append(&mut other.failures);
    let text = it.text(&BTreeMap::new());
    assert!(text.contains("  rattle/other has `h-f`\n"));
    assert!(
        text.starts_with("error: no function's name starts with `f`\n  this crate has `g-f`\n")
    );
}
