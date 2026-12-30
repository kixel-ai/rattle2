//! What kodecs' own code and the port cost on the recorded inputs, for `snek rs bench`.

#[path = "../../cases.rs"]
mod cases;

use cases::Case;
use parity_kodecs_syntax::h264;
use swole::bench;

fn all() -> Vec<Case> {
    let recorded = include_str!("../../../rattle/kodecs_h264/mir/cases.txt");
    let targets = h264::TARGETS.iter().filter(|it| it.recorded > 0);
    targets
        .flat_map(|it| {
            let inputs = cases::of(recorded, it.name);
            cases::pair(
                &format!("kodecs_h264/{}", it.name),
                inputs,
                it.real,
                it.ours,
            )
        })
        .collect()
}

#[bench(args = all(), setup = Case::ready)]
fn recorded(case: &Case) {
    case.run();
}

fn main() {
    swole::main();
}
