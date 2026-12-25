# [M] Unify upstream pins and collapse parity/* into parity/moq and parity/kodecs

## Goal

Every remaining ungraduated `moq` and `kodecs` port compares against **one** pinned commit SHA per upstream repository in [`snek.toml`](/snek.toml), and the 29 standalone `parity/*` Cargo workspaces (`29` separate `Cargo.lock` files) collapse into two workspaces (`parity/moq` and `parity/kodecs`, plus standalone non-`moq`/`kodecs` harnesses like `parity/crypto` and `parity/flate` if still needed).

Non-goals: porting `moq` drift already owned by [Catch up with moq](/quest/m9/moq-drift-and-cleanup.md) (which closes [#58](https://github.com/kixel-ai/rattle2/issues/58)), or migrating graduated crates that already retired their `parity/` harnesses into owning repos.

## Plan

Decided 2026-12-25: ✅ catch up drifted `moq` and `kodecs` ports first, then collapse `parity/*` into one workspace and one pinned SHA per upstream repo (`parity/moq` + `parity/kodecs`) rather than freezing drifted crates behind a temporary allowlist (rejected: collapsing immediately with a drift allowlist; keeping 31 separate per-crate pins across 20 SHAs permanently).

- **Catch up remaining `kodecs` pins to one `kodecs` commit:**
  - Audit the remaining ungraduated `kodecs` pins in root [`snek.toml`](/snek.toml) (`comb`, `h264`, `h264-kernels`, `parsers`, `syntax`, currently across 4 SHAs), port any real upstream changes onto the latest `moq-dev/kodecs` commit, re-prove on x86-64 Linux, and re-record oracle answers.
- **Collapse `parity/*` into two upstream-pinned Cargo workspaces:**
  - After [Catch up with moq](/quest/m9/moq-drift-and-cleanup.md) brings all ungraduated `moq` ports onto a single `moq` commit, merge all remaining `moq`-backed parity harnesses (`parity/net`, `parity/wire`, `parity/hls`, `parity/json`, `parity/msf`, `parity/mux`, `parity/origin`, `parity/priority`, `parity/qmux`, `parity/reconnect`, `parity/relay`, `parity/webrtc`, `parity/worker`, `parity/archive`, `parity/fanout`, `parity/handoff`, `parity/kongest`, `parity/kuic*`, `parity/lock_free`, `parity/size`, excluding any already retired by graduation) into one Cargo workspace `parity/moq/` with one `Cargo.lock` and one upstream checkout `.tmp/moq/`.
  - Merge remaining `kodecs`-backed harnesses (`parity/kodecs`, `parity/kodecs_syntax`, `parity/av1`, excluding retired `kodecs_h265`) into one Cargo workspace `parity/kodecs/` with one `Cargo.lock` and one `.tmp/kodecs/`.
  - Simplify `[upstream.moq]` and `[upstream.kodecs]` in root [`snek.toml`](/snek.toml) to a single `pin = "<sha>"` per upstream repo (updating `snek/src/manifest.rs`, `snek/src/upstream.rs`, `snek/src/oracle.rs`, and `justfile` recipes).
- **Verification (tested, not proven):**
  - Run `just drift`, `just parity`, and `just ci` confirming every remaining ungraduated port passes differential parity against the single pinned upstream SHA for `moq` and `kodecs`, with zero leftover duplicate `parity/*/Cargo.lock` files.

## Required

- [Catch up with moq](/quest/m9/moq-drift-and-cleanup.md) - resolves remaining `moq` upstream drift so all `moq` ports share one commit SHA before workspace collapse

## Related

- [Clean up workspace fixtures, stdlib32 catalog, README ledger, and quest.toml](/quest/m9/workspace-cleanup.md) - companion workspace simplification
- [Port what changed in moq since our copies: 13 files moved on, one is gone](https://github.com/kixel-ai/rattle2/issues/58) - closed by `moq-drift-and-cleanup.md`

## Hosts

- linux - re-proving any updated `kodecs` ports requires x86-64 Linux
- x86_64
