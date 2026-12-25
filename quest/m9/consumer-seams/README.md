# Consumer seams: H.264 SIMD fusion and packaging hardening

## Goal

Close the immediate cross-repo friction blocking `moq-dev/kodecs` graduation and Wave 2 H.264 kernel adoption: add the two fused SIMD operations (`mir2rs`) and dual-plane chroma kernel (`h264_mc_spike`) needed before `moq-dev/kodecs` switches its H.264 motion compensation and CABAC to native Rattle, and harden crates.io `.rs` materialization (checking MIR, `snek.toml`, and—whenever `snek` is installed—translator freshness), translator cache keys, and `.rpkg` diagnostic metadata envelopes so multi-repo upgrades cannot silently build stale Rust or break on additive diagnostics.

Non-goals: duplicating standalone `snek` bundling (owned by [`snek-standalone`](/quest/m9/graduate/snek-standalone.md)), R2 HTTPS storage (owned by [`mir-https-r2`](/quest/m9/graduate/mir-https-r2.md)), `mir2rs-rt` extraction (owned by [`snek-test-caching-and-rt`](/quest/m9/ci-speedup/snek-test-caching-and-rt.md)), refactoring `mir2rs`'s middle-end before [`mir2rs-on-rattle-ir`](/quest/m13/mir2rs-on-rattle-ir.md), retiring the ID-table stand-in design (settled in [`stand-ins-contract-parity`](/quest/m12/stand-ins-contract-parity.md)), extracting speculative shared SIMD proof lemmas before two crates share concrete lemmas (per [`rattle/GUIDE.md`](/rattle/GUIDE.md#what-an-edit-costs)), or migrating `kixel-ai/rind` off Aeneas + Lean (settled in [`m16`](/quest/m16/README.md)).

## Plan

Both child quests are independently landable in parallel with zero cross-child blockers. Shared rules:

- **Proven vs tested:** Rattle proves only the 64-bit MIR (`core`/`alloc`) of `.rt` crates (`rattle/h264_mc_spike`). All `mir2rs` SIMD lowering, `snek` packaging/caching, `rattle-ir` schema decoding, and downstream benchmarks are **tested** only.
- Run `just ci` before pushing; for SIMD performance work, report before/after `just rs-bench` numbers on x86-64 and ARM64 (`just on azure-arm`) plus `wasm32` `simd128`.

## Related

- [Graduate proven crates into owning repositories](/quest/m9/graduate/README.md) - Vertical Slice #1 graduation toolchain
- [Eliminate CI lock convoys, warm-check overhead, and test harness stalls](/quest/m9/ci-speedup/README.md) - extracts `mir2rs-rt` and caches `snek test`
- [Migrate mir2rs onto rattle-ir's shared middle-end and sever snek-ffi from mir2rs](/quest/m13/mir2rs-on-rattle-ir.md) - unlocks post-graduation ABI, per-function SIMD dispatch, and spanned diagnostics quests in `m13`
- [kodecs-h264: port CABAC and motion compensation to native Rattle](https://github.com/moq-dev/kodecs/issues/568) - downstream consumer waiting on fused SIMD ops and dual-plane chroma
