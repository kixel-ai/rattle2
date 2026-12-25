//! What moq's own code and the port cost on the recorded inputs, for `snek rs bench`.

#[path = "../../cases.rs"]
mod cases;

use cases::Case;
use parity_msf::TARGETS;
use swole::bench;

fn all() -> Vec<Case> {
    let recorded = include_str!("../../../rattle/moq_msf/mir/cases.txt");
    let pair = |(name, real, port, _): (&str, _, _, _)| {
        cases::pair(
            &format!("moq_msf/{name}"),
            cases::of(recorded, name),
            real,
            port,
        )
    };
    TARGETS.into_iter().flat_map(pair).collect()
}

#[bench(args = all(), setup = Case::ready)]
fn recorded(case: &Case) {
    case.run();
}

fn main() {
    swole::main();
}
