mod codec;
mod record;
mod scripts;

/// With a number, compares that many random inputs. With `record`, writes `rattle/moq_wire/moq.txt`: inputs, and what the
/// real crates answer, for the tests that can't download them.
fn main() {
    let argument = std::env::args().nth(1);
    if argument.as_deref() == Some("record") {
        return record::print();
    }
    let count: u64 = argument.map_or(100_000, |it| it.parse().expect("a count, or `record`"));
    scripts::fuzz(count);
    scripts::fuzz_announces(count / 8);
    codec::fuzz(count);
}
