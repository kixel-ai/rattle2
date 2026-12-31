# [S] Close high-risk fuzzing blind spots in mir2llvm-fuzz

## Goal

Close the major coverage blind spots in [`mir2llvm-fuzz`](/mir2llvm-fuzz) discovered during the read-only bug hunt:

1. **Generate missing MIR constructs in Tier 1 (`mir2llvm-fuzz/src/mir.rs`):**
   - Generate narrowing `Cast::Exact` (testing `trunc nuw`/`trunc nsw` and wasm32 exact-cast traps), `Intrinsic::Transmute`, `repr.valid` restricted-type traps, pointer provenance intrinsics (`Addr`, `WithAddr`, `ExposeProvenance`, `WithExposedProvenance`, negative `Offset`, `Distance`), `Fence`, and mutable `StaticPointer`.
   - Remove stale TV exclusions (`mir.rs:765` for `to_whole.strict.ties_away`).
2. **Fuzz hardware CPU-feature / SIMD lowering paths and host-native TV targets ([`mir2llvm-fuzz/src/backend.rs`](/mir2llvm-fuzz/src/backend.rs#L146), [`mir2llvm-fuzz/src/check.rs`](/mir2llvm-fuzz/src/check.rs#L253)):**
   - Exercise feature-gated targets (`x86-64-v3`, `+ssse3`/`+bmi2`/`+pclmul`/`+sha`, `wasm32 +simd128`), host-native ARM64 TV targets (instead of hardcoding `NativeTarget::LinuxX64`), and multi-CGU `Units` under `--validated` when supported by the host.
3. **Expand Tier 2 (`mir2llvm-fuzz/src/rt.rs`, `main.rs`):**
   - Add `i128`/`usize`/`isize`, float edge cases (`NaN`, `±Inf`, `-0.0`, subnormals), and `wasm32` differential checks (`main.rs:124`) where supported.

Non-goals: scheduled nightly deep fuzzing / ThinLTO / mimalloc sweeps (already tracked in [`/quest/m12/scheduled-deep-differential-fuzzing.md`](/quest/m12/scheduled-deep-differential-fuzzing.md)) or the separate `snek-ffi-fuzz` expansion in [`/quest/m12/expand-snek-ffi-fuzz-coverage.md`](/quest/m12/expand-snek-ffi-fuzz-coverage.md).

## Plan

Decided 2026-12-31 (orchestrator, `/quest-plan` read-only bug hunt):
- ✅ Keep `mir2llvm-fuzz` and `snek-ffi-fuzz` as two focused ready `[S]` quests, with concrete C++/Python/Kotlin/Node bug fixes landing separately in [`/quest/m13/fix-ffi-cpp-python-kotlin-node-ts-and-pack-bugs.md`](/quest/m13/fix-ffi-cpp-python-kotlin-node-ts-and-pack-bugs.md).

1. **Extend [`mir2llvm-fuzz/src/mir.rs`](/mir2llvm-fuzz/src/mir.rs):**
   - Add narrowing `Cast::Exact`, `Intrinsic::Transmute`, `repr.valid` types, pointer provenance ops, `Fence`, and mutable `StaticPointer`, and clear stale TV filter flags (`is_modeled_on_wasm` for `to_whole.strict.ties_away`).
2. **Extend Tier 2 & backend/TV matrix ([`mir2llvm-fuzz/src/{rt,main,backend,check}.rs`](/mir2llvm-fuzz/src)):**
   - Include `i128`/`usize`/`isize`, float edge-case seeds (`NaN`, `±Inf`, `-0.0`, subnormals), and `wasm32` differential checks in Tier 2 where supported.
   - Exercise feature-gated targets (`x86-64-v3`, `wasm32 +simd128`, host-native ARM64) and multi-CGU `Units` under `--validated` while keeping `just ci`'s fixed-seed gate fast and deterministic.

## Related

- [`/quest/m12/scheduled-deep-differential-fuzzing.md`](/quest/m12/scheduled-deep-differential-fuzzing.md) - nightly deep fuzzing + ThinLTO/allocator matrix
- [`/quest/m12/harden-mir2llvm-boundary-and-tv-soundness.md`](/quest/m12/harden-mir2llvm-boundary-and-tv-soundness.md) - boundary validation bugs uncovered during audit
- [`/quest/m12/expand-snek-ffi-fuzz-coverage.md`](/quest/m12/expand-snek-ffi-fuzz-coverage.md) - focused FFI fuzzer counterpart
