# [S] Adopt 32-bit-portable faithful::next_one sentinel and test Simd::exp_faithful on wasm32

## Goal

Once [`kixel-ai/rattle#147`](https://github.com/kixel-ai/rattle/issues/147) replaces `usize::MAX` in `rattle/library/core/src/num/elementary/faithful.rt` (`next_one`) with a 32-bit-portable bound (`64`), adopt the updated `[rattle].commit` pin in [`snek.toml`](/snek.toml) (batched with the next coordinated 3-platform stdlib rebuild across `x86_64-linux`, `aarch64-linux`, and `aarch64-darwin`, following [`/quest/m12/authenticated-proved-mir-handoff.md`](/quest/m12/authenticated-proved-mir-handoff.md)) and add `f32x8::exp_faithful` regression and parity tests (including bit-exhaustion boundary cases) across 64-bit host, `wasm32`, `wasm32+simd128`, and `mir2llvm -> wasm32`, while preserving `mir2rs` and `mir2llvm`'s fail-closed 32-bit word-range rejections.

Non-goals: running an immediate dedicated 3-platform stdlib rebuild solely for `#147` ahead of other batched fork changes, rewriting or truncating 64-bit `usize` constants in [`mir2rs`](/mir2rs) or [`mir2llvm`](/mir2llvm) (which deliberately fail closed on out-of-range 32-bit `usize`/`isize` literals and switch keys), or proving `core`/`alloc`/`std` for 32-bit targets (tracked in [`kixel-ai/rattle#11`](https://github.com/kixel-ai/rattle/issues/11)).

## Plan

Decided 2026-12-29 (maintainer, `/quest-import` for [`#681`](https://github.com/kixel-ai/snek/issues/681)):
- ✅ File [`kixel-ai/rattle#147`](https://github.com/kixel-ai/rattle/issues/147) (done) and track adoption in this `Waiting` `[S]` quest batched with the next coordinated `[rattle].commit` 3-platform stdlib rebuild (following [`/quest/m12/authenticated-proved-mir-handoff.md`](/quest/m12/authenticated-proved-mir-handoff.md)), adding `wasm32`/`wasm32+simd128` and `mir2llvm -> wasm32` regression tests while keeping fail-closed 32-bit `rt::word` rejection intact (rejected: immediate dedicated 3-platform stdlib rebuild; closing `#681` without a `Waiting` quest; rewriting or truncating `usize::MAX` inside `mir2rs`).

Verified baseline on `main`:
- [`mir2rs/src/ops.rs:395-432`](/mir2rs/src/ops.rs#L395-L432) and [`mir2rs-rt/src/rt.rs:60-74`](/mir2rs-rt/src/rt.rs#L60-L74) emit `const WORD: usize = rt::word(18446744073709551615u64)` so out-of-range 64-bit `usize`/`isize` literals and switch keys intentionally fail closed at compile time on 32-bit targets ([`docs/mir2rs.md#target-layouts`](/docs/mir2rs.md#target-layouts), covered by `switch_keys_must_fit_the_targets_word` in [`mir2rs/tests/runs.rs:1313-1357`](/mir2rs/tests/runs.rs#L1313-L1357)).
- [`mir2llvm/src/code.rs:1098-1116`](/mir2llvm/src/code.rs#L1098-L1116) and [`mir2llvm/src/emit.rs:964-971`](/mir2llvm/src/emit.rs#L964-L971) (`narrowed()`) reject the exact same `18446744073709551615` `usize` constant when lowering to `wasm32`.
- Downstream motivation: [`moq-dev/kodecs#823`](https://github.com/moq-dev/kodecs/pull/823) (`kodecs-aec/src/ns.rt::fade(x: f32x8)` calling `(-x).exp_faithful()`).

Implementation steps:

1. **Adopt the updated `kixel-ai/rattle` pin if not already included in [`/quest/m12/authenticated-proved-mir-handoff.md`](/quest/m12/authenticated-proved-mir-handoff.md) ([`snek.toml:14-35`](/snek.toml#L14-L35)):**
   - Once [`kixel-ai/rattle#147`](https://github.com/kixel-ai/rattle/issues/147) lands on `kixel-ai/rattle` `main`, check whether `[rattle].commit` in [`snek.toml`](/snek.toml#L14-L35) already contains it; only if it does not, bump `[rattle].commit` (batched with other ready queued stdlib changes; if [`kixel-ai/rattle#56`](https://github.com/kixel-ai/rattle/pull/56) is an ancestor, land [`/quest/m21/lower-relaxed-atomics-and-fences.md`](/quest/m21/lower-relaxed-atomics-and-fences.md) first) and rebuild/upload the `x86_64-linux`, `aarch64-linux`, and `aarch64-darwin` stdlib bundles, updating `[rattle.hosts.*]` in [`snek.toml`](/snek.toml) and refreshing committed MIR via `just mir --upload` as needed.

2. **Add `f32x8::exp_faithful` regression and parity coverage across 64-bit and 32-bit/wasm32 backends:**
   - Add an exported Rattle test case (e.g., in [`rattle/wire_simd`](/rattle/wire_simd) or [`rattle/mir2rs_portability`](/rattle/mir2rs_portability) with `test_32bit = true`) exercising `f32x8::exp_faithful` on normal, subnormal, zero, extreme negative/positive, and bit-exhaustion inputs that reach `next_one`'s sentinel return path.
   - Verify translation, compilation, and differential parity against Rattle's interpreter on:
     - 64-bit host (`mir2rs`),
     - `wasm32-wasip1` / `wasm32-unknown-unknown` both scalar and with `-C target-feature=+simd128` (`mir2rs`),
     - `mir2llvm -> wasm32` (confirming `narrowed()` accepts the lowered MIR and Wasm output matches Rattle's interpreter).
   - Keep `switch_keys_must_fit_the_targets_word` in [`mir2rs/tests/runs.rs:1313-1357`](/mir2rs/tests/runs.rs#L1313-L1357) intact (and add a direct `usize::MAX` literal negative check if not already covered) so genuinely non-portable 64-bit `usize` constants still fail closed at compile time on 32-bit targets.

3. **Verification (proven vs tested):**
   - **Proven:** `next_one` and `f32x8::exp_faithful` in `kixel-ai/rattle`'s `core` stdlib and the Rattle test crate are **proven** by Rattle/AnTT on 64-bit MIR.
   - **Tested only:** stdlib bundle adoption, `mir2rs` translation, `mir2llvm -> wasm32` lowering, 32-bit/`wasm32+simd128` compilation and execution, differential parity against Rattle's interpreter, and `just ci`.

## Closes

- [mir2rs: Simd::exp_faithful emits a 64-bit usize sentinel that fails to compile on wasm32](https://github.com/kixel-ai/snek/issues/681)

## Waiting

- kixel-ai/rattle: replace `usize::MAX` with `64` in `rattle/library/core/src/num/elementary/faithful.rt` (`next_one`) and update `rattle/library/core/proofs/Numbers/Elementary/Faithful/Goals.antt` ([`kixel-ai/rattle#147`](https://github.com/kixel-ai/rattle/issues/147)). Check `gh issue view 147 --repo kixel-ai/rattle --json state` and verify `next_one` no longer returns `usize::MAX` on `kixel-ai/rattle` `main`.

## Required

- [Consume authenticated MirFile header and conditional verdict --mir from kixel-ai/rattle](/quest/m12/authenticated-proved-mir-handoff.md) - owns the coordinated `[rattle].commit` bump (includes `#147` if landed by then)

## Related

- [Wire antt/lib/solver into snek stdlib bundle after kixel-ai/rattle#89](/quest/m12/wire-antt-solver-in-stdlib.md) - batched 3-platform `[rattle].commit` stdlib rebuild precedent
- [`kixel-ai/rattle#147`](https://github.com/kixel-ai/rattle/issues/147) - upstream fork issue replacing `usize::MAX` in `faithful::next_one`
- [`kixel-ai/rattle#11`](https://github.com/kixel-ai/rattle/issues/11) - broader 32-bit `core`/`alloc`/`std` proof tracking

## Hosts

- linux
- macos - builds/uploads the `aarch64-darwin` `stdlib` bundle
- x86_64 - builds/uploads x86-64 `stdlib` bundle and runs `just ci`
- aarch64 - builds/uploads ARM64 `stdlib` bundle and runs `just ci`
