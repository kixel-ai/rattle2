# [M] Consume proved kixel-ai/rattle MIR optimization metadata in mir2llvm

## Goal

Wire `kixel-ai/rattle`'s additive proved `noalias`/`inbounds` metadata and opt-in pre-scalarized MIR (`promote`/`split`) through [`rattle/mirtext`](/rattle/mirtext), [`rattle-ir`](/rattle-ir), [`mir2llvm`](/mir2llvm), and [`mir2llvm-tv`](/mir2llvm-tv) — on 64-bit targets only, with explicit SMT translation-validation rules and safe conservative fallback when metadata is omitted — enabling by default only levers that pass `mir2llvm-tv` and show measured wins on `x86-64` and `aarch64` without regressing `wasm32`.

Non-goals: emitting heuristic or unproven `noalias`/`inbounds` without `kixel-ai/rattle` proof metadata, emitting 64-bit proved `noalias`/`inbounds` on `wasm32` (Rattle's proofs cover 64-bit only, matching [`mir2llvm/tests/web/translate.rs`](/mir2llvm/tests/web/translate.rs#L98)), adding `allockind`/`alloc-family` to allocator declarations (breaks `fallible_allocations`), duplicating scalarization already done for 1–2-leaf locals, or enabling any optimization by default without TV coverage and measured cross-target wins.

## Plan

Decided 2026-12-28 (maintainer):
- ✅ Wait on `kixel-ai/rattle`'s `quest/m2/mir-export-opt-metadata.md` and `snek.toml` compiler pin bump rather than emitting heuristic/unproved `noalias` or `inbounds` in `mir2llvm` (rejected: inferring `noalias` from `&mut` signatures, which Rattle's borrow model allows ending before function return per [`docs/mir2llvm.md`](/docs/mir2llvm.md#what-llvm-is-told) lines 225–226).
- ✅ Require explicit `mir2llvm-tv` translation-validation rules and safe fallback when metadata is absent, keeping each lever enabled by default only if pinned cross-target benchmarks (`x86-64`, `aarch64`, `wasm32`) show real wins without regressions (rejected: enabling metadata flags unconditionally or without TV coverage).
- ✅ Keep `allockind`/`alloc-family` omitted from [`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs#L154-L183) (soundness with `fallible_allocations`), and keep proven MIR claims strictly distinct from translation-validated (`mir2llvm-tv`) and tested LLVM codegen/performance claims.

Verified baseline on HEAD (avoid redoing existing lowering):
- 1–2-scalar locals **already** stay in SSA registers or typed scalar allocas: [`mir2llvm/src/form.rs`](/mir2llvm/src/form.rs#L28) (`MOST_LEAVES = 2`) and [`mir2llvm/src/form.rs`](/mir2llvm/src/form.rs#L102-L156) keep 1–2-leaf types in leaves, [`mir2llvm/src/once.rs`](/mir2llvm/src/once.rs#L16-L27) keeps single-assignment locals in SSA registers, and [`mir2llvm/src/body.rs`](/mir2llvm/src/body.rs#L365-L378) allocates typed scalar allocas for multi-assignment 1–2-leaf locals. Only `>2`-leaf aggregates and multi-variant enums use `[N x i8]` allocas ([`mir2llvm/src/body.rs`](/mir2llvm/src/body.rs#L306-L311)).
- GEPs currently omit `inbounds` in [`mir2llvm/src/value.rs`](/mir2llvm/src/value.rs#L27-L35) (`value::at`), [`mir2llvm/src/body.rs`](/mir2llvm/src/body.rs#L1429-L1444) (`step`), and [`mir2llvm/src/intrinsic.rs`](/mir2llvm/src/intrinsic.rs#L165-L184) (`Intrinsic::Offset`, `Intrinsic::WithAddr`).
- [`mir2llvm-tv/src/lockstep.rs`](/mir2llvm-tv/src/lockstep.rs#L737) (loops), [`mir2llvm-tv/src/lockstep.rs`](/mir2llvm-tv/src/lockstep.rs#L1261) (bulk copy/compare), [`mir2llvm-tv/src/lockstep.rs`](/mir2llvm-tv/src/lockstep.rs#L1477) (calls), and [`mir2llvm-tv/src/lockstep.rs`](/mir2llvm-tv/src/lockstep.rs#L1718) (atomics/wait/wake) currently refuse `noalias` parameters.
- Prior experiments in [`docs/mir2llvm.md`](/docs/mir2llvm.md#what-it-builds) (lines 195–217) showed all existing facts alone gave `-1.4%` instructions / `-1.3%` cycles on x86-64 `moq_track`, and adding an untrue `noalias` moved that to `-1.5%` / `-1.9%` — a **marginal** gain of only `-0.1%` instructions and `-0.6%` cycles on x86-64 `moq_track`, and a marginal regression of `+0.1%` instructions / `+0.6%` cycles on ARM64 Linux `moq_track` (from `-0.3%` / `-0.2%` to `-0.2%` / `+0.4%`). Therefore, benchmark experimental `inbounds` and pre-scalarized MIR baselines before investing in default-enabling any lever whose marginal payoff is negligible.

Steps once `Waiting` clears (if `[rattle].commit` in [`snek.toml`](/snek.toml) does not yet contain [`kixel-ai/rattle#54`](https://github.com/kixel-ai/rattle/pull/54)'s merge commit: if [`kixel-ai/rattle#56`](https://github.com/kixel-ai/rattle/pull/56) is already an ancestor of `#54`'s merge commit and [`/quest/m21/lower-relaxed-atomics-and-fences.md`](/quest/m21/lower-relaxed-atomics-and-fences.md) has not yet landed, land `lower-relaxed-atomics-and-fences.md` first; otherwise bump `[rattle]` in [`snek.toml`](/snek.toml) to `#54`'s merge commit and rebuild/upload per-arch `stdlib` bundles in this PR):

1. **Additive schema & parser ([`rattle/mirtext`](/rattle/mirtext) + [`rattle-ir`](/rattle-ir)):**
   - Extend `mirtext` and `rattle-ir` additively to carry the proved whole-call `noalias` parameter flags, proved `inbounds` pointer-offset provenance, and optional pre-scalarized MIR (`promote`/`split`) produced by `kixel-ai/rattle`.
   - Default conservatively when metadata is absent (no `noalias`, non-`inbounds` GEPs, existing lowering) so older `.rpkg` bundles and functions without proved metadata continue to translate safely; refuse malformed or unsupported metadata versions loudly.

2. **LLVM lowering ([`mir2llvm`](/mir2llvm)):**
   - Emit whole-call `noalias` parameter attributes only on 64-bit targets where MIR metadata proves whole-call non-aliasing, controlled by an independent `mir2llvm::Facts` switch.
   - Emit `getelementptr inbounds` in [`mir2llvm/src/value.rs`](/mir2llvm/src/value.rs#L27-L35), [`mir2llvm/src/body.rs`](/mir2llvm/src/body.rs#L1429-L1444), and [`mir2llvm/src/intrinsic.rs`](/mir2llvm/src/intrinsic.rs#L165-L184) only on 64-bit targets where MIR metadata proves in-bounds provenance. Keep `noalias` and `inbounds` strictly **off** for `wasm32` (since Rattle's proofs are 64-bit only, preserving [`mir2llvm/tests/web/translate.rs`](/mir2llvm/tests/web/translate.rs#L98)).
   - Support opt-in pre-scalarized MIR (`promote`/`split`) targeting the `>2`-leaf aggregates/enums that currently spill to `[N x i8]` allocas ([`mir2llvm/src/body.rs`](/mir2llvm/src/body.rs#L306-L311)), keeping existing 1–2-leaf SSA and typed-scalar-alloca lowering intact.

3. **Translation validation ([`mir2llvm-tv`](/mir2llvm-tv)):**
   - Extend [`mir2llvm-tv/src/lockstep.rs`](/mir2llvm-tv/src/lockstep.rs#L737) (and lines 1261, 1477, 1718) to soundly validate proved `noalias` parameters across loops, bulk copy/compare, calls, and atomics using the MIR metadata assumptions.
   - Add SMT validation for `inbounds` GEPs and pre-scalarized MIR lowering, plus negative control tests in [`mir2llvm-tv/tests/controls.rs`](/mir2llvm-tv/tests/controls.rs) confirming solvers catch spurious `noalias` and out-of-bounds `inbounds` GEPs.

4. **Per-lever cross-target benchmarking & default policy:**
   - Benchmark each lever (`noalias`, `inbounds`, pre-scalarized MIR) independently via `just llvm-bench run` and `just llvm-bench compile` on `x86-64` (baseline + `x86-64-v3`) and `aarch64`, and verify `wasm32` non-regression via `just tv`, `just llvm-web`, and `.wasm` code size.
   - Enable by default **only** levers that pass `mir2llvm-tv`, pass runtime `--checked`/ASan verification, and show measured runtime gains without cross-target regressions; leave non-winning levers opt-in or drop them, documenting the pinned results in [`docs/mir2llvm.md`](/docs/mir2llvm.md).

5. **Verification (proven vs validated vs tested):**
   - **Proven** by Rattle: 64-bit MIR and any `noalias`/`inbounds`/scalarization metadata proven by `kixel-ai/rattle`.
   - **Validated** by `just tv` (`mir2llvm-tv`): `-O0` LLVM IR with metadata-driven `noalias`/`inbounds`/scalarized lowering against MIR (plus negative controls).
   - **Tested only:** `mirtext`/`rattle-ir` plumbing, LLVM `-O3` optimization impact, `just llvm-bench` (`x86-64`/`aarch64`), `just llvm-web` + `.wasm` size (`wasm32`), `just llvm`, and `just ci`.

## Waiting

- kixel-ai/rattle: `quest/m2/mir-export-opt-metadata.md` ([`kixel-ai/rattle#54`](https://github.com/kixel-ai/rattle/pull/54)) lands on `kixel-ai/rattle` `main`. Check `gh pr view 54 --repo kixel-ai/rattle --json state,mergeCommit` (if `[rattle].commit` in [`snek.toml`](/snek.toml) does not yet contain that merge commit, bumping `snek.toml` and rebuilding per-arch `stdlib` bundles is part of this quest's Plan).

## Closes

- [#595](https://github.com/kixel-ai/rattle2/issues/595)

## Related

- [ThinLTO and standalone hosted allocator implementation](https://github.com/kixel-ai/snek/pull/631) - landed (`#689` recorded wasm32 sizes; remaining measurement quest dropped until `library/heap` and a PMU x86-64 host exist)
- [Consume proved kixel-ai/rattle noalias and inbounds MIR metadata in mir2rs](/quest/m21/mir2rs-consume-mir-opt-metadata.md) - companion 64-bit `mir2rs` metadata consumer closing [`#728`](https://github.com/kixel-ai/snek/issues/728)
- [`kixel-ai/rattle#27`](https://github.com/kixel-ai/rattle/pull/27) - Rust-repo roadmap and LLVM-first backend reconciliation

## Hosts

- linux - runs `mir2llvm-tv`, cross-target benchmarks, and native proving
- x86_64
- aarch64
