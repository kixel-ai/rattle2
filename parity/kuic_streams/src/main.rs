//! Compares `rattle/kuic_streams` with the `kuic::connection::streams` that it ports.

#[path = "../../qmux/src/edge.rs"]
mod edge;
#[path = "../../qmux/src/explain.rs"]
mod explain;
#[path = "../../kuic/src/harness.rs"]
mod harness;
#[allow(unused_labels, reason = "Rattle names goals by them")]
#[path = "../../../.tmp/kuic_streams/scripts/pair.rs"]
mod pair;
#[path = "../../../.tmp/kuic_streams/scripts/script.rs"]
mod script;
#[allow(unused_labels, reason = "the same")]
#[path = "../../../.tmp/kuic_streams/scripts/steps.rs"]
mod steps;
#[allow(unused_labels, reason = "the same")]
#[path = "../../../.tmp/kuic_streams/scripts/wire.rs"]
mod wire;

use harness::Script;

/// `explain` with a script's name and an input says how the two differ. Otherwise it does what `harness::run` says.
fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if let [mode, name, input] = &arguments[..]
        && mode == "explain"
    {
        return explain::explain(name, input);
    }
    harness::run(
        &[
            Script {
                name: "pair",
                kuic: kuic::script::pair_cases,
                port: port::pair_cases,
                distinct: 90,
            },
            Script {
                name: "wire",
                kuic: kuic::script::wire_cases,
                port: port::wire_cases,
                distinct: 90,
            },
        ],
        arguments.first().map(String::as_str),
    );
}
