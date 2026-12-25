# [L] Share MIR monomorphization, local-init analysis, and boundary refusal validation in rattle-ir

## Goal

Eliminate three-way duplication of pre-codegen MIR analysis across [`mir2rs`](/mir2rs), [`mir2js`](/mir2js), and [`mir2llvm`](/mir2llvm) by moving monomorphization/deduplication, local initialization & drop-flag analysis, and boundary-safety refusal validation into [`rattle-ir`](/rattle-ir), while keeping target-specific body codegen separate in each backend.

Non-goals: replacing all three backends' statement/expression `body.rs` codegen with one target-independent LIR (LLVM SSA, JS `BigInt` range elision, and Rust SIMD remain backend-specific).

## Plan

Decided 2026-12-25: ✅ share monomorphization, local-init/drop analysis, and unified boundary refusal validation in `rattle-ir`, keeping target-specific body codegen separate in `mir2rs`, `mir2js`, and `mir2llvm` (rejected: building one full shared LIR replacing all three `body.rs` files; deferring unification).

- **Shared passes in [`rattle-ir`](/rattle-ir):**
  - **Monomorphization & deduplication:** extract one deterministic instantiation walk and structural-equality deduplicator (merging functions/types that differ only in names) used by all three backends, refusing infinite generic recursion by name.
  - **Local initialization & liveness analysis:** compute which MIR locals may be read before assignment (requiring zero-init) vs definitely initialized before read, plus drop-flag/storage scope validation, once in `rattle-ir`.
  - **Unified boundary refusal validator:** consolidate shared surface-safety checks (refusing `requires`, linear public types, invalid invariants, escaping callbacks/borrows, unsupported constructs) in [`rattle-ir/src/surface.rs`](/rattle-ir/src/surface.rs) so a refusal bug fixed once protects Rust, TypeScript, and LLVM targets alike; backends only add target-specific refusals (e.g., JS `BigInt`/object limits, LLVM ABI limits).
- **Migration & verification:**
  - Coordinate with open PRs touching `rattle-ir`, `mir2llvm`, and `mir2js` ([`#264`](https://github.com/kixel-ai/rattle2/pull/264), [`#272`](https://github.com/kixel-ai/rattle2/pull/272)) before migrating those backends.
  - Switch `mir2rs`, `mir2llvm`, and `mir2js` onto the shared `rattle-ir` passes and delete the duplicated code in each backend; verify identical interpreter parity, refusal tests (`mir2rs/tests/refuse.rs`), and all planted-mistake suites (`mir2rs`, `mir2js`, `mir2llvm`) still pass.

## Related

- [Show a debugger the lines of what mir2llvm builds](/quest/m13/llvm-platforms.md) - touches `rattle-ir` and `mir2llvm`
- [Compile MoQ's proven cores to TypeScript](/quest/m14/mir2js-collections-and-moq.md) - touches `mir2js`
- [One library of several crates, with snek ffi](/quest/m13/rattle-ir-and-ffi-core.md) - downstream consumer of `rattle-ir`
