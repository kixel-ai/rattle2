# Retire Wave 1 moq shadow ports after graduation

## Goal

Retire the three remaining Wave 1 `moq` shadow ports (`moq_msf`, `moq_json`, and `moq_jitter`) from `snek` once each graduates canonically into `moq-dev/moq` for Rust (with JS cutover decoupled behind [the web backend cutover](/docs/mir2llvm.md#for-the-web)), repointing remaining ungraduated `snek` crates onto `moq-dev/moq` via pinned `[external.*]` Git dependencies. (`moq_mux_core`, `moq_mux_fmp4`, `mux_*`, and `av1_sequence` stay in `snek` until Wave 2 graduation; already-graduated foundations such as `rangemap`/`kio`/`paths`/`slab_store` are audited in [`retire-graduated-moq-foundations.md`](/quest/m14/retire-graduated-moq-foundations.md).)

## Plan

- **Decided 2027-01-01 (maintainer, `/quest-plan` vision backlog audit):** ✅ drop `retire-qmux.md` after [`moq-dev/moq#14984`](https://github.com/moq-dev/moq/issues/14984) closed `NOT_PLANNED` (re-file only if `moq` `0.24` decides whole-`kuic` graduation), narrow [`retire-moq-mux.md`](/quest/m14/retire-wave1/retire-moq-mux.md) to `moq_jitter` + `jitter_*` matching `moq-dev/moq#14983`, and audit/retire already-graduated `moq-dev/moq` foundation duplicates immediately in [`retire-graduated-moq-foundations.md`](/quest/m14/retire-graduated-moq-foundations.md) (rejected: keeping dead `retire-qmux.md` in `quest/`).
- **Decided 2026-12-29 (maintainer, `/quest-plan` vision/agents audit):** ✅ decouple `retire-moq-msf`, `retire-moq-json`, and `retire-moq-mux` from [`retire-moq-auth.md`](/quest/m14/retire-moq-auth.md) now that `moq-dev/moq` already owns `rattle/{kio,paths,kixel_net,rangemap,slab_store}` on `main`, and file the Rust-only Wave 1 graduation issues directly in `moq-dev/moq` ([`#14981`](https://github.com/moq-dev/moq/issues/14981) `moq_msf`, [`#14982`](https://github.com/moq-dev/moq/issues/14982) `moq_json`, [`#14983`](https://github.com/moq-dev/moq/issues/14983) `moq_jitter`, [`#14984`](https://github.com/moq-dev/moq/issues/14984) `qmux`, later closed `NOT_PLANNED`) so each retires as soon as it lands (rejected: keeping all of Wave 1 stalled behind `0.24`'s `moq-auth`).
- **Decided 2026-12-27 (maintainer, `/quest-plan`):** ✅ Decouple Rust graduation from JS cutover across Slice #2 and Wave 1 while [the web backend cutover](/docs/mir2llvm.md#for-the-web) settles the web backend, replace `retire-kongest.md` with direct non-graduating harness deletion, and fix stale waits on `moq-dev/moq#14291`–`#14295` (which were closed `NOT_PLANNED` in `moq-dev/moq`).
- **Single shared `moq-dev/moq` commit rule:** Because `snek` pulls transitive dependencies beside each `[external.*]` pin and refuses two crates of the same name from different commits ([README](/docs/proving.md#a-crates-snektoml)), every retirement quest that adds or updates a `moq-dev/moq` `[external.*]` pin must advance **all** `moq-dev/moq` `[external.*]` entries in root [`snek.toml`](/snek.toml) together to one shared landed `moq-dev/moq` commit SHA (and match `moq-dev/kodecs` commit SHAs wherever both repos pin `rbsp`).
- **Ordering:** `retire-moq-msf`, `retire-moq-json`, and `retire-moq-mux` unblock independently as soon as their respective `moq-dev/moq` Rust graduation issues land on `main`.

## Related

- [Retire moq_auth shadow port after moq graduation](/quest/m14/retire-moq-auth.md) - parallel `moq` `0.24` graduation
- [Audit and retire already-graduated moq-dev/moq shadow crates](/quest/m14/retire-graduated-moq-foundations.md) - retires overlapping foundation crates already owned on `moq-dev/moq` `main`
