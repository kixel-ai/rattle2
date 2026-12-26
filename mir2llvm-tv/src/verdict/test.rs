//! What a goal's answer says, also where no solver has one.

use super::*;
use crate::smt::Solver;

#[test]
fn a_finding_for_each_answer() {
    let it = Obligation {
        place: None,
        why: "the result".into(),
        question: Question {
            text: "(assert true)\n".into(),
            unknowns: Vec::new(),
        },
        names: vec!["_0".into()],
    };
    let of = |answer| finding(&it, 7, &answer).map(|it| (it.kind, it.why));
    assert_eq!(of(Answer::Proved(Solver::Z3)), None);
    assert_eq!(
        of(Answer::Unknown),
        Some((Kind::Timeout, "the result".into()))
    );
    let numbers = Ok(vec!["(_ bv0 64)".into()]);
    assert_eq!(
        of(Answer::Refuted(Solver::Z3, numbers)),
        Some((Kind::Failed, "not the result, if _0 is (_ bv0 64)".into()))
    );
    // It is refuted all the same.
    let none = Err("Z3 gave no numbers".into());
    assert_eq!(
        of(Answer::Refuted(Solver::Z3, none)),
        Some((
            Kind::Failed,
            "not the result, but Z3 gave no numbers".into()
        ))
    );
}
