# [S] Host pure-Rattle klaw core in-tree without standalone parity harness

## Goal

Host the 1,976-line pure-Rattle `klaw` safety and `Fair` liveness core in-tree at `rattle/klaw/` (without the standalone parity harness) so [`native_klaw_handoff`](/rattle/native_klaw_handoff/README.md), [`native_klaw_lifecycle`](/rattle/native_klaw_lifecycle/README.md), and future [`m16/native-quic-relay`](/quest/m16/native-quic-relay.md) models are no longer frozen on a deleted upstream path after [`kixel-ai/klaw#188`](https://github.com/kixel-ai/klaw/pull/188) removed `rattle/` from `kixel-ai/klaw` `main`.

Non-goals: copying `rattle/klaw_parity/` or `tests/rattle_parity.rs`, maintaining a Rust-vs-Rattle parity harness or dual-language mirroring rule against `kixel-ai/klaw`, creating a dedicated `kixel-ai/klaw-rattle` repository, or removing external-pin support from `snek`.

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan`, reversing the 2026-12-26 `[external.klaw]` pick after [`kixel-ai/klaw#188`](https://github.com/kixel-ai/klaw/pull/188)):
- ✅ Host only the 1,976-line zero-dep `rattle/klaw/` crate in-tree inside `rattle2` as a small pure-Rattle verification helper alongside [`rattle/record`](/rattle/record) and [`rattle/history`](/rattle/history), dropping `[external.klaw]` and skipping the 1,410-line `rattle/klaw_parity/` + `tests/rattle_parity.rs` harness.
- Rejected alternatives:
  - Dedicated `kixel-ai/klaw-rattle` repository (extra repo and CI overhead for 1,976 LOC whose only consumers live in `rattle2`).
  - Keeping the historical `c426da04064d32f3ae99ec5b961a7c1635bfc2ab` pin frozen in `[external.klaw]` (leaves `rattle/klaw` uneditable on a deleted upstream path).
  - Copying `rattle/klaw_parity/` and `tests/rattle_parity.rs` (maintenance drag against Rust `klaw`; transcript parity is already covered by `native_klaw_handoff` against [`generated/moq_relay/tests/handoff.txt`](/generated/moq_relay/tests/handoff.txt) plus `rattle/klaw`'s own unit tests).

Steps:

1. **Copy `rattle/klaw/` in-tree:**
   - Copy the zero-dependency `rattle/klaw/` crate (`deps = []`; 13 files: `snek.toml`, `proofs/Lib.antt`, and the 11 `.rt` files under `src/`) from `kixel-ai/klaw@c426da04064d32f3ae99ec5b961a7c1635bfc2ab` into `rattle/klaw/`.
   - Do **not** copy `rattle/klaw_parity/` or `tests/rattle_parity.rs`.

2. **Drop `[external.klaw]` from root `snek.toml`:**
   - Remove `[external.klaw]` and its comment from [`snek.toml`](/snek.toml#L80-L84).
   - [`rattle/native_klaw_handoff/snek.toml`](/rattle/native_klaw_handoff/snek.toml) and [`rattle/native_klaw_lifecycle/snek.toml`](/rattle/native_klaw_lifecycle/snek.toml) already list `"klaw"` in `deps` and resolve to local `rattle/klaw/` without manifest changes.
   - Update the stale comment naming `klaw` in [`snek/src/external.rs`](/snek/src/external.rs#L248).

3. **Keep external-pin test coverage intact:**
   - Keep [`rattle/test_external.sh`](/rattle/test_external.sh) and [`parity/tests/standing/checkout.rs`](/parity/tests/standing/checkout.rs#L80-L92) intact (neither hardcodes `[external.klaw]`: `rattle/test_external.sh` synthesizes temporary repos with `[external.test_double]`/`[external.test_low]`, and `checkout.rs` / `snek/src/{manifest,external}/test.rs` handle generic `manifest.outside(...)` pins). Verify `rattle/test_external.sh` and `snek` external tests pass with no `[external.*]` entries in root `snek.toml`, updating any test only if an implicit assumption on `[external.klaw]` surfaces.

4. **Update docs and catalog to match the new in-tree layout:**
   - Add `rattle/klaw/README.md` with its `<!-- proven -->` rows (matching `AGENTS.md` crate README conventions), update [`rattle/native_klaw_handoff/README.md`](/rattle/native_klaw_handoff/README.md) and [`rattle/native_klaw_lifecycle/README.md`](/rattle/native_klaw_lifecycle/README.md) from "pinned `klaw`" to the in-tree `rattle/klaw` crate, and run `just docs` to refresh [`README.md`](/README.md) and [`docs/catalog.md`](/docs/catalog.md).
   - Update [`quest/m16/README.md`](/quest/m16/README.md) (Plan bullet), [`quest/README.md`](/quest/README.md) (`m16` bullet), and [`VISION.md`](/VISION.md) (`Replace` bullet, removing `klaw` from the Rust cores to replace while keeping native-Rattle `klaw` liveness under `Bold bets`) to reflect that `rattle/klaw` is now hosted in-tree as a small verification helper alongside [`rattle/record`](/rattle/record) and [`rattle/history`](/rattle/history) while `kixel-ai/klaw` stays a focused Rust crate.

5. **Verification (proven vs tested):**
   - **Proven** by Rattle: 64-bit MIR of `rattle/klaw`, `native_klaw_handoff`, and `native_klaw_lifecycle` (run `rattle/snek.sh prove klaw` and `rattle/snek.sh prove --executable native_klaw_handoff native_klaw_lifecycle`).
   - **Tested only:** `rattle/klaw`'s own unit tests (`src/test.rt`, `src/liveness/test.rt`), bounded model checks in `native_klaw_handoff` and `native_klaw_lifecycle`, transcript parity against Rust `klaw` ([`generated/moq_relay/tests/handoff.txt`](/generated/moq_relay/tests/handoff.txt)), [`rattle/test_external.sh`](/rattle/test_external.sh), `just docs`, `quest check`, and `just ci`.

## Closes

- https://github.com/kixel-ai/rattle2/issues/556

## Related

- [`kixel-ai/klaw#188`](https://github.com/kixel-ai/klaw/pull/188) - removed `rattle/klaw/` and the dual-language mirroring rule from `kixel-ai/klaw`
- [Build an experimental native x86-64 Rattle QUIC relay](/quest/m16/native-quic-relay.md) - future native-Rattle model-checking consumer of `rattle/klaw`

## Hosts

- linux - proves `rattle/klaw`, `native_klaw_handoff`, and `native_klaw_lifecycle` with native Rattle and runs `rattle/test_external.sh`
- x86_64
