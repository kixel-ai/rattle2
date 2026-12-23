# Wild Rattle moonshot spikes (32-bit stdlib proofs, real SIMD SATD, Track Engine perf battle, proven MIR->WASM, Lean proof of compiled WASM)

## Goal

Run five high-upside empirical spikes exploiting Rattle's deepest capabilities: proving Rattle's own `core`/`alloc` for 32-bit (`wasm32`/`armv7`), which [failed](/rattle/stdlib32), real target SIMD lowering in `mir2rs` benchmarked on H.264 SATD and SIMD wire kernels, pushing the track engine and the wire codecs past hand-written `moq-net`, which [they are](/README.md#what-each-lever-is-worth), [the finished spike](/README.md#straight-to-webassembly) of a proven `MIR -> WASM` compiler written in native Rattle, and proving one compiled varint reader in Lean from its `.wasm` bytes.

## Plan

- Keep each spike self-contained, measurable, and honest about what is proven vs tested, producing concrete benchmark numbers, proof times, and clear adoption/next-step verdicts.
- Run the spikes independently in parallel with no cross-dependencies among them.
