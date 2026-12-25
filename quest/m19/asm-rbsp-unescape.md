# [L] Prove AVX-512 vpcompressb RBSP unescaper and 64-byte start-code scanner

## Goal

Write and prove zero-frame, register-only AVX-512 VBMI2 `asm fn` kernels for H.264/H.265 RBSP `00 00 03` emulation-prevention stripping with branchless §7.4.1 forbidden-sequence validation (`vpcompressb` + `kshiftlq` + `popcnt`, 64 bytes/iteration) and single-load 64-byte `00 00 1` Annex B start-code scanning (`vpcmpeqb` + `kshiftlq`), wired through [`asm2obj`](/quest/m19/asm2obj-leaf-bridge.md) into `mir2rs` and `mir2llvm`, beating `rattle/rbsp`'s scalar unescaper and `kodecs-h264`'s `Unescaper` on real and adversarial H.264/H.265 streams.

Non-goals: modifying `moq-dev/kodecs` directly in this PR, or replacing the portable fallback on non-AVX-512 targets.

## Plan

Settled decisions:
- ✅ Include RBSP `vpcompressb` unescaping + 64-byte `kshiftlq` start-code scanning as the first non-`Simd` AVX-512 `asm fn` super-kernel (rejected: `pext`/`pdep` QUIC varints and Exp-Golomb — `asm fn` is never inlined and Exp-Golomb already compiles to inlined `lzcnt`+`shrx`).

Implementation:
- **Standalone zero-foreign leaf crate (`rattle/rbsp_asm`):** keep it cleanly decoupled so it attaches whether `rbsp` remains in `rattle2` or graduates to `moq-dev/kodecs` ([retire-kodecs-h265](/quest/m9/graduate/retire-kodecs-h265.md)).
- **`unescape_block` (`vpcompressb`):**
  - Proved equivalent to [`rattle/rbsp/src/escape.rt`](/rattle/rbsp/src/escape.rt) (handling every H.264/H.265 §7.4.1 rule: strip `00 00 03` when followed by `00..=03` or end-of-unit, fail at the exact first forbidden `00 00 00`, `00 00 01`, `00 00 02`, or `00 00 03 [>3]`, and carry the 2-byte trailing-zero / EPB state cleanly across 64-byte chunks).
  - Pure register-only loop (zero negative-`rsp` stack accesses): `vmovdqu64` load 64 B, `vpcmpeqb` against `0` (`k1`) and `3` (`k2`), `vpcmpleub` against `3` (`k3`), `kshiftlq` + carry bits to form `k_two_zeros`, branchless invalid-sequence detection via `kortestq`, `k_keep = !(k_two_zeros & k2)`, `vpcompressb` `{z}` + `vmovdqu64` store into an output slice with 64-byte slack, advancing write cursor by `popcnt(k_keep)`. Leave the <64-byte tail (or post-error prefix) to the proved scalar reference.
  - Reuse `RattleAssembly.Proofs.Masks` and `RattleAssembly.Proofs.Lanes`; record exact AnTT proof LoC and fresh `just prove` CPU time.
- **`find_wide` (64-byte single-load `00 00 1` scan):**
  - Replace 3 overlapping vector loads per iteration with **1 `vmovdqu64` load** + 2 `vpcmpeqb` (`0`, `1`) + `kshiftlq` carry masks + `kandq` + `kortestq` + `tzcnt`, proved against [`rattle/rbsp/specs/Lib.antt`](/rattle/rbsp/specs/Lib.antt)'s `IsFirstCode` (leaving the final <64 bytes to `rest`).
- **Integration, parity, and benchmarks:**
  - Wire through `asm2obj` into `generated/rbsp` (or `rattle/rbsp_asm` + `moq_mux_core` if `rbsp` has graduated) for both `mir2rs` and `mir2llvm`, with QEMU `no-avx512` fallback verification.
  - Differential test against `rattle/rbsp/src/escape.rt` (interpreter + `mir2rs`) and `kodecs-h264`'s `Unescaper` on 200,000+ random & zero-heavy byte buffers (including every §7.4.1 invalid pattern at every byte offset `0..64` and chunk boundary `62..66`).
  - Benchmark on Zen 5 (`desktop` Ryzen 9 9950X, `perf` instructions + GB/s + ns) across 4 corpora: real 60 KB H.264 keyframe, 1.2 KB P-frame, 10%-EPB dense stream, and adversarial all-zero/`00 00 03` stream — comparing against `rattle/rbsp` (`mir2rs`), `kodecs-h264` `Unescaper`, and `memchr`. Document proven vs tested boundaries in [`README.md`](/README.md).

## Required

- [Build asm2obj verified-leaf extractor and CPUID bridge for mir2rs and mir2llvm](/quest/m19/asm2obj-leaf-bridge.md) - supplies verified-leaf extraction and CPUID dispatch

## Related

- [Retire kodecs_h265 and rbsp shadow ports after kodecs graduation](/quest/m9/graduate/retire-kodecs-h265.md) - coordinates where `rbsp` lives once `moq-dev/kodecs#539` lands

## Hosts

- linux - requires x86-64 Linux with AVX-512 VBMI2 (e.g. `desktop` Ryzen 9 9950X) for Rattle proof and benchmarking
- x86_64
