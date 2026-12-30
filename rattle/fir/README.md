# A filter of floats

<!-- proven -->
| Claim | How we know |
|---|---|
| [`fir`](#a-filter-of-floats), a small filter that the translators are tested with, only reads and writes inside its slices, never overflows and ends | **Proven** by Rattle, about its MIR. Its goals hold for a 32-bit `usize` too, but it uses `core`, which is proven only for 64 bits |
| `fir` gives the same samples in Rust and in WebAssembly as in Rattle's interpreter | **Tested**, [in detail](#a-filter-of-floats) |
<!-- /proven -->

[`rattle/fir`](src/main.rt) multiplies each five samples by five weights and a gain, and adds them up. Nothing ships it. It has what the web backend is tested and timed on and few of our crates have: loops over slices of `f32`, in place and into another slice, and structs whose fields and proofs no caller sees. No export makes its `Weights`, so a recording has one that only the crate itself can make.

**Proven**: every index is in bounds, nothing overflows, and both filters end. [The proof](proofs/Invariants.antt) is one bound and one measure per loop. It says nothing about which samples come out.

**Tested**: the samples are the same bits as Rattle's interpreter gives in [the recorded calls](mir/calls.txt), in [generated Rust](../../generated/fir/tests/calls.rs), and in [WebAssembly](../../mir2llvm/tests/web.rs) in Node, Bun and headless Chromium. [Safe Rust](../../generated/fir/tests/safe.rs) can't make a filter that the proof doesn't cover. `just web-bench` times 960 samples in place.
