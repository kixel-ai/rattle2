# [S] Emit Type 0 on backward timestamps and avoid Type 3 after Type 0 in kodecs_rtmp_wire serializer

## Goal

Update `Encoder::compress` in [`rattle/kodecs_rtmp_wire/src/serializer.rt`](/rattle/kodecs_rtmp_wire/src/serializer.rt) to stay in lockstep with `moq-dev/kodecs`'s `kodecs-rtmp` timestamp-conformance fix: emit Type 0 (`FULL`) whenever a message's timestamp moves backward relative to the previous message on that chunk stream (instead of wrapping a `+49.7`-day extended delta), and emit Type 2 (`NO_LENGTH`) rather than Type 3 (`EMPTY`) when the previous chunk header on that chunk stream was Type 0 (`FULL`) and `delta != 0`, while keeping the RTMP 1.0 §5.3.1.2.4-compliant decoder in [`rattle/kodecs_rtmp_wire/src/chunk.rt`](/rattle/kodecs_rtmp_wire/src/chunk.rt) unchanged.

Non-goals: changing [`rattle/kodecs_rtmp_wire/src/chunk.rt`](/rattle/kodecs_rtmp_wire/src/chunk.rt) (its decoder already conforms to RTMP 1.0 §5.3.1.2.4), collapsing `parity/kodecs` (owned by [`parity-single-pin`](/quest/m9/parity-single-pin.md)), or graduating `kodecs_rtmp_wire` into `moq-dev/kodecs`.

## Plan

Implementation:

- **Update [`rattle/kodecs_rtmp_wire/src/serializer.rt`](/rattle/kodecs_rtmp_wire/src/serializer.rt) (keeping [`chunk.rt`](/rattle/kodecs_rtmp_wire/src/chunk.rt) unchanged):**
  - Track per-CSID whether the previous chunk header on `slot` was Type 0 (`FULL`) alongside `previous: [Option<Header>; 5]` (or inside a small per-slot struct in `Encoder`, preserving `Encoder`'s existing `#[derive(Drop)]` and `chunk` ghost invariant).
  - In `Encoder::compress`:
    1. Return `(FULL, full)` whenever `timestamp < previous.timestamp` (replacing the backward-wrapping `timestamp.wrapping_sub(previous.timestamp)` fallback to Type 1/2).
    2. When `kind == previous.kind && full.length == previous.length`, emit `(NO_LENGTH, header)` (Type 2) instead of `(EMPTY, header)` (Type 3) when the previous chunk on `slot` was `FULL` and `delta != 0`.
  - Match `moq-dev/kodecs`'s landed `kodecs-rtmp/src/chunk_io/serializer.rs` behavior exactly so differential parity stays bit-exact.
- **Prove, update pin, and refresh fixtures/MIR:**
  - Advance the `kodecs.parsers` pin in [`snek.toml`](/snek.toml) (and the tracked blob hash in [`rattle/kodecs_rtmp_wire/snek.toml`](/rattle/kodecs_rtmp_wire/snek.toml), checking `just drift` for all crates sharing `kodecs.parsers` or scoping cleanly if other crates also moved).
  - Add deterministic unit/regression cases covering backward timestamps (`1000 -> 967` and resetting a sequence header to `0` -> Type 0 `FULL`) and Type 0 at `ts = 20` followed by an equal-size message at `ts = 40` (-> Type 2 `NO_LENGTH`, not Type 3 `EMPTY`).
  - Re-record cases (`just record kodecs_rtmp_wire`), prove and upload MIR on x86-64 Linux (`just mir --upload kodecs_rtmp_wire`), and run `just parity kodecs_rtmp_wire` and `just ci`.
- **Verification (proven vs tested):**
  - **Proven:** `#![never_panics]` / `#![total]` and `Encoder` contracts in `rattle/kodecs_rtmp_wire` at 64-bit Rattle MIR via `just mir --upload kodecs_rtmp_wire`. **Tested only:** `mir2rs` translation, deterministic serializer cases, and `just parity kodecs_rtmp_wire` against `moq-dev/kodecs`.

## Waiting

- moq-dev/kodecs: land `kodecs-rtmp`'s chunk timestamp conformance fix (planned in [moq-dev/kodecs#584](https://github.com/moq-dev/kodecs/pull/584) as `quest/m1/rtmp-chunk-timestamp-conformance.md`) first so `kodecs.parsers` and `parity/kodecs` update in lockstep with `rattle/kodecs_rtmp_wire`; check commits on `kodecs-rtmp/src/chunk_io/serializer.rs` in `moq-dev/kodecs`.

## Closes

- [#381](https://github.com/kixel-ai/rattle2/issues/381)

## Related

- [Unify oracle upstream pins and collapse parity/* into parity/moq and parity/kodecs](/quest/m9/parity-single-pin.md) - later collapses `parity/*` harnesses and pins

## Hosts

- linux - proving `kodecs_rtmp_wire`, running `just record`, and uploading MIR require Rattle on x86-64 Linux
- x86_64
