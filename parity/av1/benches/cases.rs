//! What moq-mux's own code and the port cost on the recorded inputs, for `snek rs bench`.

#[path = "../../cases.rs"]
mod cases;

use cases::Case;
use moq_mux::sequence;
use port::SequenceHeader;
use swole::bench;

fn all() -> Vec<Case> {
    let recorded = include_str!("../../../rattle/av1_sequence/mir/cases.txt");
    let inputs = cases::of(recorded, "header");
    // The port also says how many bits the sizes have, which moq-mux reads apart.
    let original = |unit: &[u8]| (sequence::parse(unit), sequence::size_bits(unit));
    cases::pair(
        "av1_sequence/header",
        inputs,
        original,
        SequenceHeader::parse,
    )
    .into()
}

#[bench(args = all(), setup = Case::ready)]
fn recorded(case: &Case) {
    case.run();
}

fn main() {
    swole::main();
}
