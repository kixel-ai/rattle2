# JSON in native Rattle

<!-- proven -->
| Claim | How we know |
|---|---|
| The `snek_json` library is memory safe, cannot panic and makes no system calls. Allocation can abort on exhaustion. | **Proven** by Rattle for 64-bit MIR with [the crate-wide panic ban](src/lib.rt) and [the effect limit](specs/Allows.antt). [The regression proof](proofs/Guarantee.antt) locks the allowance list and the parse entry point’s panic ban. |
| RFC 8259 behavior, decimal round trips, Unicode decoding, error locations and deep nesting | **Tested** against [serde_json and independent cases](../../generated/snek_json/tests/differential.rs) in the generated Rust |
<!-- /proven -->

[Reader](src/read.rt) borrows a byte slice and returns one event at a time. Read through `Ok(None)` to check the entire document. Offsets are zero-based bytes and one-based lines and byte columns. Unescaped text borrows the input. Escaped strings own their decoded UTF-8. Integers use signed or unsigned 64-bit values when possible. Negative zero, decimal fractions, exponents and larger integers use binary64. Nonfinite results and unpaired surrogates are errors.

[Value](src/codec.rt) keeps the same events in a flat vector. A second vector locates the end of each subtree. `member` returns the last matching key's value index and iteration preserves all occurrences. Typed decoders that reject duplicate or unknown fields must check keys while iterating the object. No tree walk or drop depends on the native stack depth.

[Writer](src/write.rt) checks the same grammar when given events by a caller. Drain chunks with `take` and require `finish` to succeed before committing the output. Reader and writer have separate, explicit byte and nesting limits. A reader bounds its input and a writer bounds all bytes across drains. The nesting limit counts open containers, so zero still permits scalars.

The [test program](src/main.rt) exports only byte drivers to Rust. The [recorded cases](mir/cases.txt) compare the translated code with Rattle's interpreter. Neither comparison proves format conformance. No Rust consumer switches parsers here.

## Compiler package benchmark

Generate the pinned compiler package and run [the Swole benchmark](../../generated/snek_json/benches/compiler.rs) on x86-64 Linux.

```sh
nix develop --command quest gate just packages .tmp/compiler-packages
SNEK_COMPILER_JSON="$PWD/.tmp/compiler-packages/rattle.hosted.json" nix develop .#bench --command quest gate swole bench -- -p snek_json --bench compiler
```

Both readers decode a complete in-memory document without building a DOM. Setup checks that the event counts match. This measures the optimized Rust translation and serde_json with float_roundtrip, including object keys and both delimiters of every container.

One Swole run on a shared Intel Core Ultra 7 270K Plus running x86-64 Linux took **527.3 ms** with the generated Rust reader and **262.4 ms** with `serde_json`. The input was the 167,163,357-byte `rattle.hosted.json` (SHA-256 `c1e73d2642b2192421aeb97717d4860b11ed186e67105ebe9580306598277a0f`). These are measured times for this package and host.
