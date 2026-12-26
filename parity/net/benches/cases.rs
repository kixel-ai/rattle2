//! What moq's own code and the port cost on the recorded inputs, for `snek rs bench`.

#[path = "../../cases.rs"]
mod cases;

use cases::Case;
use parity_net::run::Script;
use parity_net::scripts::{MODEL, ROUTES, SCRIPTS, TRACK};
use swole::bench;

fn all() -> Vec<Case> {
    let of = |name: &'static str, recorded: &'static str, scripts: &'static [Script]| {
        // Not `clock`, since only kio's wakes who waits for it.
        let same = scripts.iter().filter(|it| it.0 != "clock");
        same.flat_map(move |&(kind, original, port)| {
            let inputs = cases::of(recorded, kind);
            cases::pair(&format!("{name}/{kind}"), inputs, original, port)
        })
    };
    let wire = include_str!("../../../rattle/moq_wire/mir/cases.txt");
    let model = include_str!("../../../rattle/moq_model/mir/cases.txt");
    let route = include_str!("../../../rattle/moq_route/mir/cases.txt");
    let track = include_str!("../../../rattle/moq_track/mir/cases.txt");
    of("moq_wire", wire, &SCRIPTS)
        .chain(of("moq_model", model, &MODEL))
        .chain(of("moq_route", route, &ROUTES))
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
