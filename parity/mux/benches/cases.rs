//! What moq-mux's own code and the port cost on the recorded inputs, for `snek rs bench`.

#[path = "../../cases.rs"]
mod cases;

use cases::Case;
use parity_mux::Target;
use swole::bench;

fn all() -> Vec<Case> {
    let recorded = include_str!("../../../rattle/moq_mux_core/moq.txt");
    let pair = |it: Target| {
        let inputs = cases::of_kind(recorded, it.name);
        cases::pair(
            &format!("moq_mux_core/{}", it.name),
            inputs,
            it.real,
            it.port,
        )
    };
    parity_mux::TARGETS.into_iter().flat_map(pair).collect()
}

#[bench(args = all(), setup = Case::ready)]
fn recorded(case: &Case) {
    case.run();
}

fn main() {
    swole::main();
}
