# [S] Close mir2llvm-tv intrinsic target-gating, module-header, unreached-aliasing, and provenance soundness bugs

## Goal

Close four verified false-pass soundness bugs inside [`mir2llvm-tv`](/mir2llvm-tv) itself so SMT translation validation fails closed on illegal hardware intrinsics, stripped module contracts, generic-aliased `coverage.toml` suppressions, and pointer-provenance regressions:

1. **Target & CPU-feature gating for hardware intrinsics:** parse `"target-cpu"` and full `"target-features"` in [`mir2llvm-tv/src/llvm.rs`](/mir2llvm-tv/src/llvm.rs) (replacing the brittle `ends_with("bmi2")` parser and migrating [`mir2llvm-tv/src/source.rs:940`](/mir2llvm-tv/src/source.rs#L940)'s `has_bmi2` `move_halves` branch onto the new feature set) and gate every ISA-specific intrinsic in [`mir2llvm-tv/src/target.rs`](/mir2llvm-tv/src/target.rs) (`llvm.x86.bmi.*`, `llvm.x86.pclmulqdq`, `llvm.aarch64.neon.pmull64`, `llvm.x86.sha256*`, `llvm.aarch64.crypto.sha256*`, and exact `llvm.x86.ssse3.pshuf.b.128`) on `(module.target, module.effective_features)`.
2. **Require explicit module headers and `no-builtin-*` attributes:** stop [`mir2llvm-tv/src/llvm.rs`](/mir2llvm-tv/src/llvm.rs) from silently defaulting a missing `target triple` to `Target::X64` (`unwrap_or_default()`), accepting missing `target datalayout` / `attributes #0` / `declare` prototypes, or silently accepting missing `"no-builtin-{malloc,calloc,realloc,free}"` (required for `fallible_allocations`).
3. **Eliminate `coverage.toml` `unreached` key collisions and `[rs]`-only blind spots:** key `unreached` functions by monomorphized symbol/signature instead of generic-stripped `; path` comments (and globals by full symbol name), and allow `[c]` and `[js]` subjects in [`mir2llvm-tv/src/subject.rs`](/mir2llvm-tv/src/subject.rs).
4. **Distinguish pointer provenance from raw integers:** separate pointer-bearing values from plain bitvectors in [`mir2llvm-tv/src/target.rs`](/mir2llvm-tv/src/target.rs) so `ptrtoaddr`, `ptrtoint`, `inttoptr`, and `WithAddr` are not modeled as identical bit-preserving no-ops.

Non-goals: expanding 64-bit target triple coverage or `units.rs` CGU validation (owned by [`mir2llvm-tv-arm64-features-and-units.md`](/quest/m12/mir2llvm-tv-arm64-features-and-units.md)), validating `crossing.rs`/`web.rs` shims (owned by [`mir2llvm-tv-crossing-and-web-shims.md`](/quest/m12/mir2llvm-tv-crossing-and-web-shims.md)), adding `QF_FP` float SMT encoding (explicit non-goal in [`quest/m12/README.md`](/quest/m12/README.md)), or replacing `llvm.rs` with a typed AST (spiked in [`spike-typed-mir2llvm-ir.md`](/quest/m21/spike-typed-mir2llvm-ir.md)).

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan`, PR `#659`):
- ✅ Fix these four `mir2llvm-tv` validator soundness bugs immediately in the existing checker rather than waiting for [`spike-typed-mir2llvm-ir.md`](/quest/m21/spike-typed-mir2llvm-ir.md), because `mir2llvm-tv` is actively expanding onto ARM64 and feature-gated SIMD in `m12` and must not give false `Validated` passes on mis-targeted intrinsics or stripped `no-builtin-*` attributes (rejected: deferring until a typed IR AST replaces `llvm.rs`).
- ✅ Keep 64-bit `fits_float` UF congruence untouched per `m12`'s settled non-goal on `QF_FP`, while adding pointer-provenance distinction in `Reg` where bitvector SMT checks `ptrtoaddr`/`ptrtoint`/`WithAddr` cheaply (rejected: adding `QF_FP` float bit-blasting).

Implementation steps:

1. **Parse full target/feature contracts and gate hardware intrinsics ([`mir2llvm-tv/src/llvm.rs`](/mir2llvm-tv/src/llvm.rs), [`mir2llvm-tv/src/target.rs`](/mir2llvm-tv/src/target.rs)):**
   - Parse `"target-cpu"` and exact comma-separated `+/-<feat>` tokens in `"target-features"` (replacing the brittle `ends_with("bmi2")` parser that misparses `"-notbmi2"`, and updating [`mir2llvm-tv/src/source.rs:940`](/mir2llvm-tv/src/source.rs#L940) to read `bmi2` from the new feature set while preserving its 128-bit `move_halves` branch), deriving the effective feature set for the module's target.
   - Gate every ISA-specific intrinsic in `target.rs:978-1091`:
     - `llvm.x86.bmi.pdep.{32,64}` / `pext.{32,64}` -> x86-64 + `+bmi2`.
     - `llvm.x86.pclmulqdq` -> x86-64 + `+pclmul`.
     - `llvm.x86.sha256{rnds2,msg1,msg2}` -> x86-64 + `+sha`.
     - Exact `llvm.x86.ssse3.pshuf.b.128` (require `full.starts_with("llvm.")` and exact match instead of `name.starts_with(...)`) -> x86-64 + `+ssse3`.
     - `llvm.aarch64.neon.pmull64` -> AArch64 + `+aes` (or `+pmull`).
     - `llvm.aarch64.crypto.sha256{h,h2,su0,su1}` -> AArch64 + `+sha2`.
   - Refuse any intrinsic whose target or required CPU feature is absent in `attributes #0`.

2. **Require explicit LLVM module contracts ([`mir2llvm-tv/src/llvm.rs`](/mir2llvm-tv/src/llvm.rs)):**
   - Remove `unwrap_or_default()` on `target triple` (`llvm.rs:1160`) and require both `target triple` and matching `target datalayout`.
   - Require `attributes #0` to be present and, on native targets, require `"no-builtin-malloc"`, `"no-builtin-calloc"`, `"no-builtin-realloc"`, and `"no-builtin-free"` (removing the silent `.unwrap_or(attributes)` at `llvm.rs:1248-1251`).
   - Require explicit `declare` prototypes with matching parameter/return types for every called external `@mir2llvm_*` or C symbol.

3. **Tighten `coverage.toml` `unreached` keys and pointer provenance ([`mir2llvm-tv/src/module.rs`](/mir2llvm-tv/src/module.rs), [`mir2llvm-tv/src/main.rs`](/mir2llvm-tv/src/main.rs), [`mir2llvm-tv/src/subject.rs`](/mir2llvm-tv/src/subject.rs), [`mir2llvm-tv/coverage.toml`](/mir2llvm-tv/coverage.toml), [`mir2llvm-tv/src/target.rs`](/mir2llvm-tv/src/target.rs)):**
   - Key `unreached` function entries by full monomorphized item/type signature (or exact symbol/count) and unreached globals by full name rather than `split('.').skip(1)` so an allowlist entry cannot hide a newly broken monomorphization.
   - Allow `Subject::of_crate` to load `[c]` and `[js]` export roots as well as `[rs]` exports.
   - Tag pointer-bearing `Reg` values with provenance identity in `target.rs` so `Cast::PtrToAddr` strips provenance without exposing an address for `inttoptr`, `Cast::PtrToInt` marks address exposure, and `WithAddr` preserves the base pointer's provenance rather than fabricating provenance from an integer.

4. **Negative controls & verification (proven vs validated vs tested):**
   - **Proven:** Rattle's 64-bit MIR proofs are unchanged.
   - **Validated / Tested only:** Add fault-injected negative control tests in [`mir2llvm-tv/tests/controls.rs`](/mir2llvm-tv/tests/controls.rs) confirming `mir2llvm-tv` rejects: (a) x86 `pshuf.b`/`bmi2`/`sha256` on baseline x86-64 or AArch64/wasm32, (b) AArch64 `pmull64`/`sha256` on x86-64 or baseline AArch64 without features, (c) stripped `target triple`, `target datalayout`, or `"no-builtin-malloc"`, (d) an extra unreached monomorphization sharing a bare path with an allowlisted entry, and (e) replacing `WithAddr` / `ptrtoaddr` provenance with bare `inttoptr`. Run `just ci` (`nix develop .#tv`).

## Related

- [Validate 64-bit targets, feature-gated SIMD IR, and units.rs splitting in mir2llvm-tv](/quest/m12/mir2llvm-tv-arm64-features-and-units.md) - expands ARM64 and feature-gated vector validation atop these target/feature checks
- [Validate C Binding (crossing.rs) and web (web.rs) export shims in mir2llvm-tv](/quest/m12/mir2llvm-tv-crossing-and-web-shims.md) - sibling `mir2llvm-tv` validation quest
- [Spike pure-Rust typed mir2llvm-ir AST shared with mir2llvm-tv and precompiled runtime.bc](/quest/m21/spike-typed-mir2llvm-ir.md) - future typed IR AST must preserve all module-contract and intrinsic-gating checks

## Hosts

- linux - runs `mir2llvm-tv` (`nix develop .#tv` with Z3 and Bitwuzla) and `just ci`
