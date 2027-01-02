# [S] Measure inline submodules for parallel mir2rs release code generation

## Goal

Close [`#970`](https://github.com/kixel-ai/snek/issues/970) by measuring deterministic inline submodules inside [`mir2rs`](/mir2rs)'s emitted `mir.rs` so `rustc` partitions large translated crates (like `moq_route` and `kuic_endpoint`, which currently emit a single `cgu.0.rcgu.o` spending 19.46s / 31.71s and 11.73s / 23.71s serialized in release codegen) across multiple parallel codegen units — keeping the change only if ≥5 alternating A/B trials show a clear net wall-time win without losing hot inlining, breaking `mir.map` attribution, or regressing peak RSS or runtime throughput.

Non-goals: breaking the six-file emitted crate contract, altering public APIs or function pointer identities, crossing AVX2 `#[target_feature]` boundaries unsoundly, or forcing multi-CGU emission if measurement shows a net throughput or memory regression.

## Plan

Decided 2027-01-02 (maintainer, `/quest-plan` root-causes & physics-limits audit):
- ✅ Run a clean, measurement-gated A/B experiment for `#970` on `mir2rs` inline submodule CGU partitioning (complementing `m9/fast-rattle-ir-loading-and-build-pipeline.md` on `[tests.crates]` release build latency) and keep the layout change strictly if measured compile-time wins outweigh any runtime/RSS trade-off (rejected: leaving 60% of `rustc -O3` build time serialized on 1 core without measuring `rustc`'s module-level CGU partitioner; shipping multi-CGU partitioning unmeasured without checking hot inlining and peak RSS).

Verified baseline on `main`:
- After compact private Rust landed in [#966](https://github.com/kixel-ai/snek/pull/966), `ar tv` on `moq_route` (5,099,064 B) and `kuic_endpoint` (3,252,040 B) still shows only `cgu.0.rcgu.o` under default `rustc` CGU settings.
- Sampled `-Ztime-passes` on Linux ARM64 (`rustc 1.100.1`, LLVM `23.1.5`, `-Copt-level=3`): `moq_route` spent **19.46s of 31.71s** (61%) in single-threaded codegen; `kuic_endpoint` spent **11.73s of 23.71s** (49%) in codegen.

Implementation steps:

1. **Prototype deterministic inline submodules in [`mir2rs/src/modules.rs`](/mir2rs/src/modules.rs) / [`mir2rs/src/emit.rs`](/mir2rs/src/emit.rs):**
   - Partition private MIR functions deterministically into inline `mod m_N { ... }` blocks inside `mir.rs` (keeping small/hot callees marked appropriately for cross-CGU inlining, preserving exact function-pointer identity, AVX2 feature module boundaries, `mir.map` attribution, and the six-file crate contract).
   - Verify `ar tv` produces multiple non-trivial `.rcgu.o` objects under default Cargo/rustc release settings (and check debug + release + Cargo consumer builds).

2. **Measure ≥5 alternating A/B trials via `quest gate`:**
   - Compare single-module baseline vs inline-submodule layout on `moq_route`, `kuic_endpoint`, and a Cargo consumer across debug and release: actual CGU counts, `-Ztime-passes`, wall time, CPU time, peak RSS, `.crate` and final binary code size, and runtime throughput (`swole sim` / `swole bench` on hot crates to verify zero hot-inlining regression).
   - **Decision rule:** keep inline submodules only on a clear, reproducible wall-time win with zero hot-path throughput regression and acceptable peak RSS; otherwise revert the layout change, document the pinned numbers in [`docs/mir2rs.md`](/docs/mir2rs.md), and close `#970` with the empirical result.

3. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged.
   - **Tested only:** `snek rs inspect`, recorded interpreter answers, replay suites, `cargo test -p mir2rs`, ≥5 alternating A/B trials, and `nix develop --command just ci`.

## Closes

- [mir2rs: measure inline submodules for parallel release code generation](https://github.com/kixel-ai/snek/issues/970)

## Related

- [Fast rattle-ir package loading, mir2rs build pipeline, and parallel C/FFI builds](/quest/m9/fast-rattle-ir-loading-and-build-pipeline.md) - sibling `[tests.crates]` root-cause speedup
- [Push mir2rs and mir2rs-rt SIMD lowering, dispatch, and runtime primitives to hardware limits](/quest/m23/mir2rs-simd-dispatch-and-runtime-limits.md) - sibling `mir2rs` codegen quest
- [Port mir2rs to native Rattle](/quest/m24/rattle-mir2rs.md) - native Rattle port adopts the winning layout

## Hosts

- linux - runs `rustc -Ztime-passes`, `ar tv`, and ≥5 alternating A/B trials
- aarch64 - verifies ARM64 release codegen speedup and runtime throughput
- x86_64 - verifies x86-64 release codegen and AVX2 module boundaries
