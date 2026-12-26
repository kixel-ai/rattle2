# [M] Unify oracle upstream pins and collapse parity/* into parity/moq and parity/kodecs

## Goal

Every remaining ungraduated `[oracle]` port of `moq` or `kodecs` compares against **one** pinned commit SHA per upstream repository in [`snek.toml`](/snek.toml), and the standalone `moq`-backed and `kodecs`-backed `parity/*` Cargo workspaces (`29` separate `Cargo.lock` files today) collapse into two workspaces (`parity/moq` and `parity/kodecs`), while keeping an explicit tiny baseline table for historical non-main benchmark pins (`moq.ring`, `moq.fanout`, `kodecs.h264-kernels`).

Non-goals: porting `moq` drift already owned by [Catch up with moq](/quest/m9/moq-drift-and-cleanup.md), retiring the historical `moq.ring` (unmerged PR #13172) or `kodecs.h264-kernels` benchmark baselines, or migrating graduated crates that already retired their `parity/` harnesses into owning repos.

## Plan

Decided 2026-12-25: ✅ catch up drifted `[oracle]` `moq` and `kodecs` ports first, then collapse oracle `parity/*` harnesses into one workspace and one pinned SHA per upstream repo (`parity/moq` + `parity/kodecs`) rather than freezing drifted crates behind a temporary allowlist (rejected: collapsing immediately with a drift allowlist; keeping 31 separate per-crate pins across 20 SHAs permanently).

- **Catch up remaining `kodecs` `[oracle]` pins to one `kodecs` commit:**
  - Audit the remaining ungraduated `[oracle]` `kodecs` pins in root [`snek.toml`](/snek.toml) (`comb`, `h264`, `parsers`, `syntax`), port any real upstream changes onto the latest `moq-dev/kodecs` commit, re-prove on x86-64 Linux, and re-record oracle answers.
- **Collapse oracle `parity/*` into two upstream-pinned Cargo workspaces:**
  - After [Catch up with moq](/quest/m9/moq-drift-and-cleanup.md) brings all ungraduated `[oracle]` `moq` ports onto a single `moq` commit, merge all remaining `moq`-backed oracle parity harnesses (`parity/net`, `parity/wire`, `parity/av1`, `parity/flate`, `parity/hls`, `parity/json`, `parity/msf`, `parity/mux`, `parity/origin`, `parity/priority`, `parity/qmux`, `parity/reconnect`, `parity/webrtc`, `parity/worker`, `parity/archive`, `parity/handoff`, `parity/kongest`, `parity/kuic*`, `parity/lock_free`, `parity/size`, excluding any already retired by graduation) into one Cargo workspace `parity/moq/` with one `Cargo.lock` and one upstream checkout `.tmp/moq/`.
  - Consolidate the ~20 per-harness `patch.sh` scripts into one shared patch script applied once to `.tmp/moq/` (eliminating destructive resets such as `parity/mux/patch.sh`'s `git checkout -q .`), and keep any harness whose source stub conflicts with the shared checkout (such as `parity/kuic_ids` and `parity/kuic_recovery` replacing `kuic`'s `qlog.rs` with a stub while `parity/kuic_streams` and `parity/qmux` build real `kuic`) either reconciled without conflicting stubs or isolated in its own checkout.
  - Merge remaining `kodecs`-backed oracle harnesses (`parity/kodecs`, `parity/kodecs_syntax`, excluding retired `kodecs_h265`) into one Cargo workspace `parity/kodecs/` with one `Cargo.lock` and one `.tmp/kodecs/`.
  - While collapsing both workspaces, trim `rand` on PCG-only harnesses (`rand = { version = "0.10.5", default-features = false }`, adding `features = ["alloc"]` only where `SliceRandom`/`IndexedRandom` are used and keeping `std_rng` only where `StdRng` is used) and unify all `0.10.1`/`0.10.5` `rand` pins.
  - Simplify `[upstream.moq]` and `[upstream.kodecs]` in root [`snek.toml`](/snek.toml) to a single `pin = "<sha>"` for all `[oracle]` ports, plus a small optional `[upstream.<repo>.baselines]` table strictly for historical benchmark baselines that never drift onto `main` (`moq` `ring` from unmerged PR #13172 used by `parity/fanout` and `parity/relay`'s `chat` bench, `moq` `fanout`, and `kodecs` `h264-kernels`). Keep non-`moq`/`kodecs` harnesses (`parity/crypto`, `parity/native`) and the `ring`-pinned benchmark harness separate so `just rs-bench` and `just relay-test` keep working unchanged.
- **Verification (tested, not proven):**
  - Run `just drift`, `just parity`, `just ci`, and verify the `moq.ring` `chat`/`fanout` baseline build still resolves cleanly, confirming every remaining ungraduated port passes differential parity against the single pinned upstream SHA for `moq` and `kodecs`.

## Required

- [Catch up with moq](/quest/m9/moq-drift-and-cleanup.md) - resolves remaining `moq` upstream drift so all `[oracle]` `moq` ports share one commit SHA before workspace collapse

## Related

- [kio: drop nix dependency (50k LOC + libc double-compile) and trim rand default features](https://github.com/moq-dev/moq/issues/14037) - upstream org fix removing `nix 0.32.0` and the duplicate 135k-LOC `libc` build once a new `kio` release lands

## Hosts

- linux - re-proving any updated `kodecs` ports requires x86-64 Linux
- x86_64
