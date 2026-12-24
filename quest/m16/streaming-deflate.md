# [L] Spike streaming verified DEFLATE with sync flush

## Goal

Extend Rattle's verified one-shot `examples/zlib` with streaming `Z_SYNC_FLUSH` (`00 00 ff ff` tail) and a kept 32 KiB sliding window, prove round-trip and memory bounds, and benchmark it against `zlib-rs` (`flate2`) on `moq-net`'s compressed frame workloads.

## Plan

- Inspect Rattle's pinned `examples/zlib` (`compress`, `decompress`, `deflate`, `inflate`, `round_trip`) and determine what needs to change to preserve a 32 KiB history window across frames and emit/consume RFC 1951 sync-flush boundaries (`SYNC_FLUSH_TAIL`), matching [`rattle/moq_data/src/flate.rt`](/rattle/moq_data/src/flate.rt).
- Keep the port split into crates near ~1,000 lines each so proofs stay fast and well below AnTT's 3,000-function limit.
- **Prove** `#![never_panics]`, `#[total]`, bounded output/window memory (matching `flate::bound` and `MAX_CACHE_BYTES`), and `inflate(deflate(frames)) == frames` across multi-frame sync-flushed streams.
- **Verify & benchmark:**
  - Differential parity tests against `flate2`/`zlib-rs` in both directions (our deflate → `zlib-rs` inflate and `zlib-rs` deflate → our inflate) on `moq-net`'s real JSON/catalog/stats frame streams.
  - Compare compression ratio, instructions, and wall time (`swole`) via `mir2rs` and Rattle `-O3` against `zlib-rs`.
  - Update [`rattle/PORTING.md`](/rattle/PORTING.md) (`model/flate.rs`) only if speed and compression ratio are competitive enough to drop the `flate2` boundary.

## Related

- [Investigate verified asm fn, faithful/nearest math and bulk primitives](/quest/m15/asm-simd-math-and-bulk.md) - SIMD/wide-load levers for match finding and bit packing
- [snek bench](/quest/m7/snek-bench-parity.md) - compares native Rattle `-O3` and Rust/LLVM timings

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
