# [L] SMT translation validation for mir2llvm MIR to LLVM IR

## Goal

Automatically prove via SMT that every supported function emitted by [`mir2llvm`](/mir2llvm) at `-O0` refines its input Rattle MIR (identical return values, identical memory writes, and every emitted `nuw`/`nsw`/`!range`/`!nonnull`/`llvm.assume` justified by MIR's `.strict`/layout semantics), including functions with loops, across real crates in `just ci`.

## Plan

Decided 2026-12-24: ✅ validate `mir2llvm`'s `MIR → -O0 LLVM IR` lowering with an automated SMT bisimulation checker as the lowering half of replacing `wasm2lean` (rejected: manual Lean proofs per leaf; skipping lowering TV).

- **Architecture (standalone `mir2llvm-tv` crate or module under [`mir2llvm/`](/mir2llvm), backed by `z3` / `bitwuzla` in `devShells.tv`):**
  - Parse both the input MIR (via [`rattle-ir`](/rattle-ir)) and the `-O0` LLVM IR text emitted by `mir2llvm` (exact emitter subset — refuse any unrecognized LLVM instruction or MIR construct loudly by name, never emit an under-constrained SMT encoding).
  - **Lockstep loop-header cutpoint bisimulation:** Because `mir2llvm` translates MIR `block`, `loop`, `cond`, `switch`, and `exit` 1-to-1 into LLVM basic blocks before `opt`, cut every loop at its header: introduce fresh symbolic variables for live locals and memory state at the header, verify entry-to-header refinement, header-to-header loop-body refinement (identical back-edge condition and state update), and header-to-exit refinement. This validates **arbitrary loops with zero loop invariants** — covering `moq_auth`'s path-prefix walk, `kuic_packet`'s 0-RTT coalescing loop, `moq_wire`, `kongest`, and SIMD kernels that `wasm2lean` had to exclude.
  - **UB-fact soundness:** Explicitly encode MIR `.strict` preconditions (no wrap, non-zero divisor, in-range shift, valid enum tag/bool/non-null) as assumptions on the MIR side, and verify as SMT proof obligations that every `nuw`, `nsw`, `!range`, `!nonnull`, and `llvm.assume` emitted by `mir2llvm` is logically implied (so a wrong flag on a wrapping op or off-by-one `!range` fails immediately).
  - **Memory & layouts:** Model flat little-endian byte-addressed memory with SMT arrays (`Array BitVec64 BitVec8`), checking identical store addresses, widths, values, and call arguments/order at function call boundaries (treating callees as uninterpreted lockstep transitions with identical ABI marshaling).
- **Coverage & negative controls:**
  - Start with full coverage of `spike`, `varint`, `moq_auth`, `kuic_wire`, `h264_transform`, `wire_simd`, and the supported functions of `moq_wire` and `moq_track` (with an explicit checked coverage report naming any unsupported MIR constructs such as atomics/futexes or foreign calls).
  - Verify the checker rejects synthetic buggy MIR→LLVM IR unit-test pairs (`<=` for `<`, wrong field offset, next element, swapped SIMD lane, `nsw` on wrapping op, `exact` on div, `!range` missing last tag, `noalias` on equal pointers) with concrete SMT counterexamples — without re-adding `Mistake` fault hooks to `mir2llvm`.
- **CI integration & documentation:**
  - Add a path-scoped cached gate `[tests.mir2llvm-tv]` in [`quest.toml`](/quest.toml) (watching `mir2llvm/`, `rattle-ir/`, `flake.*`, and validated crates' `mir/` hashes) running in seconds per crate on `z3`/`bitwuzla`.
  - Document in [`README.md`](/README.md) exact coverage, cutpoint soundness assumptions, and what remains trusted (`mirtext`, `llc`, Z3/Bitwuzla, and the SMT lifter).

## Related

- [Delete wasm2lean and fix README provenance](/quest/m12/delete-wasm2lean.md) - retires unshipped `wasm2lean` proofs
- [Validate mir2llvm opt -O3 passes with Alive2](/quest/m12/mir2llvm-tv/alive2-opt-gate.md) - validates the downstream `-O0 → -O3` optimization half
