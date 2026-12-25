# [L] Shared MIR optimization middle-end and scalar-peer hook in rattle-ir

## Goal

`rattle-ir` provides a shared monomorphized MIR optimization pipeline (structural monomorph deduplication, non-escaping `with_storage` SROA and dead drop-flag folding, tiny-leaf inlining, shared interprocedural range/non-null analysis, and a proven scalar-peer selection hook) consumed by `mir2llvm` and `mir2js`, shrinking monomorphized function counts by 25–50% on generic-heavy crates, eliminating duplicated analyses in `mir2js`, and unlocking proven scalar fallbacks for non-SIMD targets.

Non-goals: migrating `mir2rs` onto the middle-end (kept untouched for stability during [m9/graduate](/quest/m9/graduate/README.md) `crates.io` graduation), or altering the raw MIR fed to `rattle/mir2wasm --covered` (whose soundness proof covers unoptimized parsed MIR).

## Plan

Decided 2026-12-25: ✅ share the MIR optimization middle-end across `mir2llvm` and `mir2js` (including a proven scalar-peer hook in `rattle-ir` for [#239](https://github.com/kixel-ai/rattle2/issues/239)) while keeping `mir2rs` untouched during `crates.io` graduation and bypassing `rattle-ir::opt` on `mir2wasm --covered` (rejected: migrating `mir2rs` onto `rattle-ir::opt` now; dropping scalar fallback for [#239](https://github.com/kixel-ai/rattle2/issues/239)).

- **Monomorphized IR and structural deduplication (`rattle_ir::mono`):**
  - Lift monomorphization and layout-aware structural partition refinement (inspired by `mir2rs/src/fold.rs` and replacing `mir2js/src/fold.rs`, operating cleanly on IR AST rather than text markers) into `rattle-ir` so `mir2llvm` and `mir2js` stop emitting duplicate functions for generic instantiations that differ only in type names (`moq_wire`, `moq_route`, `moq_track`, `rangemap`).
- **Four structured-CFG MIR passes (`rattle_ir::opt`, behind `--no-mir-opt`):**
  1. **Non-escaping `with_storage` SROA + dead drop-flag / copy-const folding:** exploit MIR's structured control flow (`block`/`loop`/`cond`/`switch`) to promote non-escaping `with_storage` slots to SSA-like locals and fold constant boolean drop flags (`cond _flag { call drop(...) }`), cutting LLVM `alloca` churn (`1,904` `with_storage` and `1,881` drops in `moq_wire`) and JS array/object allocations in `mir2js`.
  2. **Tiny-leaf & no-op-drop inlining:** inline `#[inline(always)]` and tiny single-block leaves (`<=8` statements, e.g., `RefSlice::len`, newtype getters, and empty `Drop::drop` glue — `43%` of `moq_wire`'s functions are `<=10` statements).
  3. **Shared interprocedural range, non-null, and dead-arm analysis:** lift [`mir2js/src/bounds.rs`](/mir2js/src/bounds.rs) (1,282 lines), [`range.rs`](/mir2js/src/range.rs), and [`facts.rs`](/mir2js/src/facts.rs) into `rattle-ir`, running *after* SROA and tiny-leaf inlining so ranges sharpen. `mir2js` deletes its local copies and consumes `rattle-ir` ranges for `< 2^53` JS numbers; `mir2llvm` consumes ranges for `!range` metadata, dead-branch pruning, and eliding provably-safe 32-bit overflow traps in [the `wasm32` backend](/quest/m13/llvm-wasm32.md).
  4. **Proven scalar-peer selection hook (verified at proof time, committed in `mir/program.sha256`):** because `mirtext` writes only clause keywords (`clause "ensures"`) to `interface.txt` and MIR has no contracts, translators on `azure-arm`/`mini` cannot re-verify equivalence theorems from fetched MIR alone. Instead, during the x86-64 proof run (`just mir` / `snek prove --write`), check each `[scalar_peers]` entry in `snek.toml` against a proven equivalence lemma in the crate's verdict (`simd_fn(args) == scalar_fn(args)` with identical parameter/result types and no extra `requires`), and emit the verified `(simd_path, scalar_path)` pairs to `mir/peers.txt`, hashing `mir/peers.txt` into `mir/program.sha256` alongside `interface.txt` and `program.mir`. `rattle-ir` verifies `mir/peers.txt` against `mir/program.sha256` and refuses any scalar-peer substitution not recorded there. When targeting a backend without vector registers (`mir2js`, or scalar-only `mir2llvm` targets), `rattle-ir` lowers calls to the verified scalar peer — unlocking `rbsp`/`wire_simd` in `mir2js` and providing the shared mechanism that [the `wasm32` backend](/quest/m13/llvm-wasm32.md) uses for scalar WebAssembly. Prove the equivalence theorem on an in-repo SIMD crate (`wire_simd`, plus `rbsp` if not yet retired to `moq-dev/kodecs`).
- **Proven vs tested & verification:**
  - **Proven** by Rattle (64-bit MIR): the scalar-peer equivalence theorem (`simd_fn == scalar_fn`).
  - **Tested only:** every pass in `rattle_ir::opt` and `snek`'s emission of `mir/peers.txt` run after Rattle's MIR, so they are tested, never proven. Run differential tests comparing `--no-mir-opt` vs optimized output against Rattle's interpreter on all recorded crates in `mir2llvm` and `mir2js` plus Rattle's corpus; plant at least one bug per pass (wrong dedup merge, escaping-storage SROA, wrong drop-flag fold, unsound inline, widened range bound, tampered/unrecorded `mir/peers.txt` entry) and confirm CI catches every one.
  - Measure function-count reduction, `mir2llvm` build time, and `mir2js` bundle size and V8/Bun speed before vs after.

## Related

- [Call a proven loop in place of lanes where a target has no vector registers](https://github.com/kixel-ai/rattle2/issues/239) - shares this proven scalar-peer mechanism (stays open for `mir2rs` while `mir2rs` remains untouched during graduation)
- [Automated translation validation for mir2llvm](/quest/m12/mir2llvm-tv/README.md) - translation validation can also cover MIR-to-MIR optimization steps once live
- [Per-crate CGU splitting, stable symbols, and ThinLTO caching in mir2llvm](/quest/m13/llvm-cgu-thinlto.md) - orthogonal build-time multiplier for `mir2llvm`
- [WebAssembly (wasm32) codec backend in mir2llvm](/quest/m13/llvm-wasm32.md) - consumes shared ranges and scalar-peer selection
- [Compile MoQ's proven cores to TypeScript](/quest/m14/mir2js-collections-and-moq.md) - benefits from smaller, faster `mir2js` output

## Hosts

- linux - proving the scalar-peer equivalence theorem in Rattle requires x86-64 Linux
- x86_64
