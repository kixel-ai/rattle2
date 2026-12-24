# mir2llvm: from Rattle's MIR to LLVM without rustc

## Goal

Find out what we'd gain by writing LLVM's IR ourselves: faster builds, faster code from facts that Rattle proved, and objects for each platform with no Rust in between.

It ships nothing. `mir2rs` stays the backend for native code until the maintainer decides otherwise.

## Plan

- **The hope for builds:** for WebAssembly, Cargo, `rustc` and LLVM took 737 ms on `comb` where [`mir2wasm`](/README.md#straight-to-webassembly) took 2.4 ms, but that optimizes next to nothing. How much of the 737 ms we could save is what the spike measures.
- **The hope for speed is smaller than it looks.** `mir2rs` already passes on that arithmetic can't overflow. [`noalias` on every pointer](/README.md#what-each-lever-is-worth) isn't sound, and even so saved at most 4% on tracks and made some codecs slower.
- **The risk:** a wrong attribute is undefined behavior that no compiler reports. Rattle's proof ends at its MIR, so each attribute needs a written reason why the MIR implies it.
