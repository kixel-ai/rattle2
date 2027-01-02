# Bounded zstd frames

<!-- proven -->
| Claim | How we know |
|---|---|
| `snek_zstd` is memory-safe, panic-free, and terminating (`#![total]`), with no system calls, heap allocation, waits or wakes. On success `decode` returns a length bounded by both `max_output_bytes` and the destination length. | **Proven** by Rattle for 64-bit MIR with [no allowances](specs/Allows.antt) and [locked confinement, panic-freedom, and totality proofs](proofs/Guarantee.antt) |
| The covered functions translate to equivalent pre-`opt` LLVM IR for all configured native targets and `wasm32` (including `snek js` web wrappers). | **Validated** by `mir2llvm-tv` with SMT, subject to the [coverage list](../../mir2llvm-tv/coverage.toml) |
| Frame semantics, checksums, output and window limits, nonzero dictionary ID refusal, C `libzstd`/`ruzstd` interoperability, `wasm32`/`snek js` roundtrips, and interpreter agreement | **Tested** by [differential comparisons](../../generated/snek_zstd/tests/), [`snek js` web tests](../../mir2llvm/tests/web.rs), and [interpreter cases](mir/cases.txt) |
<!-- /proven -->

[Decode](src/decode.rt) accepts RFC 8878 raw, RLE and compressed blocks including 1- and 4-stream Huffman literals, FSE tables and repeat offsets. It checks the frame size, window distances, optional low 32 bits of XXH64 (hashed incrementally in 32-byte stripes while each block is hot in cache), and refuses windows above 128 MiB (`Error::Limit`). The caller provides one output buffer and a total byte limit across concatenated and skippable frames. No allocation depends on the frame header. Nonzero dictionary IDs (1-, 2-, or 4-byte) are refused fail-closed (`Error::Dictionary`).

For incremental input, call `Decoder::start` with a header and then `block` with each complete block, including any checksum on the last one. Both advance the input slice. On `Truncated` supply more input from the same cursor. The new bytes occupy `buffered_before..buffered_after`. Stage them in a private sink, then call `compact` when space is needed. It hashes any remaining complete XXH64 stripes before discarding them and retains the match window plus at most 31 bytes. Call `decoder_scratch_size(window)` (`window + 31 + min(window, 131072)` with checked arithmetic, capped at the total output limit) before allocating: 65,567 bytes for a 32 KiB window, or 1,179,679 bytes (~1.125 MiB) for a 1 MiB window. `Ok(Some(length))` gives the total frame length. Discard all staged output on failure and charge each completed frame against the remaining budget.

[Encode](src/encode.rt) writes a single checksummed frame into caller memory using a caller-owned `scratch` slice sized by `encode_scratch_size(input_len, level)` (up to 1,048,592 bytes at level 3 for inputs > 128 KiB) and an output buffer sized by `encode_bound(input_len)` (`input_len + 18 + 3 * blocks` for 128 KiB blocks, using checked arithmetic). Levels 1–3 vary the LZ77 hash table size, search stride, and insertions over a dynamic cross-block sliding window up to 1 MiB (32 KiB to 1 MiB, window descriptor byte `40` to `80`). Each 128 KiB block chooses the smallest of RLE, raw, treeless Huffman reuse, and fresh 1-/4-stream canonical Huffman literals ([`huf_enc.rt`](src/huf_enc.rt), with FSE-compressed or direct 4-bit weights) alongside predefined sequence tables, falling back to a raw or RLE block when smaller. Both directions also require bounded stack space for fixed scratch arrays (`lit_scratch` is 128 KiB in `decode`, keeping `Decoder` ~16.6 KiB). The proof covers neither machine stack capacity, compression ratio, round trips, C interoperability, nor LLVM lowering.

For browser and JS runtimes (`snek js snek_zstd`), the `-Oz` bundle is 59,752 bytes raw (22,489 bytes gzipped) for `index.wasm`, 32,125 bytes (8,397 gzipped) for `index.mjs`, and 5,006 bytes (1,706 gzipped) for `shared.mjs` (32,592 bytes loaded gzipped).

## Bundle benchmark

### Native `mir2llvm` on ARM64 Linux (current)

Measured on a shared ARM64 Linux host (`azure-arm`, Neoverse-V3) via `mir2llvm` (`--target linux-arm64 --facts all`, `opt -passes="default<O3>"`, `llc -O3`) against C `libzstd` 1.6.0 across 5 alternating runs inside `quest gate`, verifying exact decoded bytes and C `libzstd` decoding our encoded frames through EOF outside timing. Spread shows `[min..max]` across the 5 runs on the shared host.

| Input | Codec | Decode median (spread) ms | Decode MiB/s | vs C | Encode median (spread) ms | Encode MiB/s | Encoded bytes | Size vs C |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Compiler (`rattle.hosted.json`) | `mir2llvm` (baseline decode) | 219.06 `[216.89..220.22]` | 727.8 | 2.434× | — | — | 42,816,799 (pre-Huffman) | 1.982× |
| Compiler (`rattle.hosted.json`) | `mir2llvm` (current, lvl 3) | **127.98** `[127.65..128.58]` | 1,245.6 | **1.419×** | 807.21 `[803.56..809.52]` | 197.5 | **30,625,329** | **1.417×** |
| Compiler (`rattle.hosted.json`) | C `libzstd` 1.6.0 (lvl 3) | 90.21 `[90.05..117.18]` | 1,767.3 | 1.000× | 295.09 `[293.88..302.42]` | 540.2 | 21,608,191 | 1.000× |
| stdlib (`stdlib.tar.zst`) | `mir2llvm` (baseline decode) | 3,812.19 `[3,800.42..3,842.08]` | 804.7 | 2.828× | — | — | 883,383,619 (pre-Huffman) | 1.872× |
| stdlib (`stdlib.tar.zst`) | `mir2llvm` (current, lvl 3) | **1,856.31** `[1,833.93..3,856.51]` | 1,652.6 | **1.378×** | 12,106.57 `[12,101.59..12,187.58]` | 253.4 | **559,558,395** | **1.186×** |
| stdlib (`stdlib.tar.zst`) | C `libzstd` 1.6.0 (lvl 3) | 1,347.43 `[1,344.62..1,745.96]` | 2,276.7 | 1.000× | 4,775.14 `[4,750.67..5,048.49]` | 642.4 | 471,822,021 | 1.000× |

On ARM64 `mir2llvm`, decode improved **1.71×** on `rattle.hosted.json` (219.06 → 127.98 ms, **1.419× C**) and **2.05×** on `stdlib.tar.zst` (3,812.19 → 1,856.31 ms, **1.378× C**; an uncontended 5-run decode-only check measured 1,837.68 ms `[1,832.47..1,919.93]`, 1,669.3 MiB/s, **1.322× C**), well below the 2× threshold. Huffman literals and 1 MiB cross-block matching cut encoded size by **12.2 MB (−28.5%)** on `rattle.hosted.json` and **323.8 MB (−36.7%)** on `stdlib.tar.zst` (1.186× C). Native `mir2llvm` x86-64 timing on `azure-x64` was not measured because the host remained saturated behind multi-hour proof queues (`quest gate` load 127–145, 9 jobs waiting ahead); `linux-x64` IR emission and `mir2llvm-tv` SMT validation (324 validated, 1 unreached, 0 failed) both passed.

### Historical `mir2rs` Swole baseline on x86-64 Linux (pre-hardening)

Before Huffman literals, cross-block matching, and decode hot-path optimization, the [Swole benchmark](../../generated/snek_zstd/benches/bundle.rs) compared release-mode `mir2rs` against C `libzstd` 1.6.0 and `ruzstd` 0.9.1 on x86-64 Linux (AMD Ryzen 9 9950X, 9 decode samples on stdlib, 3 samples elsewhere):

| Input | Codec | Decode ms | Encode ms | Encoded bytes |
|---|---|---:|---:|---:|
| Compiler | Rattle (`mir2rs`, pre-opt) | 233.4 | 594.2 | 42,816,799 |
| Compiler | libzstd | 134.8 | 298.3 | 21,797,409 |
| Compiler | ruzstd | 284.7 | 1,033.8 | 38,387,937 |
| stdlib | Rattle (`mir2rs`, pre-opt) | 2,943 | 7,148 | 883,383,619 |
| stdlib | libzstd | 1,410 | 4,183 | 476,825,229 |
| stdlib | ruzstd | 3,363 | 15,159 | 812,395,835 |

### Reproduce

- `just packages` exports the pinned compiler CLI MIR to `.tmp/packages/rattle.hosted.json` (167,163,357 bytes, SHA-256 `c1e73d2642b2192421aeb97717d4860b11ed186e67105ebe9580306598277a0f`). Setup packs it like [the store](../../snek/src/mir.rs), using `libzstd` at level 3. This is a hosted export with no compiler proof.
- Download the [pinned stdlib](https://mir.moq.dev/stdlib-852cb01cb44b8a28d4e028cf26ba80158e66c068c591477698773abb26357c47.tar.zst) as `.tmp/stdlib.tar.zst` and verify its SHA-256 against the filename before running. It expands from 476,784,419 to 3,216,670,720 bytes.

From the repository root in `nix develop .#bench` use Swole's sample protocol for `mir2rs` (setup and reference comparison run outside each sample):

```bash
binary=$(quest gate cargo bench -p snek_zstd --bench bundle --no-run --message-format=json |
  jq -r 'select(.executable != null) | .executable')
samples() {
  for name in rattle_decode c_decode rust_decode rattle_encode c_encode rust_encode; do
    echo "$name"
    iterations=5
    printf '1\n%.0s' $(seq "$iterations") | SWOLE_VERSION=0.2.0 SWOLE_TIME=1 \
      SWOLE_BENCH="generated/snek_zstd/benches/bundle.rs::$name" "$binary" || return 1
  done
}
export -f samples
export binary
quest gate --cpus 1 --memory 1G env SNEK_ZSTD_PACKAGE="$PWD/.tmp/packages/rattle.hosted.json" bash -c samples
quest gate --cpus 1 --memory 10G env SNEK_ZSTD_FRAME="$PWD/.tmp/stdlib.tar.zst" SNEK_ZSTD_SIZE=3216670720 bash -c samples
```
