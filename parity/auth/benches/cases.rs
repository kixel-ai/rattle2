//! What moq-auth's own code and the port cost on the recorded inputs, for `snek rs bench`.

#[path = "../../cases.rs"]
mod cases;

use cases::Case;
use swole::bench;

fn all() -> Vec<Case> {
    let recorded = include_str!("../../../rattle/moq_auth/mir/cases.txt");
    let pair = |(kind, original, port)| {
        cases::pair(
            &format!("moq_auth/{kind}"),
            cases::of(recorded, kind),
            original,
            port,
        )
    };
    parity_auth::TARGETS.into_iter().flat_map(pair).collect()
}

#[bench(args = all(), setup = Case::ready)]
fn recorded(case: &Case) {
    case.run();
}

fn main() {
    swole::main();
}
