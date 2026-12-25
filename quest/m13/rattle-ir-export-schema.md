# [L] Lift ExportSchema and EffectTable into rattle-ir and sever snek-ffi from mir2rs

## Goal

`rattle-ir` owns one frozen, dense-indexed `LoweredUnit` (`MonoProgram` + `LayoutTable` + `EffectTable` + canonical `ExportSchema`), severing `snek-ffi`'s dependency on `mir2rs`, eliminating `snek-ffi`'s double MIR parse and `mir2rs/src/api.rs`, replacing `snek-ffi/src/leaf.rs` and `rattle/stdlib32/reach.py` regexes with one bottom-up `EffectTable`, and unifying `snek-ffi::ir::Api`, `mir2llvm::Binding`, and `mir2js::describe::Description` onto one boundary schema.

Non-goals: migrating `mir2rs`'s own internal Rust codegen onto `rattle_ir::mono` during `m9/graduate` (tracked separately in [Migrate mir2rs onto rattle-ir's shared middle-end](/quest/m13/mir2rs-on-rattle-ir.md)), replacing target-specific `body.rs` codegen or local analyses (`mir2rs` definite assignment, `mir2js/src/flow.rs`, `mir2llvm/src/once.rs`), merging separate backend Cargo crates into one crate, or adding MIR optimization passes (such as SROA, inlining, or range narrowing).

## Plan

Decided 2026-12-25:
- ✅ Lift `ExportSchema`, `EffectTable`, and frozen arena `MonoProgram` / `LayoutTable` into `rattle-ir` while keeping thin separate backend crates (`mir2rs`, `mir2llvm`, `mir2js`, `snek-ffi`) so Cargo workspace feature unification never drags LLVM/JS/FFI into `generated/*/build.rs` (rejected: merging all backends into one `rattlec` crate; leaving 4 API IRs and `snek-ffi -> mir2rs` coupling intact).
- ✅ Keep `mir2rs` untouched during `m9/graduate` `crates.io` graduation and migrate `mir2rs` onto `rattle-ir::mono` in a dedicated follow-up quest once `m9/graduate` lands (rejected: migrating `mir2rs` mid-graduation; leaving `mir2rs` permanently off the shared middle-end).

- **Frozen `LoweredUnit` & `EffectTable` in [`rattle-ir`](/rattle-ir):**
  - Provide dense-indexed tables (`MonoTypeId`, `MonoFuncId`, `VTableId`, `DispatchId`, `StaticId`, `ExportId`) with closed-world monomorphization, vtable fixpoint resolution (`Purpose`/`Method`/`Dispatch`, `candidates`, `check_types_differ`, `static_environment`, witness constant lookup, and the `listed` table-freeze check from [`3313dc2a`](https://github.com/kixel-ai/rattle2/commit/3313dc2a)), and single classification of special calls (`CallTarget::{Direct, Dispatch, Indirect, Heap(HeapOp), Hook(RuntimeHook), StandIn, ForeignImport}`) so backends never duplicate dispatch machinery or re-run emitters in fixpoint loops.
  - Compute `EffectTable` (`IdVec<MonoFuncId, EffectFlags>`) in one bottom-up SCC pass over `&MonoProgram`: `MAY_BLOCK | MAY_ALLOC | MAY_CALLBACK | USES_SIMD | NEEDS_64BIT | LOOPS_OR_RECURSES`. Expose `EffectFlags::is_leaf()` (replacing [`snek-ffi/src/leaf.rs`](/snek-ffi/src/leaf.rs)) and `NEEDS_64BIT` (replacing [`rattle/stdlib32/reach.py`](/rattle/stdlib32/reach.py)'s regex scan against the pinned 31-function stdlib list).
- **Canonical `ExportSchema` & opt-in safe-boundary checks in [`rattle-ir`](/rattle-ir):**
  - Build `ExportSchema` (`Plain` / `Handle` / `Borrow` / `Slice` / `Callback` referencing `MonoTypeId` directly, supporting both single crates and multi-crate libraries via [`rattle-ir/src/join.rs`](/rattle-ir/src/join.rs) with `module: Option<String>`, `is_sync`, `only_frees`, `is_total`, docs, param names, stand-ins, and C `imports.axioms`) directly from the loaded package and `&MonoProgram` — zero Rust codegen required!
  - Expose safe-caller boundary refusal checks (`requires` and public linear types without `Copy`/`Drop`, plus common unsupported surface shapes) as an explicit opt-in helper called ONLY by safe-surface backends (`mir2js`, and `mir2rs` once migrated in [mir2rs-on-rattle-ir.md](/quest/m13/mir2rs-on-rattle-ir.md)). Keep `mir2llvm` free of `requires` and linear-type refusals so `rattle/c_abi` and [ffi-glue-c.md](/quest/m13/ffi-glue-c.md) keep exporting `pub unsafe fn` with `requires` and C-owned linear structs.
  - Switch [`snek-ffi/src/collect.rs`](/snek-ffi/src/collect.rs) to consume `rattle_ir::ExportSchema` + `EffectTable` directly, removing `mir2rs` from `snek-ffi/Cargo.toml`, deleting `snek-ffi/src/leaf.rs`, stopping the double MIR parse, and deleting [`mir2rs/src/api.rs`](/mir2rs/src/api.rs).
  - Refactor [`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs) + [`crossing.rs`](/mir2llvm/src/crossing.rs) + [`binding.rs`](/mir2llvm/src/binding.rs) and [`mir2js/src/emit.rs`](/mir2js/src/emit.rs) + [`describe.rs`](/mir2js/src/describe.rs) to consume `&LoweredUnit` (`ExportSchema` + `MonoProgram`, with `mir2js` running its pointer-target specialization `(MonoFuncId, TargetProfile)` purely over `&MonoProgram`).
- **Proven vs tested & verification:**
  - **Proven** by Rattle: only the input MIR; everything in `rattle-ir` and downstream emitters is **tested only**.
  - Confirm `cargo tree -p snek-ffi` has zero dependency on `mir2rs`.
  - Run full `just ci` (`mir2llvm`, `mir2js`, `snek-ffi`, `snek-ffi-c`, `snek-ffi-python`, `snek-ffi-planted`, `tools`), verifying byte-identical `api.json` locks and identical interpreter replay across all backends.
  - Plant mistakes in `EffectTable` (dropping `MAY_ALLOC` or `LOOPS_OR_RECURSES` on `is_leaf`, missing a 64-bit constant on `NEEDS_64BIT`) and `ExportSchema` (wrong `is_sync`, wrong discriminant, missing `requires` refusal) and confirm tests catch every one.

## Related

- [Replace text program.mir and interface.txt with typed .rpkg.zst bundles](/quest/m9/graduate/rpkg-artifact-format.md) - feeds typed resolved `TyTree`s cleanly into `ExportSchema` (can land in either order; `rattle-ir` keeps a clean loader boundary)
- [Migrate mir2rs onto rattle-ir's shared middle-end](/quest/m13/mir2rs-on-rattle-ir.md) - completes 4-backend convergence once `m9/graduate` finishes
- [Unify compiler and FFI fault injection onto one FaultScope and runner](/quest/m13/unified-fault-scope.md) - shares `rattle-ir` infrastructure
- [Write the C functions of snek ffi in Rattle](/quest/m13/ffi-glue-c.md) - consumes `ExportSchema` without `mir2rs`

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
