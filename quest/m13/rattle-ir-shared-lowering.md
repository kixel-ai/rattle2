# [M] Extract shared dyn-dispatch and safe-boundary helpers into rattle-ir

## Goal

Remove the verified code duplication between [`mir2rs/src/emit.rs`](/mir2rs/src/emit.rs) and [`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs) by lifting `dyn` vtable dispatch resolution and static-environment setup into [`rattle-ir`](/rattle-ir), and share safe-boundary refusal checks between [`mir2rs`](/mir2rs) and [`mir2js`](/mir2js) without refusing `requires` or linear public types in [`mir2llvm`](/mir2llvm).

Non-goals: replacing backend-specific `body.rs` codegen, `mir2rs/src/fold.rs` (Rust text folding/AVX2/line maps), or the three distinct local analyses (`mir2rs` definite assignment, `mir2js/src/flow.rs` reaching definitions, `mir2llvm/src/once.rs` single-assignment).

## Plan

Decided 2026-12-25: ✅ extract only genuinely duplicated pre-codegen machinery into `rattle-ir`, keeping target-specific body codegen and local analyses separate across `mir2rs`, `mir2js`, and `mir2llvm` (rejected: building one full shared LIR replacing all three `body.rs` files; deferring unification).

- **Shared `dyn` dispatch & static setup (`mir2rs/src/emit.rs`, `mir2llvm/src/emit.rs` → [`rattle-ir`](/rattle-ir)):**
  - Move the copy-pasted vtable/dispatch types (`Purpose`, `Method`, `Dispatch`) and resolution logic (`candidates`, `check_types_differ`, `static_environment`, witness constant lookup, and the table-freeze check `listed` that fixed [`3313dc2a`](https://github.com/kixel-ai/rattle2/commit/3313dc2a) in `mir2llvm`) into a shared module in `rattle-ir` so both `mir2rs` and `mir2llvm` use one implementation.
- **Opt-in safe-boundary refusal helper (`mir2rs/src/boundary.rs`, `mir2js/src/module.rs` → [`rattle-ir/src/surface.rs`](/rattle-ir/src/surface.rs)):**
  - Share the safe-caller refusal checks (`requires` and public linear types without `Copy`/`Drop`, plus common unsupported surface shapes) as an explicit helper called ONLY by safe-surface backends (`mir2rs` and `mir2js`).
  - Keep `mir2llvm` free of `requires` and linear-type refusals, because `rattle/c_abi/src/lib.rt` and [`quest/m13/ffi-glue-c.md`](/quest/m13/ffi-glue-c.md) intentionally export `pub unsafe fn` with `requires` and C-owned linear structs.
- **Migration & verification:**
  - Coordinate with open PRs touching `rattle-ir`, `mir2llvm`, and `mir2js` ([`#264`](https://github.com/kixel-ai/rattle2/pull/264), [`#272`](https://github.com/kixel-ai/rattle2/pull/272)) before migrating those backends.
  - Delete the duplicated copies in `mir2rs` and `mir2llvm` and verify `just ci`, `mir2rs/tests/refuse.rs`, `just c c_abi_models`, and all planted-mistake suites (`mir2rs`, `mir2js`, `mir2llvm`) pass.

## Related

- [Shared range analysis and verified scalar-peer selection in rattle-ir](/quest/m13/rattle-ir-ranges-and-peers.md) - orthogonal `rattle-ir` range/peer analysis for `mir2llvm` and `mir2js`
- [Show a debugger the lines of what mir2llvm builds](/quest/m13/llvm-platforms.md) - touches `rattle-ir` and `mir2llvm`
- [Compile MoQ's proven cores to TypeScript](/quest/m14/mir2js-collections-and-moq.md) - touches `mir2js`
- [Write the C functions of snek ffi in Rattle](/quest/m13/ffi-glue-c.md) - relies on `mir2llvm` allowing `requires` and linear C-owned types
