# Retire Wave 1 moq shadow ports after graduation

## Goal

Retire the five Wave 1 `moq` shadow ports (`kongest`, `moq_msf`, `moq_json`, `qmux`, and `moq_mux_core`/`moq_mux_fmp4`/`moq_jitter`) from `rattle2` once each graduates canonically into `moq-dev/moq` for Rust (and JS via `snek js` where applicable), repointing remaining ungraduated `rattle2` crates onto `moq-dev/moq` via pinned `[external.*]` Git dependencies.

## Plan

- **Decided 2026-12-26:** ✅ Plan Wave 1 (high-drift leaf cores: `kongest`, `moq_msf`, `moq_json`, `qmux`, `moq_mux`) as tracking issues on `moq-dev/moq` (`#14291`–`#14295`) plus independent retirement quests here, gated behind `moq_auth` ([moq-dev/moq#13783](https://github.com/moq-dev/moq/issues/13783)) proving the Rust + `snek js` graduation template first (rejected: filing Wave 2 `moq_wire`/`moq_track`/`kuic` ahead of template proof; waiting until `#13783` lands before charting Wave 1).
- Each child quest is independent and unblocks as soon as its `moq-dev/moq` graduation issue closes on `moq-dev/moq` `main`.

## Required

- [Retire moq_auth shadow port after moq graduation](/quest/m14/retire-moq-auth.md) - establishes `moq-dev/moq` as the canonical `[external.*]` source for `kio`, `paths`, and `kixel_net`
