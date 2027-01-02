# Native MIR and package reader

<!-- proven -->
| Claim | How we know |
|---|---|
| The native `rattle_ir` library is memory safe, cannot panic and makes no system calls. | **Proven** for 64-bit Rattle MIR by the [crate-wide panic ban](src/lib.rt) and [allocation-only effect limit](specs/Allows.antt). [Guarantee](proofs/Guarantee.antt) pins the effect limit and the parser's panic contract. |
| Agreement with the Rust reader on committed packages and MIR fixtures | **Tested** by the [differential suite](../../generated/rattle_fixtures/tests/differential.rs) using the [same structural observer](../rattle_fixtures/src/snapshot.rt) on each implementation. |
<!-- /proven -->

The caller supplies the [hash record and every sibling](src/proof.rt), the compressed bytes and an output buffer. `proof::committed` checks the entire sibling set. `proof::unpack` decompresses into the buffer and verifies the digest over the JSON. A digest identifies bytes. It grants no proof standing. [Package::read](src/pkg.rt) reads schema 4 and returns syntax and a public interface only. The Rust reader remains in use for production loads.

Use `pkg::program` for bare program output and `pkg::hosted` for compiler packages with forwarding shims. Each consumes a single wire item at a time. `pkg::text` retains the wire form to render all MIR or selected functions with the types they name. [parse::parse](src/parse.rt) reads hand-written MIR. Unsupported constructs inside a function body stay as a refusal on that function. A caller reaching it must propagate the refusal.

As with the Rust IR, use trusted compiler artifacts and fixtures. Allocation can abort on exhaustion, and recursive syntax and types require stack space. The proof covers neither resource availability nor the semantic equivalence of the readers.

## Checking agreement

Run `cargo test --release -p rattle_fixtures -- --nocapture` in the development shell with the committed packages in the local MIR store. A missing package fails the test. The comparisons cover AST structure, interface records, printable MIR, public surfaces, numeric and translated equality, written signatures and shared-reference unwind safety. Layout uses all three [ABI classes](src/layout.rt). Wide covers x86-64, ARM64 and s390x, Narrow4 covers i686 and Narrow8 covers wasm32 and ARM. The comparison tests sizes, alignment, offsets and tags. It does not execute code on those target machines or compare byte encodings.

## Compiler package benchmark

The [benchmark](../../generated/rattle_fixtures/benches/compiler.rs) times parsing and dropping the same in-memory hosted package with both readers. Setup checks that the function counts agree and are nonzero.

```sh
nix develop --command quest gate just packages .tmp/compiler-packages
SNEK_COMPILER_JSON="$PWD/.tmp/compiler-packages/rattle.hosted.json" nix develop .#bench --command quest gate swole bench -- -p rattle_fixtures --bench compiler
```

On a shared ARM Neoverse-V3 Linux host, Swole measured **1.123 s** for the optimized Rust translation of the Rattle reader and **1.407 s** for Rust `rattle-ir`. The pinned `rattle.hosted.json` was 167,163,357 bytes with SHA-256 `c1e73d2642b2192421aeb97717d4860b11ed186e67105ebe9580306598277a0f`. The [historical 1.21 s result](../../quest/m19/README.md#plan) measured a bare program. Use the paired hosted measurements for a direct comparison.
