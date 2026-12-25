# [S] Unescape bounded prefix with retry in kodecs_h265::Parser::parse_slice

## Goal

`kodecs_h265::Parser::parse_slice` does work and allocates in proportion to the slice header, not the slice, with the same answers and errors as today — using bounded-prefix unescape-and-retry rather than adding a second streaming EBSP `BitReader` API.

Non-goals: `kodecs_h264` (deliberately refuses damage anywhere in the slice); eliminating `SliceHeader`'s own `Vec` allocations; adding a second streaming `BitReader` API in `rattle/rbsp`.

## Plan

Settled decisions:
- Maintainer (2026-12-25): ✅ plan bounded-prefix unescape-and-retry in kodecs_h265 (departing from draft moq-dev/kodecs#547's streaming EBSP BitReader wording) so parse_slice does work and allocates in proportion to the header without adding a second reader API (rejected: streaming EBSP BitReader [M] in rattle/rbsp; closing to defer to moq-dev/kodecs after #539).

Implementation:
- **Bounded-prefix unescape-and-retry in [`rattle/kodecs_h265/src/parser.rt`](/rattle/kodecs_h265/src/parser.rt) (`Parser::parse_slice`):**
  - Replace the full-payload `unescape(nalu.payload())` call with a bounded-prefix loop starting from a small initial prefix (e.g., `256` bytes clamped to `payload.len()`, following the bounded-prefix precedent in [`rattle/mux_sets/src/sets.rt`](/rattle/mux_sets/src/sets.rt) and [`rattle/mux_sets/src/records.rt`](/rattle/mux_sets/src/records.rt)) and calling `rbsp::escape::unescape(&payload[..limit])`.
  - Rely on [`rattle/rbsp/src/escape.rt`](/rattle/rbsp/src/escape.rt)'s prefix property: because `unescape` always emits `00 00` before inspecting the third/fourth byte and only strips `03`, `unescape(&payload[..limit]).0` is always a prefix of `unescape(payload).0` (and identical to it when `valid == false` or `limit == payload.len()`), including when `00 00 03` straddles `limit`.
  - Read `id` and call `self.refresh(id)?` once (growing `limit` only if `ahead` returns `ParseError::Eof` on a cut prefix with `valid == true`), then run `SliceHeader::read(&mut r, nalu, id, &named.sps, &stored.pps)` and check `r.has_more()`.
  - While `limit < payload.len()` and `unescape` returned `valid == true`, grow `limit` (doubling, clamped to `payload.len()`) and retry on either `Err(ParseError::Eof)` or `Ok(_)` with `!r.has_more()`. This handles variable-length headers (such as `entry_point_offset_minus1` in [`rattle/kodecs_h265/src/slice.rt`](/rattle/kodecs_h265/src/slice.rt) and slice-header extensions) and leading zero bytes in slice data after the header without spuriously failing `has_more()`.
  - Return immediately without retrying on any non-`Eof` error (`Invalid`, `Range`, `Golomb`, `Fit`, `Unsupported`, `MissingPps`, `MissingSps`), or once `limit == payload.len()` or `valid == false`, so every answer and error matches full-slice unescaping identically. Keep `nal::escapes_before(nalu.payload(), r.position() / 8)` as-is (it already stops at `r.position() / 8`).
- **Tests and proofs:**
  - Add targeted tests in [`generated/kodecs_h265/tests/`](/generated/kodecs_h265/tests) (and `rattle/kodecs_h265/src/cases.rt` / `parity/kodecs` as appropriate) checking exact equivalence with full-slice unescaping across:
    - Large slices (verifying bounded prefix covers normal headers and doubling handles long headers with many `entry_point_offset_minus1` entries or slice-header extensions).
    - Valid `00 00 03 [00..=03]` and forbidden `00 00 00`, `00 00 01`, `00 00 02`, `00 00 03 04` sequences straddling the prefix boundary at every offset (`limit - 3 ..= limit + 1`).
    - Headers ending near `limit` followed by zero bytes before non-zero slice data (must retry and succeed) versus headers genuinely lacking slice data (must still return `Invalid("slice segment header without slice data")`).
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
