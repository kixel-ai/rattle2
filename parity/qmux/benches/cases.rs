//! What kuic's own code and the port cost on the recorded inputs, for `snek rs bench`.

#[path = "../../cases.rs"]
mod cases;

use cases::Case;
use parity_qmux::SCRIPTS;
use parity_qmux::harness::Script;
use swole::bench;

fn all() -> Vec<Case> {
    let recorded = include_str!("../../../rattle/qmux/moq.txt");
    let pair = |it: &Script| {
        cases::pair(
            &format!("qmux/{}", it.name),
            cases::of_all(recorded),
            it.kuic,
            it.port,
        )
    };
    SCRIPTS.iter().flat_map(pair).collect()
}

#[bench(args = all(), setup = Case::ready)]
fn recorded(case: &Case) {
    case.run();
}

fn main() {
    swole::main();
}
