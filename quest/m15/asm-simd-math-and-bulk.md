# [M] Investigate verified asm fn, faithful/nearest math and bulk primitives

## Goal

Investigate every low-level compute primitive in Rattle—verified x86-64 `asm fn` (BMI1/BMI2, AVX2, FMA3, AVX-512 VNNI/VBMI2/VPOPCNTDQ), `Simd` `*_faithful` and `f64::*_nearest` transcendentals, `FloatCast`, `core::slice::{get_disjoint_mut, words::find_byte, are_bytes}`, bulk trait hooks (`eq_in_bulk`/`clone_in_bulk`), `core::slot` bulk helpers, `carrying_*` multi-word integer ops and `NonZero<T>`—to find where they speed up or simplify `moq`, `kuic` and `kodecs`.

## Plan

- **Verified x86-64 `asm fn` (native Rattle binary only)**: survey `h264_transform`, `wire_simd`, `kodecs-h264`/`kodecs-h265` (SAD/SATD/transform/quant/deblock via AVX2 & AVX-512 VNNI `vpdpbusd`), `kuic_base` varints (`pext`/`vpermb`/`vpcompress*`), and bitset/ACK-range scans (`tzcnt`/`lzcnt`/`popcnt`/`blsr`). Prototype one kernel (e.g. `vpdpbusd` / AVX2 4x4 SATD or BMI2/VBMI2 varint decode) as `asm fn` and compare instructions and wall time against `Simd` via `mir2rs` and hand-written Rust. Note that `asm fn` lacks AES-NI, PCLMULQDQ, SHA-NI, ADX and constant-time guarantees.
- **Deterministic & fast float math**: audit `kongest`, `kodecs-opus` (`moq-audio`), `moq_pace` and `moq-video` for transcendental or float-to-int hot paths that benefit from `Simd` `*_faithful` (1 ULP, ~2× faster for `f32`), `f64::*_nearest` (bit-identical cross-platform rounding), or saturating `FloatCast`.
- **Slice, slot, bulk & bit helpers (all translate via `mir2rs`)**:
  - Test `core::slice::words::{find_byte, rfind_byte}` on `moq_mux_core` (Annex-B `0x00`/`0x01` start-code scan), `paths` (`/` and `\` scan), and `moq_wire` / `moq_json`.
  - Test `core::slice::get_disjoint_mut`, `are_bytes`, `core::slot::{move_from, copy_from, clone_in_bulk, fill_in_bulk, with_slots}`, and `eq_in_bulk`/`clone_in_bulk` in `slab`, `kuic_buffer`, `moq_track` and `comb`.
  - Check `carrying_add`/`borrowing_sub`/`carrying_mul_add`, `lowest_one`/`highest_one`/`bit_width`, `NonZero<T>` (niche layouts in `moq_track`/`kuic` handles) and `core::hint::select_unpredictable` across `kuic_base`, `kongest` and `moq_model`.
- Note which MIR ops (`carryless_mul`, `bit_deposit`, `sha256_*`, `gather`/`masked_load`) remain unexposed in `core/src/intrinsics.rt` and whether anything blocks on them.
- Measure instructions and wall time (`swole`) and file follow-up quests for clear wins.

## Related

- [Make the vector kernels as fast as the hand-written ones](/quest/m9/simd-kernels-and-regressions.md) - SIMD baselines on `h264_transform` and `wire_simd`
- [Codec parsers](/quest/m11/moq-edge-protocols-and-relay/codec-parsers.md) - H.264 syntax and Opus range decoder

## Hosts

- linux - Rattle and x86-64 `asm fn` only run on x86-64 Linux
- x86_64
