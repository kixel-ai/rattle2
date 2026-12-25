# [S] Unescape bounded prefix with retry in kodecs_h265::Parser::parse_slice

## Goal

`kodecs_h265::Parser::parse_slice` allocates strictly in proportion to the slice header and does header-proportional work on normal slices — using bounded-prefix unescape-and-retry plus a zero-allocation raw tail scan rather than adding a second streaming EBSP `BitReader` API. Exact answer and error equivalence with full-slice unescaping holds on all payloads `<= MAX_BYTES` (`0x1000_0000`, 256 MiB); on payloads `> MAX_BYTES`, `MAX_BYTES` bounds the unescaped header prefix rather than scanning a >256 MiB slice body just to return `ParseError::Budget` before PPS/header parsing. On hostile all-zero (`00` / `00 00 03`) slice bodies, allocation remains bounded by the header while read-only tail scanning is worst-case O(N).

Non-goals: `kodecs_h264` (deliberately refuses damage anywhere in the slice); eliminating `SliceHeader`'s own `Vec` allocations; adding a second streaming `BitReader` API in `rattle/rbsp`.

## Plan

Settled decisions:
- Maintainer (2026-12-25): ✅ plan bounded-prefix unescape-and-retry in kodecs_h265 (departing from draft moq-dev/kodecs#547's streaming EBSP BitReader wording) so parse_slice does work and allocates in proportion to the header without adding a second reader API (rejected: streaming EBSP BitReader [M] in rattle/rbsp; closing to defer to moq-dev/kodecs after #539).

Implementation:
- **Bounded-prefix unescape-and-retry in [`rattle/kodecs_h265/src/parser.rt`](/rattle/kodecs_h265/src/parser.rt) (`Parser::parse_slice`):**
  - Replace the full-payload `unescape(nalu.payload())` call with a bounded-prefix loop starting from a small initial prefix (e.g., `256` bytes clamped to `payload.len().min(MAX_BYTES)`, following the bounded-prefix precedent in [`rattle/mux_sets/src/sets.rt`](/rattle/mux_sets/src/sets.rt) and [`rattle/mux_sets/src/records.rt`](/rattle/mux_sets/src/records.rt)) and calling `rbsp::escape::unescape(&payload[..limit])`.
  - Cap `limit` at `rbsp::bits::MAX_BYTES` (`0x1000_0000`, 256 MiB). Exact equivalence with full-slice unescaping holds on all payloads `<= MAX_BYTES`. On payloads `> MAX_BYTES` (when `Parser::max_bytes > MAX_BYTES`), `parse_slice` no longer scans the full slice body just to trigger `BitReader::new`'s `ParseError::Budget` before PPS/header parsing; `MAX_BYTES` bounds the unescaped header prefix instead (if header parsing still hits `ParseError::Eof` at `limit == MAX_BYTES < payload.len()` with `valid == true`, return `ParseError::Budget`).
  - Rely on [`rattle/rbsp/src/escape.rt`](/rattle/rbsp/src/escape.rt)'s prefix property: because `unescape` always emits `00 00` before inspecting the third/fourth byte and only strips `03`, `unescape(&payload[..limit]).0` is always a prefix of `unescape(payload).0` (and identical to it when `valid == false` or `limit == payload.len()`), including when `00 00 03` straddles `limit`.
  - Read `id` and call `self.refresh(id)?` once (growing `limit` only if `ahead` returns `ParseError::Eof` on a cut prefix with `valid == true`), then run `SliceHeader::read(&mut r, nalu, id, &named.sps, &stored.pps)`.
  - While `limit < payload.len().min(MAX_BYTES)` and `unescape` returned `valid == true`, grow `limit` (doubling, clamped to `payload.len().min(MAX_BYTES)`) and retry only on `Err(ParseError::Eof)`. This handles variable-length headers (such as `entry_point_offset_minus1` in [`rattle/kodecs_h265/src/slice.rt`](/rattle/kodecs_h265/src/slice.rt) and slice-header extensions).
  - Return immediately without retrying on any non-`Eof` error (`Invalid`, `Range`, `Golomb`, `Fit`, `Unsupported`, `MissingPps`, `MissingSps`), or once `limit == payload.len()` or `valid == false`. Keep `nal::escapes_before(nalu.payload(), r.position() / 8)` as-is (it already stops at `r.position() / 8`).
  - **Zero-allocation `has_more()` tail scan:** Once `SliceHeader::read` succeeds, if `r.has_more()` is already `true` on the prefix, return `Ok(header)`; if `limit == payload.len()` or `valid == false`, return `Err(ParseError::Invalid("slice segment header without slice data"))`. Otherwise (`!r.has_more()`, `limit < payload.len()`, `valid == true`), do NOT grow `limit` and re-unescape (a hostile multi-MB run of `00 00 03` zero bytes would otherwise allocate for the whole slice). Instead, run a zero-allocation read-only scan over `nalu.payload()[limit..]` carrying the boundary escape state from `payload[..limit]` (trailing zero-run count `0..=2` and whether `payload[..limit]` ended by stripping `03` so the next byte must be `<= 3`):
    - Skip valid `00 00 03` escape bytes; stop and return `false` on any invalid escape sequence (`00 00 [00..=02]` or `00 00 03 [>=04]`) or end of payload.
    - Preserve [`BitReader::has_more`](/rattle/rbsp/src/bits.rt)'s skip-first-bit rule: if `!r.has_bits()` (header ended on the exact prefix byte boundary), the first unescaped tail byte returns `true` only if `byte & 0x7f != 0` (otherwise continue); once past that first bit (including whenever `r.has_bits()` was already `true`), stop and return `true` on the first non-zero unescaped byte.
    - Keeps memory strictly proportional to the header even on hostile zero runs and takes O(1) extra time on normal slices (worst-case O(N) read-only scan time only on hostile all-zero slice bodies).
- **Tests and proofs:**
  - Add targeted tests in [`generated/kodecs_h265/tests/`](/generated/kodecs_h265/tests) (and `rattle/kodecs_h265/src/cases.rt` / `parity/kodecs` as appropriate) checking exact equivalence with full-slice unescaping on payloads `<= MAX_BYTES` across:
    - Large slices (verifying bounded prefix covers normal headers and doubling handles long headers with many `entry_point_offset_minus1` entries or slice-header extensions).
    - Valid `00 00 03 [00..=03]` and forbidden `00 00 00`, `00 00 01`, `00 00 02`, `00 00 03 04` sequences straddling the prefix boundary at every offset (`limit - 3 ..= limit + 1`), including during the raw tail scan.
    - Headers ending near or exactly on `limit` followed by long `00 00 03` zero runs before non-zero slice data (tail scan succeeds without growing the prefix buffer), an `0x80` stop-bit-only byte at the exact prefix boundary followed by zeros (returns `Invalid("slice segment header without slice data")`), and headers genuinely lacking slice data.
  - Re-prove `kodecs_h265` (`just mir kodecs_h265`), upload MIR (`just upload kodecs_h265`), and pass `just ci` including Rattle interpreter parity.
- **Graduation coordination:**
  - If [Retire kodecs_h265 and rbsp shadow ports after kodecs graduation](/quest/m9/graduate/retire-kodecs-h265.md) (`moq-dev/kodecs#539`) moves `kodecs_h265` to `moq-dev/kodecs` before this quest runs, land this change in `moq-dev/kodecs` instead and retire this quest.

## Closes

- [rbsp: add zero-alloc streaming EBSP BitReader for slice-header parsing](https://github.com/kixel-ai/rattle2/issues/290)

## Related

- [Retire kodecs_h265 and rbsp shadow ports after kodecs graduation](/quest/m9/graduate/retire-kodecs-h265.md) - if `moq-dev/kodecs#539` moves `kodecs_h265` first, this work moves to `moq-dev/kodecs`
- [Prove AVX-512 vpcompressb RBSP unescaper for kodecs_h264 and kodecs_h265](/quest/m19/asm-rbsp-unescape.md) - bounded-prefix slice-header unescaping removes the main large H.265 slice input to `rbsp::escape::unescape`

## Hosts

- linux - Rattle proofs run only on x86-64 Linux
- x86_64
