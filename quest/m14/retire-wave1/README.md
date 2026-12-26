# Retire Wave 1 moq shadow ports after graduation

## Goal

Retire the five Wave 1 `moq` shadow ports (`kongest`, `moq_msf`, `moq_json`, `moq_mux_core`/`moq_jitter`, and `qmux`) from `rattle2` once each graduates canonically into `moq-dev/moq` for Rust (and JS via `snek js` where applicable), repointing remaining ungraduated `rattle2` crates onto `moq-dev/moq` via pinned `[external.*]` Git dependencies. (`moq_mux_fmp4`, `mux_*`, and `av1_sequence` stay in `rattle2` until `kodecs_h264` graduates to `moq-dev/kodecs` in Wave 2.)

## Plan

- **Decided 2026-12-26:** ✅ Plan Wave 1 (high-drift leaf cores: `kongest`, `moq_msf`, `moq_json`, `moq_mux_core`/`moq_jitter`, `qmux`) as tracking issues on `moq-dev/moq` (`#14291`–`#14295`) plus retirement quests here, gated behind `moq_auth` ([moq-dev/moq#13783](https://github.com/moq-dev/moq/issues/13783)) proving the Rust + `snek js` graduation template first (rejected: filing Wave 2 `moq_wire`/`moq_track`/`kuic` ahead of template proof; waiting until `#13783` lands before charting Wave 1).
- **Single shared `moq-dev/moq` commit rule:** Because `snek` pulls transitive dependencies beside each `[external.*]` pin and refuses two crates of the same name from different commits ([README](/README.md#a-crates-snektoml)), every retirement quest that adds or updates a `moq-dev/moq` `[external.*]` pin must advance **all** `moq-dev/moq` `[external.*]` entries in root [`snek.toml`](/snek.toml) (`kio`, `paths`, `kixel_net` from `retire-moq-auth`, plus any earlier Wave 1 pins) together to one shared landed `moq-dev/moq` commit SHA (and match `moq-dev/kodecs` commit SHAs wherever both repos pin `rbsp`).
- **Ordering:** `retire-kongest`, `retire-moq-msf`, `retire-moq-json`, and `retire-moq-mux` unblock independently once `retire-moq-auth` lands and their respective `moq-dev/moq` issue closes (`retire-moq-mux` also requires `retire-kodecs-h265` for `rbsp`). `retire-qmux` requires `retire-moq-mux` first so `rangemap` moves into `moq-dev/moq` once under a single owner.

## Required

- [Retire moq_auth shadow port after moq graduation](/quest/m14/retire-moq-auth.md) - establishes `moq-dev/moq` as the canonical `[external.*]` source for `kio`, `paths`, and `kixel_net`
