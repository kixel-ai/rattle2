//! What moq-mux's own code and the port cost on the recorded inputs, for `snek rs bench`.

#[path = "../../cases.rs"]
mod cases;

use cases::Case;
use parity_mux::Target;
use swole::bench;

fn all() -> Vec<Case> {
    let pair = |it: Target| {
        let recorded = match it.folder {
            "moq_mux_core" => include_str!("../../../rattle/moq_mux_core/mir/cases.txt"),
            "moq_mux_fmp4" => include_str!("../../../rattle/moq_mux_fmp4/mir/cases.txt"),
            "moq_jitter" => include_str!("../../../rattle/moq_jitter/mir/cases.txt"),
            other => panic!("no recorded inputs of {other}"),
        };
        let inputs = cases::of(recorded, it.name);
        cases::pair(
            &format!("{}/{}", it.folder, it.name),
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
