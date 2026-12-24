//! What moq's own code and the port cost on the recorded inputs, for `snek rs bench`.

#[path = "../../cases.rs"]
mod cases;

use cases::Case;
use parity_wire::run::Script;
use parity_wire::scripts::{ROUTES, TRACK};
use swole::bench;

fn all() -> Vec<Case> {
    let of = |name: &'static str, recorded: &'static str, scripts: &'static [Script]| {
        scripts.iter().flat_map(move |&(kind, original, port)| {
            let inputs = cases::of_kind(recorded, kind);
            cases::pair(&format!("{name}/{kind}"), inputs, original, port)
        })
    };
    let route = include_str!("../../../rattle/moq_route/moq.txt");
    let track = include_str!("../../../rattle/moq_track/moq.txt");
    of("moq_route", route, &ROUTES)
        .chain(of("moq_track", track, &TRACK))
        .collect()
}

#[bench(args = all(), setup = Case::ready)]
fn recorded(case: &Case) {
    case.run();
}

fn main() {
    swole::main();
}
