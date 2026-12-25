//! What kuic's own code and the port cost on the recorded inputs, for `snek rs bench`.

#[path = "../../cases.rs"]
mod cases;

use cases::Case;
use parity_kuic::harness::Script;
use parity_kuic::{BASE, BUFFER};
use swole::bench;

fn all() -> Vec<Case> {
    let of = |name: &'static str, recorded: &'static str, scripts: &'static [Script]| {
        scripts.iter().flat_map(move |it| {
            cases::pair(
                &format!("{name}/{}", it.name),
                cases::of(recorded, it.name),
                it.kuic,
                it.port,
            )
        })
    };
    let base = include_str!("../../../rattle/kuic_base/mir/cases.txt");
    let buffer = include_str!("../../../rattle/kuic_buffer/mir/cases.txt");
    of("kuic_base", base, BASE)
        .chain(of("kuic_buffer", buffer, BUFFER))
        .collect()
}

#[bench(args = all(), setup = Case::ready)]
fn recorded(case: &Case) {
    case.run();
}

fn main() {
    swole::main();
}
