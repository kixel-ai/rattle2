# [S] Retire moq_jitter shadow port after moq graduation

## Goal

Once `moq-dev/moq` owns `moq_jitter` and `jitter_{clock,engine,steer,store}` as native Rattle for `rs/moq-mux` ([`moq-dev/moq#14983`](https://github.com/moq-dev/moq/issues/14983), narrowed in `moq-dev/moq#14990` to `quest/0.23.x/rattle-moq-jitter.md`; `js/hang` decoupled behind [the web backend cutover](/docs/mir2llvm.md#for-the-web)), delete `rattle/moq_jitter`, `rattle/jitter_{clock,engine,steer,store}`, `generated/moq_jitter`, and the jitter half of [`parity/mux`](/parity/mux) + `just/parity.just` (`mux-tests`) from `snek`. (`rangemap` is already owned on `moq-dev/moq` `main` and handled in [`/quest/m14/retire-graduated-moq-foundations.md`](/quest/m14/retire-graduated-moq-foundations.md); `moq_mux_core`, `moq_mux_fmp4`, `mux_*`, `av1_sequence`, `mux/` (`rattle-mux`), `parity/av1`, `[upstream.moq.pins].mux`, and the fMP4 half of `parity/mux` stay in `snek` until Wave 2 graduation.)

## Plan

Decided 2027-01-01 (maintainer, `/quest-plan` vision backlog audit):
- ✅ Narrow this quest from `moq_mux_core` + `rangemap` + `moq_jitter` to `moq_jitter` + `jitter_*` alone to match [`moq-dev/moq#14983`](https://github.com/moq-dev/moq/issues/14983)'s narrowed `rattle-moq-jitter.md` scope (moving `rangemap` to [`/quest/m14/retire-graduated-moq-foundations.md`](/quest/m14/retire-graduated-moq-foundations.md) since `moq-dev/moq` already owns it on `main`).

Steps once native-Rattle `moq_jitter` lands on `moq-dev/moq` `main`:

- Verify unique `moq_jitter` regression vectors from [`parity/mux`](/parity/mux) are covered by `moq-dev/moq`'s permanent Rust tests.
- Delete `rattle/moq_jitter`, `rattle/jitter_{clock,engine,steer,store}`, and `generated/moq_jitter`.
- Trim `moq_jitter` out of [`parity/mux`](/parity/mux) (including `patch.sh` hooks) while keeping `parity/mux`, `parity/av1`, `mux/`, `moq_mux_core`, and `[upstream.moq.pins].mux` for `moq_mux_fmp4`, `mux_*`, and `av1_sequence`. Remove the `mux-tests` jitter lockstep recipe from [`just/parity.just`](/just/parity.just).
- Repoint `package_of("moq_jitter")` in `rattle-ir/tests/pkg.rs` to a staying crate, remove `moq_jitter` entries from [`mir2llvm-tv/coverage.toml`](/mir2llvm-tv/coverage.toml), [`mir2llvm-tv/src/coverage/complete.rs`](/mir2llvm-tv/src/coverage/complete.rs), [`scripts/quest_paths.toml`](/scripts/quest_paths.toml), and [`docs/development.md`](/docs/development.md), regenerate [`docs/catalog.md`](/docs/catalog.md) (`just docs`) and [`quest.toml`](/quest.toml) (`just quest-paths`), and update [`Cargo.toml`](/Cargo.toml), `snek/src/testing/targets/test.rs`, [`mir2llvm/tests/web.rs`](/mir2llvm/tests/web.rs), and [`README.md`](/README.md).
- Verify `just ci` and `just parity moq_mux_fmp4` pass and `just drift` no longer lists `moq_jitter`.

## Waiting

- moq-dev/moq: native-Rattle `moq_jitter` (`jitter_{clock,engine,steer,store}`) graduation ([moq-dev/moq#14983](https://github.com/moq-dev/moq/issues/14983), `quest/0.23.x/rattle-moq-jitter.md`) lands on `moq-dev/moq` `main`. Check `gh issue view 14983 --repo moq-dev/moq --json state` and `moq-dev/moq` `main` for native-Rattle `moq_jitter` and migrated jitter parity vectors.


## Hosts

- linux - runs `just parity moq_mux_fmp4` and `just ci`
- x86_64
