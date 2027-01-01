# Scalar bit and slice loops

<!-- proven -->
| Claim | How we know |
|---|---|
| [`bit_loops`](#scalar-bit-and-slice-loops) terminates and stays in bounds while reading prefix codes and predicting samples | **Proven** by Rattle for the two loops in [64-bit MIR](src/main.rt) |
<!-- /proven -->

These are compiler fixtures. The first carries a prefix length and partial word across byte boundaries. The second reads overlapping triples by index. Both return a checksum so the compiler must keep every output.

**Tested only** — [the translated Rust](../../generated/bit_loops/tests/interpreter.rs) replays Rattle's interpreter answers. [The benchmarks](../../generated/bit_loops/benches/loops.rs) check fixed answers against independent Rust implementations before measurement.
