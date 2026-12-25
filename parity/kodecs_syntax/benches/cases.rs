//! What kodecs' own code and the port cost on the recorded inputs, for `snek rs bench`.

#[path = "../../cases.rs"]
mod cases;

use cases::Case;
use parity_kodecs_syntax::run::Target;
use parity_kodecs_syntax::{h264, opus};
use swole::bench;

fn all() -> Vec<Case> {
    let h264 = include_str!("../../../rattle/kodecs_h264/mir/cases.txt");
    let opus = include_str!("../../../rattle/opus_range/mir/cases.txt");
    let of = |name: &'static str, recorded: &'static str, targets: &'static [Target]| {
        let targets = targets.iter().filter(|it| it.recorded > 0);
        targets.flat_map(move |it| {
            let inputs = cases::of(recorded, it.name);
            cases::pair(&format!("{name}/{}", it.name), inputs, it.real, it.ours)
        })
    };
    let h264 = of("kodecs_h264", h264, h264::TARGETS);
    h264.chain(of("opus_range", opus, opus::TARGETS)).collect()
}

#[bench(args = all(), setup = Case::ready)]
fn recorded(case: &Case) {
    case.run();
}

fn main() {
    swole::main();
}
