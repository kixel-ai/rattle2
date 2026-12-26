//! What kodecs' own code and the port cost on the recorded inputs, for `snek rs bench`.

#[path = "../../cases.rs"]
mod cases;

use cases::Case;
use parity_kodecs::run::Target;
use parity_kodecs::{h265, rtmp};
use swole::bench;

fn all() -> Vec<Case> {
    let h265 = include_str!("../../../rattle/kodecs_h265/mir/cases.txt");
    let rtmp = include_str!("../../../rattle/kodecs_rtmp_wire/mir/cases.txt");
    let of = |name: &'static str, recorded: &'static str, targets: &'static [Target]| {
        let targets = targets.iter().filter(|it| it.recorded > 0);
        targets.flat_map(move |it| {
            let inputs = cases::of(recorded, it.name);
            cases::pair(&format!("{name}/{}", it.name), inputs, it.real, it.ours)
        })
    };
    let h265 = of("kodecs_h265", h265, h265::TARGETS);
    h265.chain(of("kodecs_rtmp_wire", rtmp, rtmp::TARGETS))
        .collect()
}

#[bench(args = all(), setup = Case::ready)]
fn recorded(case: &Case) {
    case.run();
}

fn main() {
    swole::main();
}
