//! What the scripts that `interpreter.rs` compares with kixel-net and moq-net come to.

const CASES: &str = include_str!("../../../rattle/moq_route/mir/cases.txt");

/// A mesh's trace ends with whether each of its routers stopped restating claims for want of changes, and not of turns,
/// which nothing proves: `Router::is_settled`.
#[test]
fn routers_settle() {
    for case in record::cases(CASES, "mesh_cases") {
        let Some(first) = case.input.first() else {
            continue;
        };
        let routers = usize::from(first % 4 + 1);
        let trace = moq_route::mesh(&case.input);
        let settled = &trace.bytes()[trace.bytes().len() - routers..];
        assert!(settled.iter().all(|it| *it == 1), "{}", case.line);
    }
}
