# [S] Revert NO-GO mir2llvm-ir spike code while keeping the spike report

## Goal

Remove the ~3,000 LOC of partial `mir2llvm-ir` AST, dual-path `mir2llvm-tv::llvm::from_ir` adapter, and `runtime.bc` cache added by [#694](https://github.com/kixel-ai/snek/pull/694) and [#807](https://github.com/kixel-ai/snek/pull/807), matching the zero-dead-code discipline of the Alive2 No-Go ([#737](https://github.com/kixel-ai/snek/pull/737)), while keeping [`docs/mir2llvm-ir-spike.md`](/docs/mir2llvm-ir-spike.md) as the empirical No-Go record.

Non-goals: reopening the `mir2llvm-ir` migration or in-process `libLLVM` evaluation, rewriting `mir2llvm`'s emitter or `mir2llvm-tv`'s text parser, or changing Rattle MIR proofs or LLVM codegen semantics.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h PR audit):
- ✅ Plan a clean revert removing `mir2llvm-ir`, `from_ir`, and the spike's `runtime.bc` cache (keeping only [`docs/mir2llvm-ir-spike.md`](/docs/mir2llvm-ir-spike.md) updated to record the revert) and drop the still-open `spike-typed-mir2llvm-ir.md` quest, because the spike concluded **Full migration: NO-GO** and **In-process `libLLVM`: NO-GO** (parse + runtime compile is <6% of build time; `runtime.bc` saved 0.26s on `llvm-link` with net +0.27s slower `opt`/`llc`), retired zero text-parser lines, and left a 3,000-line dual-path AST covering only two trivial functions (`spike::impl-Rect::width`, `moq_coding::hop::impl-Hop::id`) and one Node callback wrapper (rejected: keeping standalone `AttributeSet`/`runtime.bc` caching; expanding into a full migration epic now; keeping the partial dual path in `main`).

Implementation steps:

1. **Remove the `mir2llvm-ir` crate and workspace wiring:**
   - Delete `mir2llvm-ir/` (`Cargo.toml`, `README.md`, `src/lib.rs`) and remove it from root [`Cargo.toml`](/Cargo.toml), [`Cargo.lock`](/Cargo.lock), [`snek/build/translator.rs`](/snek/build/translator.rs), and [`mir2llvm/Cargo.toml`](/mir2llvm/Cargo.toml) + [`mir2llvm-tv/Cargo.toml`](/mir2llvm-tv/Cargo.toml).
2. **Revert `mir2llvm` and `mir2llvm-tv` additions from `#694` and `#807` cleanly (preserving later fixes from `#768`, `#748`, `#801`, `#803`):**
   - In [`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs), [`mir2llvm/src/node.rs`](/mir2llvm/src/node.rs), [`mir2llvm/src/whole.rs`](/mir2llvm/src/whole.rs), [`mir2llvm/src/whole/test.rs`](/mir2llvm/src/whole/test.rs), [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs), and [`mir2llvm/src/tools.rs`](/mir2llvm/src/tools.rs): restore the single pre-spike emitter, `without_processor`, and runtime linking path without disturbing the post-`#694` typed options (`#768`), auto-managed LLVM bundles (`#748`), or wasm32 `repr.valid` guards (`#801`).
   - In [`mir2llvm-tv/src/llvm.rs`](/mir2llvm-tv/src/llvm.rs): remove `from_ir`, `typed_attributes`, `typed_function`, and `typed_tests`, and delete the spike-only fixtures `mir2llvm-tv/tests/fixtures/moq_wire_hop_id.mir` and `mir2llvm-tv/tests/fixtures/nonzero_field.mir` (preserving `#801` and `#803` JNI/wasm32 validation).
3. **Keep the empirical spike report and sync generated files:**
   - Update [`docs/mir2llvm-ir-spike.md`](/docs/mir2llvm-ir-spike.md) to state that the spike code (`#694`/`#807`) was reverted after the No-Go verdict and cite commit `ae5a4411d` for anyone revisiting it later (mirroring [`quest/m12/README.md`](/quest/m12/README.md#alive2-on-opt-no-go)).
   - Run `just quest-paths` and `just docs` so [`quest.toml`](/quest.toml) and [`README.md`](/README.md) stay in sync.
4. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** Unchanged; no `.rt`, `.antt`, or committed MIR changes.
   - **SMT-validated (`mir2llvm-tv` pre-`opt` LLVM IR):** `just tv --fast` and `just tv-unit` remain green across all covered crates (including `#801` wasm32 `repr.valid` and `#803` JNI boundaries) through the single independent text parser.
   - **Tested only:** `cargo test -p mir2llvm`, `cargo clippy --workspace --all-targets -- -D warnings`, `just quest-paths --check`, `just docs`, and `just ci`.

## Related

- [mir2llvm-ir spike report](/docs/mir2llvm-ir-spike.md) - empirical measurements and No-Go verdict retained after revert
- [Alive2 on opt: No-Go](/quest/m12/README.md#alive2-on-opt-no-go) - precedent for keeping measurements with zero dead code

## Hosts

- linux - runs `mir2llvm-tv`, `mir2llvm`, `just quest-paths`, and `just ci`
