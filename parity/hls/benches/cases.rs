//! What moq-hls's own code and the port cost on the recorded inputs, for `snek rs bench`.

#[path = "../../cases.rs"]
mod cases;

use cases::Case;
use parity_hls::Target;
use swole::bench;

fn all() -> Vec<Case> {
    let recorded = include_str!("../../../rattle/hls_export/mir/cases.txt");
    let pair = |it: Target| {
        let inputs = cases::of(recorded, it.name);
        cases::pair(&format!("hls_export/{}", it.name), inputs, it.real, it.port)
    };
    parity_hls::TARGETS.into_iter().flat_map(pair).collect()
}

#[bench(args = all(), setup = Case::ready)]
fn recorded(case: &Case) {
    case.run();
}

fn main() {
    swole::main();
}
