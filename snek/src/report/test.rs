use super::*;
use snek::goals;

fn outcome(printed: &str, is_narrow: bool) -> Outcome {
    let report = goals::parse(printed);
    assert!(report.unparsed.is_empty());
    let failure = Failure {
        step: "it.trial".to_owned(),
        broken: None,
        report,
        log: ".tmp/snek/log/it.trial.txt".to_owned(),
        text: printed.to_owned(),
    };
    Outcome {
        ok: false,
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

fn text(printed: &str, is_narrow: bool) -> String {
    outcome(printed, is_narrow).text(&BTreeMap::new())
}

const CLOSURE: &str = include_str!("../../tests/refused/closure.txt");
const TRACK_PARTS: &str = include_str!("../../tests/refused/track_parts.txt");

#[test]
fn a_goal_has_its_facts_and_how_to_answer_it() {
    let text = text(CLOSURE, true);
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
fn a_whole_crate_shows_only_its_first_goals_in_full() {
    let (broad, narrow) = (text(TRACK_PARTS, false), text(TRACK_PARTS, true));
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
    assert!(
        broad.contains("open goals hidden by BROAD output:"),
        "{broad}"
    );
    assert!(broad.contains("run: just check it --only"), "{broad}");
}

#[test]
fn an_empty_step_failure_names_its_status_and_command() {
    let mut outcome = outcome("", true);
    outcome.failures[0].report.unparsed.push(
        "it.trial exited with status 17; sandbox command: /stdlib/rattle trial --output /proofs/out"
            .to_owned(),
    );
    let text = outcome.text(&BTreeMap::new());
    assert!(text.contains("status 17"), "{text}");
    assert!(
        text.contains("sandbox command: /stdlib/rattle trial"),
        "{text}"
    );
}

#[test]
fn a_goal_by_hand_loses_no_facts() {
    let text = text(include_str!("../../tests/refused/by_hand.txt"), true);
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
    let mut it = outcome("error: no function's name starts with `f`\n\n", true);
    it.failures[0].report.problems[0]
        .details
        .push("this crate has `g-f`".to_owned());
    // Another crate may lack it too, and have something else.
    let mut other = outcome("error: no function's name starts with `f`\n\n", true);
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
