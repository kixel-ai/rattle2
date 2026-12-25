# [L] Prove AVX-512 vpcompressb RBSP unescaper for kodecs_h264 and kodecs_h265

## Goal

Write and prove a zero-frame, register-only AVX-512 VBMI2 `asm fn` kernel for H.264/H.265 RBSP `00 00 03` emulation-prevention stripping with branchless §7.4.1 forbidden-sequence validation (`vpcompressb` + `kshiftlq` + `popcnt`, 64 bytes/iteration), proved against a full functional specification shared with [`rattle/rbsp/src/escape.rt`](/rattle/rbsp/src/escape.rt) and propagated via [`asm2obj`](/quest/m19/asm2obj-leaf-bridge.md) into the actual consuming programs (`rattle/kodecs_h264` and `rattle/kodecs_h265`, through both `mir2rs` and `mir2llvm`), beating the scalar unescaper and `kodecs-h264`'s `Unescaper` on real and adversarial H.264/H.265 streams.

Non-goals: 64-byte `00 00 1` start-code scanning (covered by portable `Simd` `u8x64` in [avx512-simd-kernels](/quest/m19/avx512-simd-kernels.md) — per `rattle/GUIDE.md`, avoid `asm fn` where `Simd` suffices), modifying `moq-dev/kodecs` directly in this PR, or replacing the portable fallback on non-AVX-512 targets.

## Plan

Settled decisions:
- ✅ Focus Track 2's first super-kernel on `vpcompressb` RBSP `00 00 03` unescaping (rejected: `pext`/`pdep` QUIC varints and Exp-Golomb — `asm fn` is never inlined; `find_wide` start-code scan — duplicates `u8x64` `Simd` in [avx512-simd-kernels](/quest/m19/avx512-simd-kernels.md); `flate` `put_wide` — <3% of write instructions on MoQ's short frames for 2,194 LoC of proof; H.264 MC — `kodecs-h264` already ships AVX2 `naked_asm!` luma and AVX2 chroma).

Implementation:
- **Full functional spec & portable `unescape_block` in `rbsp`:**
  - Strengthen [`rattle/rbsp/src/escape.rt`](/rattle/rbsp/src/escape.rt)'s contract in [`rattle/rbsp/specs/Lib.antt`](/rattle/rbsp/specs/Lib.antt) from `length result.0 <= length payload.now` to a full functional specification (`Unescaped payload.now result`) covering every H.264/H.265 §7.4.1 rule (strip `00 00 03` before `00..=03` or end-of-unit, stop and return `false` at the exact first forbidden `00 00 00`, `00 00 01`, `00 00 02`, or `00 00 03 [>3]`).
  - Factor a portable pure-slice helper `rbsp::escape::unescape_block(src: &[u8], dst: &mut [u8], state: &mut u32) -> u64` (returning consumed/written counts + status packed in `u64`, taking only ABI-legal slices and scalar `&mut`, with `requires { length src.now + 64 ≤ length dst.old }` slack and an exact block-level functional spec `UnescapedBlock`). Keep `Vec` allocation and the <64-byte / post-error tail in `rbsp::escape::unescape`, proved to meet `Unescaped` from `UnescapedBlock` so every non-AVX-512 target stays proved without changing `unescape`'s public signature.
- **Standalone zero-foreign leaf crate (`rattle/rbsp_asm`):**
  - Implement and prove zero-frame, register-only `asm fn unescape_block` (`--processor x86-64-v4+vbmi2+vnni+vpopcntdq`) with the exact same signature and `UnescapedBlock` contract as `rbsp::escape::unescape_block` (carrying the 2-byte trailing-zero / EPB state cleanly across 64-byte chunks): `vmovdqu64` load 64 B, `vpcmpeqb` against `0` (`k1`) and `3` (`k2`), `vpcmpleub` against `3` (`k3`), `kshiftlq` + carry bits to form `k_two_zeros`, branchless invalid-sequence detection via `kortestq`, `k_keep = !(k_two_zeros & k2)`, `vpcompressb` `{z}` + `vmovdqu64` store into `dst`, advancing write cursor by `popcnt(k_keep)`.
  - Reuse `RattleAssembly.Proofs.Masks` and `RattleAssembly.Proofs.Lanes`; record exact AnTT proof LoC and fresh `just prove` CPU time.
- **Consumer wiring & graduation path:**
  - Attach the `[asm]` leaf binding to `rbsp::escape::unescape_block` (satisfying `asm2obj`'s exact ABI and `requires`/`ensures` contract-parity checks). Because `rbsp::escape::unescape` calls `unescape_block`, `asm2obj` propagates the leaf transitively into the actual consumers whose generated Rust and LLVM modules reach it: [`rattle/kodecs_h264`](/rattle/kodecs_h264) (`src/nal.rt:195`) and [`rattle/kodecs_h265`](/rattle/kodecs_h265) (`src/nal.rt:121`), plus `mux_sets`. Note [`rattle/moq_mux_core/src/annexb.rt`](/rattle/moq_mux_core/src/annexb.rt) (line 313) has its own local unescaper used on short parameter sets and SEI units (<64 B), so leave it untouched unless unified onto `rbsp` later.
  - If [retire-kodecs-h265](/quest/m9/graduate/retire-kodecs-h265.md) has graduated `rbsp` to `moq-dev/kodecs` before this quest runs, land the `Unescaped` spec + `rbsp_asm` leaf crate on `moq-dev/kodecs` (via a downstream PR/issue) and bump the `[external.rbsp]` pin here so `rattle/kodecs_h264` still inherits the leaf transitively.
- **Differential parity & benchmarks:**
  - Verify exact differential parity against `rattle/rbsp/src/escape.rt` (interpreter + `mir2rs` + `mir2llvm`) and `kodecs::unescape_prefix` (as [`parity/kodecs_syntax/src/h264.rs`](/parity/kodecs_syntax/src/h264.rs) (line 91) already does — avoiding trailing-zero contract differences with streaming `Unescaper`) on 200,000+ random and zero-heavy byte buffers, including every §7.4.1 invalid pattern at every byte offset `0..64` and chunk boundary `62..66`, under `[tests.avx512]` (`cache = false`) and QEMU `qemu64` fallback.
  - Benchmark on Zen 5 (`desktop` Ryzen 9 9950X, `perf` instructions + GB/s + ns) across 4 corpora (real 60 KB H.264 keyframe, 1.2 KB P-frame, 10%-EPB dense stream, and adversarial all-zero/`00 00 03` stream) through `kodecs_h264` beside scalar `rbsp::escape::unescape` and separately normalized streaming `kodecs-h264` `Unescaper::push`. Document proven vs tested boundaries in [`README.md`](/README.md).

## Required

- [Build asm2obj verified-leaf extractor and CPUID bridge for mir2rs and mir2llvm](/quest/m19/asm2obj-leaf-bridge.md) - supplies verified-leaf extraction, contract-parity check, transitive dependency propagation, and CPUID dispatch

## Related

- [Unescape bounded prefix with retry in kodecs_h265::Parser::parse_slice](/quest/m9/h265-slice-header-prefix.md) - removes the main large H.265 slice input to `rbsp::escape::unescape`, leaving `kodecs_h264` slices as the primary large-buffer caller
- [Retire kodecs_h265 and rbsp shadow ports after kodecs graduation](/quest/m9/graduate/retire-kodecs-h265.md) - coordinates where `rbsp` lives once `moq-dev/kodecs#539` lands
- [Widen h264_transform and rbsp::find to 512-bit Simd kernels](/quest/m19/avx512-simd-kernels.md) - owns 64-byte `rbsp::start_code::find` via portable `Simd`

## Hosts

- linux - requires x86-64 Linux with AVX-512 VBMI2 (e.g. `desktop` Ryzen 9 9950X) for Rattle proof and benchmarking
- x86_64
