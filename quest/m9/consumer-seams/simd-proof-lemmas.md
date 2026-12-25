# [S] Extract reusable SIMD interval-arithmetic AnTT lemmas into rattle/simd_proofs

## Goal

Factor the duplicated wrapping-to-`ℤ` SIMD interval and lane-equivalence AnTT proof lemmas currently hand-written separately in [`rattle/h264_transform/proofs/Exact.antt`](/rattle/h264_transform/proofs/Exact.antt) and [`rattle/h264_mc_spike/proofs/Lanes.antt`](/rattle/h264_mc_spike/proofs/Lanes.antt) into one reusable proven Rattle library crate `rattle/simd_proofs`, and migrate both H.264 SIMD crates onto it so `moq-dev/kodecs` ([moq-dev/kodecs#568](https://github.com/moq-dev/kodecs/issues/568)) and upcoming SIMD media kernels reuse one verified proof library.

Non-goals: changing runtime behavior, generated Rust, or public APIs of `h264_transform` or `h264_mc_spike`, or adding proof lemmas for floating-point/transcendental SIMD (`loudness`).

## Plan

Decided 2026-12-25:
- ✅ Place the shared lemmas in a dedicated pure-library Rattle crate `rattle/simd_proofs` (exporting specs in `specs/` and public lemmas in `lemmas/`, with zero runtime exports) rather than putting them inside `h264_transform` or duplicating them across every codec kernel (rejected: making `h264_mc_spike` depend on `h264_transform`; rejected: keeping per-crate copies as `kodecs` adds MC, transforms, and AAC/Opus SIMD kernels).

Implementation:

- **Create `rattle/simd_proofs` (`snek.toml`, `src/lib.rt`, `specs/`, `lemmas/`, `proofs/`):**
  - Provide reusable specs and public AnTT lemmas covering the recurring patterns shared by integer SIMD media kernels:
    - Bounded-lane predicates (`Within`, `AtMost`) and closure under `++` (`joined`/`split`), `get_or`, `shuffled`, and `lanes W f` point-wise representations (`zips`, `maps`, `list_eq`).
    - Non-wrapping equivalence between Rattle's wrapping `Simd.{i8,u8,i16,u16,i32,u32}` lane ops (`add`, `sub`, `mul`, `shr`, `clamp`, widening/narrowing `cast`) and exact mathematical `ℤ` / `ℕ` arithmetic under explicit magnitude/range hypotheses.
    - Fixed-width list/lane decomposition combinators (`listed4`/`listed8`/`listed16`, `on8`/`on16`, `zip-append`, `map-append`, `get-is`).
  - Keep proofs of internal helper lemmas in `proofs/` and only stable public definitions/lemmas in `specs/` and `lemmas/` (per [`rattle/GUIDE.md`](/rattle/GUIDE.md#what-an-edit-costs)) so downstream proof edits do not trigger wide re-proofs.
- **Migrate [`rattle/h264_transform`](/rattle/h264_transform) and [`rattle/h264_mc_spike`](/rattle/h264_mc_spike):**
  - Add `"simd_proofs"` to `deps` in both crates' `snek.toml` files.
  - Replace duplicated helpers in [`rattle/h264_transform/proofs/Exact.antt`](/rattle/h264_transform/proofs/Exact.antt) and [`rattle/h264_mc_spike/proofs/Lanes.antt`](/rattle/h264_mc_spike/proofs/Lanes.antt) with imports from `Rattle.simd_proofs.{specs,lemmas}`, keeping only kernel-specific matrix/filter lemmas in each crate.
  - Re-prove and upload MIR for `h264_transform` and `h264_mc_spike` (`just mir --upload h264_transform h264_mc_spike`) and confirm zero changes to their exported Rust APIs or benchmark timings.
- **Document in [`rattle/GUIDE.md`](/rattle/GUIDE.md):**
  - Add a brief pointer under the `Simd` / hot-loop guidance noting `rattle/simd_proofs` for proving integer `Simd` kernels equal to exact scalar specs.
- **Verification (proven vs tested):**
  - **Proven** by Rattle (64-bit MIR): `rattle/simd_proofs`, `rattle/h264_transform`, and `rattle/h264_mc_spike` with zero axioms.
  - **Tested only:** generated Rust parity and `just ci` on x86-64 Linux.

## Hosts

- linux - proving `simd_proofs`, `h264_transform`, and `h264_mc_spike` requires x86-64 Linux
- x86_64

## Related

- [Fuse clamp-narrow and rounding-average SIMD ops in mir2rs and add dual-plane H.264 chroma](/quest/m9/consumer-seams/h264-mc-simd-fusion.md) - sibling `h264_mc_spike` work
- [kodecs-h264: port CABAC and motion compensation to native Rattle](https://github.com/moq-dev/kodecs/issues/568) - downstream consumer that can depend on `simd_proofs` via `[external]`
