# [S] Spike mir2rs H.264 decode performance attribution after kodecs Rattle ports

## Goal

Reproduce `moq-dev/kodecs`'s pre-port vs post-port H.264 decode regression (`7787a478`, `ff145dd4`, and `main`, reported in [`moq-dev/kodecs#951`](https://github.com/moq-dev/kodecs/pull/951)) on a pinned host, attribute the +9%–87% wall-time and instruction gap cleanly across four concrete buckets (existing `avx2 = "leaves"`/`avx2-roots`, existing `m21` `#728`/`#596` quests, net-new `mir2rs` codegen defects, and `kodecs`-side `.rt`/`Area` overhead), and turn the verified findings into targeted follow-up quests with minimized permanent micro-fixtures (and `moq-dev/kodecs#937` notes where `kodecs`-side).

Non-goals: re-porting H.264 into `snek` (`rattle/kodecs_h264` and `rattle/h264_transform` are retiring in [`/quest/m14/retire-kodecs-h264.md`](/quest/m14/retire-kodecs-h264.md)), making blanket `mir2rs` codegen changes inside this spike, adding handwritten `unsafe` SIMD, or weakening Rattle `Area` proofs/invariants.

## Plan

Decided 2026-12-31 (orchestrator, `/quest-import` for [`#846`](https://github.com/kixel-ai/snek/issues/846)):
- ✅ Plan a focused `[S]` profiling & attribution spike first rather than a blanket `[L]`/`[XL]` H.264 recovery quest or closing `#846` as a duplicate of `#728`; clone `moq-dev/kodecs` into `.tmp/` only (never re-port H.264 into `snek`); keep `## Closes` on `#846` so completing the spike closes the umbrella investigation issue and spawns crisp per-defect `mir2rs` quests / `moq-dev/kodecs#937` findings (same pattern as [`/quest/m14/spike-wasm64-memory64-lowering.md`](/quest/m14/spike-wasm64-memory64-lowering.md) for `#841`) (rejected: blanket `[L]`/`[XL]` H.264 recovery quest before profiling; closing `#846` as a duplicate of `#728`; re-porting H.264 fixtures into `rattle/`).

Verified baseline on `main`:
- Reported `kodecs-h264-reference` decode regression on x86-64 ([`#846`](https://github.com/kixel-ai/snek/issues/846)):
  - `BA1_FT_C`: 120.2 ms -> 225.1 ms (+87.45%)
  - `HCAFR4_HHI_A`: 71.36 ms -> 77.62 ms (+9.22%)
  - `nvenc-camera-baseline-720p`: 201.6 ms -> 327.7 ms (+61.23%)
  - `nvenc-camera-high-1080p`: 697.0 ms -> 958.9 ms (+43.14%)
- Leaf AVX2 dispatch (`avx2 = "leaves"` + `avx2-roots`) already landed in `a42d37caa` ([`mir2rs/src/fold.rs#L74-L117`](/mir2rs/src/fold.rs#L74-L117), [`docs/simd.md#L94-L96`](/docs/simd.md), [`docs/simd.md#L128-L132`](/docs/simd.md)), specifically because whole-export `avx2 = true` doubled the H.264 parser size and duplicated scalar paths.
- Proved `noalias`/`inbounds` consumption (`mir2rs/src/body.rs#L1468-L1509`, currently `wrapping_add`/`wrapping_offset`) and codec SIMD hardware lowering are already tracked in [`/quest/m21/mir2rs-consume-mir-opt-metadata.md`](/quest/m21/mir2rs-consume-mir-opt-metadata.md) (`#728`) and [`/quest/m21/lower-codec-simd-and-masked-ops.md`](/quest/m21/lower-codec-simd-and-masked-ops.md) (`#596`).
- Potential net-new `mir2rs` codegen areas to inspect: function inlining attributes ([`mir2rs/src/emit.rs#L248-L281`](/mir2rs/src/emit.rs#L248-L281)), straight-line-only SIMD fusion scope ([`mir2rs/src/fuse.rs#L44-L47`](/mir2rs/src/fuse.rs#L44-L47)), stack copies of large temporaries, and boundary conversions.

Implementation steps:

1. **Reproduce deterministically in `.tmp/`:**
   - Clone `moq-dev/kodecs` into `.tmp/kodecs` (never `/tmp` and never into `rattle/`).
   - Pin exact `rustc` and `snek` revisions, identical build flags, warmups, and repeated medians across all four streams (`BA1_FT_C`, `HCAFR4_HHI_A`, `nvenc-camera-baseline-720p`, `nvenc-camera-high-1080p`), comparing pre-`7787a478` against `7787a478`, `ff145dd4`, and current `moq-dev/kodecs` `main`.
   - Profile with `swole sim`, `swole inspect`, and `perf record` (or `perf stat` + hot-function disassembly) to isolate the top functions across CABAC/residual parsing, macroblock reconstruction, motion compensation/interpolation, and slice coordination.

2. **Measure and quantify the four attribution buckets:**
   - **Bucket 1 — Existing leaf AVX2 config:** A/B test switching `kodecs-h264/snek.toml` from `avx2 = true` (if set) to `avx2 = "leaves"` + targeted `avx2-roots` (per [`docs/simd.md#L94-L96`](/docs/simd.md), [`#L128-L132`](/docs/simd.md)) to measure code size, instruction count, and wall-time impact immediately available on current `snek`.
   - **Bucket 2 — Existing `m21` quests (`#728` / `#596`):** Run a throwaway local A/B estimate (in `.tmp/` only, never committed) for proved `noalias`/`inbounds` ([`mir2rs/src/body.rs#L1468-L1509`](/mir2rs/src/body.rs#L1468-L1509)) and codec SIMD ops ([`/quest/m21/lower-codec-simd-and-masked-ops.md`](/quest/m21/lower-codec-simd-and-masked-ops.md)) on the hottest reconstructed kernels to quantify how much of the gap `#728` and `#596` already cover.
   - **Bucket 3 — Net-new `mir2rs` codegen defects:** Inspect generated Rust and assembly for hot functions to isolate net-new `mir2rs` issues — including `Inline::Hint`/`Inline::Always` lowering ([`mir2rs/src/emit.rs#L248-L281`](/mir2rs/src/emit.rs#L248-L281)), straight-line fusion drops across branches/loops ([`mir2rs/src/fuse.rs#L44-L47`](/mir2rs/src/fuse.rs#L44-L47)), redundant stack copies, register spills, and boundary conversions.
   - **Bucket 4 — `kodecs`-side `.rt` / `Area` overhead:** Separate algorithmic, data-layout, or `Area` invariant/bounds overhead that lives in `moq-dev/kodecs`'s `.rt` code rather than `mir2rs` (for [`moq-dev/kodecs#937`](https://github.com/moq-dev/kodecs/issues/937)).

3. **Record attribution report and spawn targeted follow-ups:**
   - Record the pinned host, toolchain versions, per-stream medians, hot-function breakdown, and percentage share of each bucket in [`/quest/m21/README.md`](/quest/m21/README.md) (or a short report linked from it).
   - For each verified net-new `mir2rs` defect in Bucket 3, open a crisp, single-defect follow-up quest (with a minimized synthetic permanent micro-fixture rather than H.264) requiring: bit-exact output, safe Rust output, preserved proved bounds (no handwritten unsafe SIMD or weakened `Area` invariants), and per-kernel before/after benchmarks on x86-64 SSE2/AVX2, ARM64 NEON, and `wasm32` (speed + code size).
   - Report any Bucket 1 (`snek.toml` `avx2 = "leaves"`) or Bucket 4 (`.rt`/`Area`) findings back to [`moq-dev/kodecs#937`](https://github.com/moq-dev/kodecs/issues/937) (or a fresh `moq-dev/kodecs` issue).
   - Delete all throwaway clones/edits under `.tmp/` before finishing.

4. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged by this spike; any follow-up must keep existing Rattle proofs and `Area` invariants intact.
   - **Tested only:** reproduction runs, `swole`/`perf` attribution profiles, throwaway A/B measurements, and `quest check` / `just ci` on any report/follow-up quest changes.

## Closes

- [mir2rs: recover kodecs-h264 decoder performance after Rattle ports](https://github.com/kixel-ai/snek/issues/846)

## Related

- [Consume proved kixel-ai/rattle noalias and inbounds MIR metadata in mir2rs](/quest/m21/mir2rs-consume-mir-opt-metadata.md) - existing `#728` quest covering `noalias`/`inbounds` metadata
- [Lower codec SIMD MIR ops and masked vector loads/stores in mir2llvm and mir2rs](/quest/m21/lower-codec-simd-and-masked-ops.md) - existing `#596` quest covering hardware codec SIMD lowering
- [Retire kodecs_h264 and h264_transform shadow ports after kodecs graduation](/quest/m14/retire-kodecs-h264.md) - H.264 shadow ports are retiring from `snek`; never re-port H.264 here
- [kixel-ai/snek#876](https://github.com/kixel-ai/snek/issues/876) - related `mir2rs` performance/codegen issue
- [moq-dev/kodecs#937](https://github.com/moq-dev/kodecs/issues/937) - `kodecs`-side decoder performance tracking

## Hosts

- linux
- x86_64 - reproduces the reported x86-64 H.264 decode gap with `swole sim`, `swole inspect`, and `perf record`
- aarch64 - optional cross-check for ARM64 NEON attribution on any candidate micro-fixtures
