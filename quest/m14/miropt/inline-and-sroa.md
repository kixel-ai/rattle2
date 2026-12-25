# [L] Prove MIR→MIR small inlining and non-escaping WithStorage SROA

## Goal

Extend `rattle/miropt` with two high-impact verified passes — small/single-caller inlining and non-escaping `WithStorage` scalar replacement (SROA) — proved semantics-preserving under `Refines`, eliminating trivial `core` wrapper calls and private stack frames across `mir2wasm`, `mir2wasmgc`, `mir2js`, and `mir2llvm`.

## Plan

**Verified passes**

- **Small / single-caller inlining:** inline leaf getters (`RefSlice::len`, `Vec::len`, `Option` helpers), `#[inline(always)]` small bodies (within a bounded statement budget so code size does not explode), and single-caller non-recursive functions. Wrap the inlined body in `Block`, rewrite `Return e` to `Assign dest e; Exit depth`, shift inner `Exit` depths, and rename locals disjointly. Prove refinement by structural induction on `Within`'s call step (`op (inr invocation)`).
- **Non-escaping `WithStorage` SROA:** when a `with_storage _s: T { ... }` local is only accessed by `load`/`store`/`variant_at` with field projections on `_s` and never escapes via `address_of`, call argument, or pointer copy, replace the stack allocation with plain local(s). Prove via a `MemoryWithout block_id` simulation relation showing all other live blocks remain identical.
- Run Pass 1–2 (copy/const/construct-extract folding and DCE) after inlining and SROA so inlined `Option`/`Result` construction + match and dead temporary copies collapse immediately.

**Checks and measurements**

- Plant bugs in both passes (wrong `Exit` depth shift on nested blocks, clobbering a caller local on inline, promoting an escaping `WithStorage`, mis-updating a single field of a promoted struct) and confirm Rattle refuses every proof.
- Benchmark `rattle/mir2wasm` (`varint`, `comb`) before and after `miropt` against `mir2rs` wasm32 (`-O3` and `-Oz`) to measure how much of the 1.4–2× speed gap to LLVM closes without changing `lower.rt`'s proof.
- Measure bundle-size, speed, and compile-time deltas on `moq_auth`, `moq_wire`, and `moq_route` for `mir2js` (and `mir2wasmgc` if landed) and `mir2llvm`. Record proof lines, checking time, and measured tables in [`README.md`](/README.md).

## Required

- [Core MIR→MIR passes](/quest/m14/miropt/core-passes.md) - provides the `rattle/miropt` crate, `Refines` harness, and post-inline cleanup passes

## Related

- [Spike mir2wasmgc](/quest/m14/mir2wasmgc-spike.md) - benefits from verified inlining and SROA
- [Retire wasm2lean](/quest/m17/retire-wasm2lean.md) - runs `miropt` before `mir2wasm` on all four WebAssembly leaves

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
