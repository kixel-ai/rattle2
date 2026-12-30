//! What a solver writes, and what is said of one that fails. These need both, as `nix develop .#tv` has them.

#![expect(clippy::expect_used, reason = "a test fails by it")]

use super::*;

fn names(count: usize) -> Vec<String> {
    (0..count).map(|it| format!("x{it}")).collect()
}

/// `text` has as many unknowns as this, and none stands for a term.
fn asks(text: &str, unknowns: usize) -> Question {
    let mut terms = Terms::new(64);
    Question {
        text: text.into(),
        unknowns: (0..unknowns).map(|_| terms.variable(8)).collect(),
    }
}

#[test]
fn a_number_that_is_a_list_stays_whole() {
    let text = "sat\n((x0 (_ bv0 64))\n (x1 #x0f) ; x2 is next\n (x2 (- 1))\n (x3 (f (g |a )| \"b (\"\"\") 1)))\n";
    let found = values(text, &names(4)).expect("it has all four");
    assert_eq!(
        found,
        [
            "(_ bv0 64)",
            "#x0f",
            "(- 1)",
            "(f (g |a )| \"b (\" \"\") 1)"
        ]
    );
}

#[test]
fn an_answer_without_a_number_says_so() {
    for (text, part) in [
        ("sat\n((x0 #x0f))\n", "it has no x1"),
        ("unknown\n(error \"no model\")\n", "it said: unknown"),
        ("sat\n((x0 #x0f)", "a list has no end"),
        ("sat\n(x0 #x0f))", "a list ends that has no start"),
        ("sat\n((x0 |a))", "a quoted word has no end"),
        ("", "it said: "),
    ] {
        let why = values(text, &names(2)).expect_err(text);
        assert!(why.contains(part), "{why}");
    }
}

#[test]
fn explicit_jobs_limit_solver_races() {
    for (jobs, races) in [(1, 1), (2, 1), (3, 2), (8, 4)] {
        assert_eq!(pairs(NonZeroUsize::new(jobs)), races);
    }
}

#[test]
fn both_solvers_give_numbers() {
    let it = asks("(declare-const x0 (_ BitVec 8))\n(assert (= x0 #x2a))\n", 1);
    for solver in SOLVERS {
        let found = model(&it, solver, 20).expect("it has a solution");
        assert_eq!(found.len(), 1);
        assert!(
            ["#x2a", "#b00101010"].contains(&found[0].as_str()),
            "{found:?}"
        );
    }
}

/// Bitwuzla says what is wrong only on its stderr.
#[test]
fn a_question_that_no_solver_can_read() {
    let it = asks("(assert (= nobody #b1))\n", 1);
    let why = model(&it, Solver::Bitwuzla, 20).expect_err("it has no such name");
    assert!(why.contains("Bitwuzla wrote to its stderr: "), "{why}");
    assert!(why.contains("nobody"), "{why}");
    let why = model(&it, Solver::Z3, 20).expect_err("it has no such name");
    assert!(why.contains("nobody"), "{why}");
    solve(&[it], 20, None).expect_err("neither answers");
}

/// It isn't a goal that is too hard for them.
#[test]
fn solvers_that_end_early() {
    let why = solve(&[asks("(exit)\n", 0)], 20, None).expect_err("neither answers");
    assert!(why.contains("ended after 0 of 1 answers"), "{why}");
}

#[test]
fn a_message_has_the_start_of_a_long_stderr() {
    let long = "a".repeat(3 * COMPLAINT);
    assert_eq!(complaint(Some(long.as_bytes())).len(), COMPLAINT);
}
