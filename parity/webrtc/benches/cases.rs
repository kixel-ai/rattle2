//! What moq-webrtc's own code and the port cost on the recorded inputs, for `snek rs bench`.

#[path = "../../cases.rs"]
mod cases;

use cases::Case;
use parity_webrtc::Target;
use swole::bench;

fn all() -> Vec<Case> {
    let recorded = include_str!("../../../rattle/moq_webrtc/mir/cases.txt");
    let pair = |it: Target| {
        let inputs = cases::of(recorded, it.name);
        cases::pair(&format!("moq_webrtc/{}", it.name), inputs, it.real, it.port)
    };
    parity_webrtc::TARGETS.into_iter().flat_map(pair).collect()
}

#[bench(args = all(), setup = Case::ready)]
fn recorded(case: &Case) {
    case.run();
}

fn main() {
    swole::main();
}
