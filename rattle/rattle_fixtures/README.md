# Native MIR fixtures

<!-- proven -->
| Claim | How we know |
|---|---|
| The fixture library is memory safe, cannot panic and makes no system calls. Allocation can abort on exhaustion. | **Proven** for 64-bit Rattle MIR with the [panic ban](src/lib.rt), [allocation-only effects](specs/Allows.antt) and [contract check](proofs/Guarantee.antt). |
| Generated Rust behavior on recorded inputs | **Tested** against the [interpreter answers](mir/cases.txt) and [Rust readers](../../generated/rattle_fixtures/tests/differential.rs). |
<!-- /proven -->

Use [package and interface](src/build.rt) to build synthetic inputs from [fixture notation](src/lib.rt) and hand-written MIR. [Paths](src/types.rt) resolves names in source types. These packages carry no proof standing.

The [byte drivers](src/main.rt) expose the [comparison](../rattle_ir/README.md) to the host. Only the tests use the operation prefix and supply a decompression size. The interpreter compares a hash of the variable-length result, and the differential tests compare the full output.
