//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote.

const CASES: &str = include_str!("../../../rattle/snek_standing/mir/cases.txt");

record::agree! { CASES, snek_standing: replayed }

/// A case that no longer parses answers as the empty one does, and checks nothing.
#[test]
fn every_case_parses() {
    let empty = snek_standing::replayed(&[]).to_string();
    let cases = record::cases(CASES, "replayed");
    assert_eq!(cases.filter(|it| it.answer == empty).count(), 1);
}
