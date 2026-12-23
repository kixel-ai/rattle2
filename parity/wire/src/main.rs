mod codec;
mod scripts;

// moq-net's ledger names the clock by this path.
use kio::clock;

mod api;
mod ledger;

// The same files that the port runs.
#[path = "../../../rattle/moq_wire/src/script.rt"]
mod script;
#[path = "../../../rattle/moq_wire/src/clock.rt"]
mod script_clock;
#[path = "../../../rattle/moq_wire/src/ledger.rt"]
mod script_ledger;
#[path = "../../../rattle/moq_wire/src/paths.rt"]
mod script_paths;
#[path = "../../../rattle/moq_wire/src/times.rt"]
mod script_times;

fn main() {
    let count: u64 = std::env::args()
        .nth(1)
        .map_or(100_000, |it| it.parse().expect("a count"));
    scripts::fuzz(count);
    scripts::fuzz_announces(count / 8);
    codec::fuzz(count);
}
