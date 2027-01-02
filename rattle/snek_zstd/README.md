# Bounded zstd frames

<!-- proven -->
| Claim | How we know |
|---|---|
| `snek_zstd` is memory-safe and panic-free, with no system calls, heap allocation, waits or wakes. On success `decode` returns a length bounded by both `max_output_bytes` and the destination length. | **Proven** by Rattle for 64-bit MIR with [no allowances](specs/Allows.antt) and [no foreign contracts](proofs/Guarantee.antt) |
| The covered functions translate to equivalent pre-`opt` LLVM IR for all configured native targets and wasm32. | **Validated** by `mir2llvm-tv` with SMT, subject to the [coverage list](../../mir2llvm-tv/coverage.toml) |
| Frame semantics, checksums, output limits, interoperability and interpreter agreement | **Tested** by [differential comparisons](../../generated/snek_zstd/tests/) and [interpreter cases](mir/cases.txt) |
<!-- /proven -->

[Decode](src/decode.rt) accepts RFC 8878 raw, RLE and compressed blocks including Huffman literals, FSE tables and repeat offsets. It checks the frame size, window distances and optional low 32 bits of XXH64. The caller provides one output buffer and a total byte limit across concatenated and skippable frames. No allocation depends on the frame header. Nonzero dictionary IDs are refused.

For incremental input, call `Decoder::start` with a header and then `block` with each complete block, including any checksum on the last one. Both advance the input slice. On `Truncated` supply more input from the same cursor. The new bytes occupy `buffered_before..buffered_after`. Stage them in a private sink, then call `compact` when space is needed. It hashes complete XXH64 stripes before discarding them and retains the match window plus at most 31 bytes. A scratch buffer of `window + 31 + min(window, 131072)` bytes suffices, capped at the total output limit. Check the sum and reject oversized windows before allocating. `Ok(Some(length))` gives the total frame length. Discard all staged output on failure and charge each completed frame against the remaining budget.

[Encode](src/encode.rt) writes a single checksummed frame into caller memory. Levels 1–3 vary the greedy LZ77 search stride, table size and insertions. Independent 32 KiB blocks use raw literals and predefined sequence tables, or verbatim data when that is smaller. For an input of length `n`, `n + 24 + 3 * (n / 32768)` bytes suffice, using checked arithmetic and integer division. Both directions also require stack space for fixed scratch arrays. The proof covers neither machine stack capacity nor compression ratio. No Rust consumer uses this crate yet.

## Bundle benchmark

The [Swole benchmark](../../generated/snek_zstd/benches/bundle.rs) compares the release-mode `mir2rs` translation with C libzstd 1.6.0 through `zstd` and Rust `ruzstd` 0.9.1. Each sample includes allocating the destination. Setup reads the frame and obtains reference bytes outside timing. After each sample the harness compares all bytes, decoding encoded frames with libzstd through EOF. Level 3 for Rattle and C, Fastest for ruzstd. These measurements concern the translated Rust code on x86-64 Linux, AMD Ryzen 9 9950X.

Median elapsed milliseconds with encoded size in bytes. Each Swole sample runs one complete operation. The first three stdlib decode samples were close to the 2× decision threshold, so all three decoders ran six more samples for a total of nine each. All other rows use three samples per operation.

| Input | Codec | Decode ms | Encode ms | Encoded bytes |
|---|---|---:|---:|---:|
| Compiler | Rattle | 233.4 | 594.2 | 42,816,799 |
| Compiler | libzstd | 134.8 | 298.3 | 21,797,409 |
| Compiler | ruzstd | 284.7 | 1,033.8 | 38,387,937 |
| stdlib | Rattle | 2,943 | 7,148 | 883,383,619 |
| stdlib | libzstd | 1,410 | 4,183 | 476,825,229 |
| stdlib | ruzstd | 3,363 | 15,159 | 812,395,835 |

The CLI package took 1.73× the C decode time. The bundle took **2.09×** (Rattle 2.899–3.138 s, C 1.395–1.506 s), above the 2× target. Keep the pure implementation for packages. Its simpler encoder costs about 21 MB on the compiler package compared with C. Consider Huffman literals and matching across blocks if that cost matters at cutover. Allow optional hosted libzstd for large bundles when integrating the CLI, especially for packing where it also saves 407 MB per bundle. No C path or dependency is part of the Rattle library.

### Reproduce

- `just packages` exports the pinned compiler CLI MIR to `.tmp/packages/rattle.hosted.json` (167,163,357 bytes, SHA-256 `c1e73d2642b2192421aeb97717d4860b11ed186e67105ebe9580306598277a0f`). Setup packs it like [the store](../../snek/src/mir.rs), using `zstd::encode_all` at level 3 for a 21,797,409-byte `.rpkg.zst` frame. This is a hosted export with no compiler proof.
- Download the [pinned stdlib](https://mir.moq.dev/stdlib-852cb01cb44b8a28d4e028cf26ba80158e66c068c591477698773abb26357c47.tar.zst) as `.tmp/stdlib.tar.zst` and verify its SHA-256 against the filename before running. It expands from 476,784,419 to 3,216,670,720 bytes.

From the repository root in `nix develop .#bench` use Swole's sample protocol. The setup and reference comparison run outside each sample.

```bash
binary=$(quest gate cargo bench -p snek_zstd --bench bundle --no-run --message-format=json |
  jq -r 'select(.executable != null) | .executable')
samples() {
  for name in rattle_decode c_decode rust_decode rattle_encode c_encode rust_encode; do
    echo "$name"
    iterations=3
    if [[ -n "$SNEK_ZSTD_FRAME" && "$name" == *_decode ]]; then iterations=9; fi
    printf '1\n%.0s' $(seq "$iterations") | SWOLE_VERSION=0.2.0 SWOLE_TIME=1 \
      SWOLE_BENCH="generated/snek_zstd/benches/bundle.rs::$name" "$binary" || return 1
  done
}
export -f samples
export binary
quest gate --cpus 1 --memory 1G env SNEK_ZSTD_PACKAGE="$PWD/.tmp/packages/rattle.hosted.json" bash -c samples
quest gate --cpus 1 --memory 10G env SNEK_ZSTD_FRAME="$PWD/.tmp/stdlib.tar.zst" SNEK_ZSTD_SIZE=3216670720 bash -c samples
```
