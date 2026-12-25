# [M] Wire Anthropic's proved AVX-512 put_wide Huffman packer into rattle/flate via asm2obj

## Goal

Reuse Anthropic's already-proved zero-frame AVX-512 `vpcompressb`/`vpermt2b` 16-token Huffman bit-packer (`$R/examples/zlib/blocks/src/wide.rt`) inside [`rattle/flate`](/rattle/flate) via [`asm2obj`](/quest/m19/asm2obj-leaf-bridge.md) (keeping `put_pairs` as the proved fallback for <16 tokens and non-AVX-512 CPUs), and measure write-path speedup on MoQ's 7 compressed tracks and multi-megabyte frames on Zen 5 (`9950X`).

Non-goals: porting `examples/zlib`'s 1–4 KiB `hash_pass`/`wide_plan` search passes (MoQ's typical 113–513 B frames are shorter than `STRETCH = 1024` and `rattle/flate` already beats `zlib-rs` 1.4×–8.5× there), or changing the DEFLATE wire format.

## Plan

Settled decisions:
- ✅ Reuse Anthropic's already-proved `put_wide` Huffman packer via `asm2obj` (rejected: leaving `flate` on 2-token `put_pairs` only — `flate_blocks/src/tokens.rt` and `Cursor` already share the exact 32-bit token layout with `$R/examples/zlib/blocks`, and `put_wide` uses zero negative-`rsp` red-zone slots: its only `rsp` access is `[rsp + 8]` reading the 7th SysV argument).

Implementation:
- **Zero-foreign leaf crate (`rattle/flate_wide_asm`):**
  - Port `$R/examples/zlib/blocks/src/wide.rt` and its proofs (`blocks/proofs/Wide.antt`, `WideLaws.antt`, `WideSpells.antt`, ~473 LoC, preserving Anthropic's license/notice header as [`rattle/zlib/NOTICE`](/rattle/zlib/NOTICE) does) into a zero-foreign leaf crate proved under `--processor x86-64-v4+vbmi2+vnni+vpopcntdq`.
  - Confirm `asm2obj` verifies zero relocations and zero negative-`rsp` stack accesses (only positive-offset stack-argument load `[rsp + 8]`, which `asm2obj` explicitly permits as read-only caller arg area).
- **Hook into `flate_blocks::sink::Sink::put_tokens`:**
  - Call `put_wide` in [`rattle/flate/flate_blocks/src/sink.rt`](/rattle/flate/flate_blocks/src/sink.rt) whenever `tokens.len() - i >= 16` and the output buffer has ≥64 bytes of slack, falling through to `put_pairs` for the tail, long (>31-bit) tokens, and non-AVX-512 targets.
  - Preserve `flate`'s top-level round-trip and RFC 1951 / RFC 7692 sync-flush theorems with zero new axioms.
- **Verification & benchmarks:**
  - Run `just parity flate` against `zlib-rs` (all 7 MoQ tracks + 40,000 random groups) and `rattle-model` memory-bound tests on both AVX-512 and fallback paths (including QEMU `no-avx512`).
  - Benchmark `just rs-bench flate --wall` and `just llvm-bench` on Zen 5 (`desktop` Ryzen 9 9950X) across all 7 MoQ tracks (`moq-stats`, catalogs, telemetry, routes, logs, `group_inflate`, `group_compressed_updates`) plus 3 MB text/binary frames, reporting instructions and µs/frame beside `put_pairs` and `zlib-rs`.

## Required

- [Build asm2obj verified-leaf extractor and CPUID bridge for mir2rs and mir2llvm](/quest/m19/asm2obj-leaf-bridge.md) - supplies verified-leaf extraction and CPUID dispatch

## Hosts

- linux - requires x86-64 Linux with AVX-512 VBMI2 (e.g. `desktop` Ryzen 9 9950X) for Rattle proof and benchmarking
- x86_64
