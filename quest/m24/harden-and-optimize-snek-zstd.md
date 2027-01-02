# [M] Harden and optimize proven pure-Rattle snek_zstd (totality, Huffman/cross-block ratio, native decode speed, and multi-target coverage)

## Goal

Harden and optimize [`rattle/snek_zstd`](/rattle/snek_zstd) (initial implementation landed in [PR #981](https://github.com/kixel-ai/snek/pull/981)) as standalone Wave 1 hardening so both `snek`'s `.rpkg.zst` store ([`rattle-snek-cli-proving-and-store.md`](/quest/m24/rattle-snek-cli-proving-and-store.md)) and external `[external.snek_zstd]` consumers (`moq-dev/metrics`) can retire `libzstd` FFI cleanly:

1. **Prove termination (`#![total]`) and lock `proofs/Guarantee.antt`:** add `#![total]` to [`rattle/snek_zstd/src/lib.rt`](/rattle/snek_zstd/src/lib.rt#L1-L13) and replace the stub [`rattle/snek_zstd/proofs/Guarantee.antt`](/rattle/snek_zstd/proofs/Guarantee.antt#L1-L2) with formal regression-lock theorems asserting `allowances ≡ [("", no_more)]`, `may_panic = false`, and `total = true` (matching [`rattle/snek_json/proofs/Guarantee.antt`](/rattle/snek_json/proofs/Guarantee.antt#L1-L16) and [`harden-snek-json-and-toml.md`](/quest/m24/harden-snek-json-and-toml.md)). Keep the stronger zero-heap `("", no_more)` caller-buffer core ([`specs/Allows.antt`](/rattle/snek_zstd/specs/Allows.antt#L1-L8)) rather than widening to `fallible_allocations`, and retain fail-closed `Error::Dictionary` refusal of nonzero dictionary IDs ([`src/decode.rt:45-47`](/rattle/snek_zstd/src/decode.rt#L45-L47)).
2. **Close the ~2× encoded-size gap:** add Huffman literal encoding and cross-block match history over a larger sliding window in [`rattle/snek_zstd/src/encode.rt`](/rattle/snek_zstd/src/encode.rt#L168-L278) (replacing independent 32 KiB raw-literal blocks and the hardcoded 32 KiB window descriptor byte `40` + `u16` match table) to close the measured ~2× bloat vs `libzstd` level 3 ([`rattle/snek_zstd/README.md`](/rattle/snek_zstd/README.md#bundle-benchmark), lines 27–33: 42.8 MB vs 21.8 MB on `rattle.hosted.json`, 883 MB vs 477 MB on the stdlib bundle).
3. **Profile and optimize native `mir2llvm` decode & encode toward C/hardware parity:** measure `mir2llvm` (x86-64 and ARM64) and `mir2rs` throughput against `libzstd`, optimize pure-Rattle hot paths (bitstream refill, FSE/Huffman table dispatch, match copy, XXH64 striping) to close the measured 2.09× stdlib decode gap ([`rattle/snek_zstd/README.md`](/rattle/snek_zstd/README.md#bundle-benchmark), lines 27–36) below the 2× threshold and toward hardware/C parity across x86-64 and ARM64.
4. **Ensure durable multi-target and `wasm32` coverage:** verify `mir2llvm-tv` (`native` + `wasm32`), `snek js` (`wasm32`) encode/decode roundtrips and negative controls, and native `mir2llvm` x86-64/ARM64 checks — plus `[rs] targets = ["host", "asan", "wasm32", "armv7"]` in [`rattle/snek_zstd/snek.toml`](/rattle/snek_zstd/snek.toml#L1-L11) if `generated/snek_zstd` is still in-tree — so `moq-dev/metrics` can drop `libzstd` and `node:zlib` fallbacks cleanly and coverage survives Wave 1 harness retirement.

Non-goals: implementing RFC 8878 §5 trained external dictionaries (nonzero dictionary IDs remain refused fail-closed via `Error::Dictionary`), widening `Allows.antt` from `no_more` to heap allocation (callers supply scratch buffers from documented size formulas), adding C/FFI `libzstd` paths inside `rattle/snek_zstd`, or retiring `generated/snek_zstd` here (owned by [`retire-m24-generated-differential-harnesses.md`](/quest/m24/retire-m24-generated-differential-harnesses.md), which may land either before or after this quest).

## Plan

Verified baseline on `main`:
- [`rattle/snek_zstd/src/lib.rt:2`](/rattle/snek_zstd/src/lib.rt#L2) sets `#![never_panics]` without `#![total]`, [`rattle/snek_zstd/specs/Allows.antt:1-8`](/rattle/snek_zstd/specs/Allows.antt#L1-L8) proves `allowances = [ ("", no_more) ]`, and [`rattle/snek_zstd/proofs/Guarantee.antt:1-2`](/rattle/snek_zstd/proofs/Guarantee.antt#L1-L2) only re-exports `default_tactic` without locking `confined`, `never_panics`, or `total`.
- [`rattle/snek_zstd/src/encode.rt:168-221`](/rattle/snek_zstd/src/encode.rt#L168-L221) packs independent 32 KiB blocks with raw literals, predefined sequence tables, and `u16` hash-table positions (`links = [0u16; 16384]` at line 169), while [`encode.rt:257-258`](/rattle/snek_zstd/src/encode.rt#L257-L258) hardcodes frame window descriptor byte `40` (32 KiB), yielding 42,816,799 B vs 21,797,409 B (`libzstd` -3) on `rattle.hosted.json` and 883,383,619 B vs 476,825,229 B on the stdlib bundle ([`rattle/snek_zstd/README.md`](/rattle/snek_zstd/README.md#bundle-benchmark), lines 27–33).
- `mir2rs` x86-64 decode ran at 1.73× C (`233.4 ms` vs `134.8 ms`) on `rattle.hosted.json` and **2.09× C** (`2,943 ms` vs `1,410 ms`) on the stdlib bundle ([`rattle/snek_zstd/README.md`](/rattle/snek_zstd/README.md#bundle-benchmark), lines 27–36), with no native `mir2llvm` x86-64 or ARM64 benchmark recorded yet.
- [`rattle/snek_zstd/snek.toml:4`](/rattle/snek_zstd/snek.toml#L4) limits `[rs] targets = ["host"]`; [`mir2llvm-tv/coverage.toml:1109-1112`](/mir2llvm-tv/coverage.toml#L1109-L1112) already registers `rattle/snek_zstd` for native and `wasm32` SMT validation.

Implementation steps:

1. **Prove `#![total]` and lock `proofs/Guarantee.antt`:**
   - Add `#![total]` to `rattle/snek_zstd/src/lib.rt`, adding explicit termination measures on all decode, encode, FSE, Huffman, and LZ77 loops.
   - Strengthen `rattle/snek_zstd/proofs/Guarantee.antt` to formally lock `allowances ≡ [("", no_more)]`, `may_panic = false`, and `total = true` so future edits cannot silently introduce heap allocations, panics, or unbounded loops.
   - Preserve fail-closed `Error::Dictionary` refusal of nonzero dictionary IDs (`src/decode.rt:45-47`) and caller-owned output/window bounds.
2. **Add Huffman literal encoding and cross-block match history over a larger window (`src/encode.rt`):**
   - Implement canonical Huffman weight computation, compressed-weight header emission, and 1-stream/4-stream literal encoding (falling back cleanly to raw or RLE literals per block when smaller, with repeat-tree reuse across blocks where beneficial) strictly within caller/stack buffers under `no_more`.
   - Raise the frame window descriptor past the hardcoded 32 KiB byte `40` ([`encode.rt:257-258`](/rattle/snek_zstd/src/encode.rt#L257-L258)) to a level-appropriate sliding window (targeting ≥256 KiB–1 MiB at level 3, e.g. 1 MiB / window descriptor byte `80` with `u32` hash-table positions replacing `[0u16; 16384]` at line 169), maintaining cross-block match history and repeat-offset tracking instead of resetting every 32 KiB.
   - Keep stack usage bounded under `no_more`: pass any large encoder hash/scratch table through a caller-owned scratch buffer (with an explicit documented scratch-size helper, rather than blowing machine stack limits), update the documented worst-case encoded-length bound with checked arithmetic, and document the streaming decoder scratch-buffer impact in [`rattle/snek_zstd/README.md`](/rattle/snek_zstd/README.md) (`window + 31 + min(window, 131072)` — e.g. ~1.125 MiB for a 1 MiB window vs 64 KiB for 32 KiB).
   - Verify encoded frames decode cleanly through both `snek_zstd::decode` and C `libzstd` through EOF on `rattle.hosted.json`, the stdlib bundle, and adversarial/incompressible inputs, closing the ~2× encoded-size gap.
3. **Profile and optimize native `mir2llvm` x86-64 & ARM64 decode and encode:**
   - Establish reproducible native `mir2llvm` x86-64 and ARM64 baselines alongside `mir2rs` (if `generated/snek_zstd` is still in-tree) and C `libzstd` on `rattle.hosted.json` and the stdlib bundle using `swole bench` / `swole sim`.
   - Compute hardware limits (cycles/byte for bitstream refill, FSE/Huffman table lookup, match copy, and XXH64 striping), profile bottlenecks, and iterate on pure-Rattle hot paths keeping only measured gains until stdlib decode beats the 2× C threshold and approaches hardware/C parity on both x86-64 and ARM64.
   - Record updated decode/encode latency, encoded bytes, and reproduction commands in [`rattle/snek_zstd/README.md`](/rattle/snek_zstd/README.md).
4. **Ensure durable multi-target and `wasm32`/`snek js` coverage:**
   - Add a durable `snek js` (`wasm32`) roundtrip and negative-control check (including zip-bomb `max_output_bytes` refusal and nonzero dictionary ID refusal) alongside `mir2llvm-tv` (`native` + `wasm32`) so 32-bit/WASM coverage does not depend on `generated/snek_zstd`.
   - If `generated/snek_zstd` has not yet been retired by [`retire-m24-generated-differential-harnesses.md`](/quest/m24/retire-m24-generated-differential-harnesses.md), also widen [`rattle/snek_zstd/snek.toml`](/rattle/snek_zstd/snek.toml) `[rs] targets` to `["host", "asan", "wasm32", "armv7"]` (if `generated/snek_zstd` has already been retired onto the native runner, run native `mir2llvm` ASan + `snek js` `wasm32` + `mir2llvm-tv` `wasm32` directly and run interop/benchmarks through the native runner instead).
   - Confirm clean `[external.snek_zstd]` consumption ergonomics (zero foreign dependencies, documented scratch-size helpers) for `moq-dev/metrics`.
5. **Refresh MIR & verify (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** re-prove `rattle/snek_zstd` (`just mir --upload snek_zstd`) with `#![never_panics]`, `#![total]`, `Allows.antt` (`no_more`), and locked `Guarantee.antt`.
   - **SMT-validated (`mir2llvm-tv`):** validate `rattle/snek_zstd` across all configured native targets and `wasm32` (`mir2llvm-tv/coverage.toml`), keeping unreached lists minimal.
   - **Tested only:** differential interoperability and negative-control suites against C `libzstd` and `ruzstd` (truncated frames, corrupt checksums, oversized windows / zip-bomb `Limit`, nonzero dictionary IDs `Dictionary`, incompressible and highly repetitive inputs), interpreter agreement (`mir/cases.txt`), `snek js` `wasm32` check, `snek test` (`host`, `asan`, `wasm32`, `armv7` while `generated/snek_zstd` exists, or native ASan + `snek js` after harness retirement), native `mir2llvm` x86-64 + ARM64 benchmarks, `just fix`, `just docs`, and `nix develop --command quest gate just ci`.

## Closes

- [Provide a shared proven pure-Rattle RFC 8878 Zstandard codec crate (retiring libzstd FFI)](https://github.com/kixel-ai/snek/issues/939)

## Related

- [PR #981](https://github.com/kixel-ai/snek/pull/981) - landed initial `rattle/snek_zstd` and `rattle/snek_archive`
- [Prove termination (#![total]), add TOML limits/spans, and tighten JSON escapes in snek_json and snek_toml](/quest/m24/harden-snek-json-and-toml.md) - sibling Wave 1 hardening quest
- [Build native-Rattle snek CLI core (proving, store, toolchain, sandbox)](/quest/m24/rattle-snek-cli-proving-and-store.md) - `.rpkg.zst` package-store consumer
- [Retire Wave 1 m24 generated/ differential harnesses onto native Rattle runners](/quest/m24/retire-m24-generated-differential-harnesses.md) - migrates `generated/snek_zstd` onto native runners once Wave 0 + Wave 1 land

## Hosts

- linux - proves `#![total]` + `Guarantee.antt`, runs `mir2llvm-tv`, benchmarks native `mir2llvm` x86-64 + ARM64 decode/encode, runs `asan`/`wasm32`/`armv7` + `snek js`, and runs `just ci`
- x86_64
- aarch64
