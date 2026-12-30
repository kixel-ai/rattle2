# [S] Fix rattle/test.sh regressions (#721, #741), test flakes (#724, #730), and mir2llvm-tv alloca pairing (#743)

## Goal

Restore [`rattle/test.sh`](/rattle/test.sh) to green on `main` (fixing `#721` and `#741`), gate it in [`quest.toml`](/quest.toml) so `just ci` catches future breaks, eliminate the two multi-threaded `cargo test` races (`#724` and `#730`), and fix `mir2llvm-tv`'s local-to-`alloca` pairing bug on `rangemap::cases::act` (`#743`).

Non-goals: adding retries/sleeps to work around flakes, moving `rangemap` out of `shadow-exempt` in `mir2llvm-tv/coverage.toml`, or changing `snek_plan`'s trust model.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h PR audit):
- ✅ Bundle the five concrete regressions/flakes uncovered in the 24h audit (`#721`, `#741`, `#724`, `#730`, `#743`) with gating `rattle/test.sh` in `quest.toml` into one fast `[S]` stabilization quest so `main` stays green and ungated end-to-end regressions stop slipping through (rejected: leaving `rattle/test.sh` ungated or deferring flakes).

Implementation steps:

1. **Fix `snek prove --o3 --notes` / `--no-fallback` under native `snek_runner` ([#721](https://github.com/kixel-ai/snek/issues/721)):**
   - In [`rattle/snek_plan/src/covers.rt:160-200`](/rattle/snek_plan/src/covers.rt#L160-L200) and [`rattle/snek_plan/specs/Plans.antt`](/rattle/snek_plan/specs/Plans.antt), permit `Making::Fast` to carry the harmless diagnostic flags (`--notes`, `--no-fallback`) — matching `snek_ledger` — or run the diagnostic step outside the proven executable claim while keeping the claimed executable plain.
   - Re-prove and upload affected `snek_plan` / `snek_runner` MIR via `just mir --upload` and verify `rattle/snek.sh prove --o3 --notes rattle/spike` and `--no-fallback` pass on `x86_64-linux`.
2. **Fix `rattle/test.sh:793` `ffi_handle_c` `Invariants.antt` regression ([#741](https://github.com/kixel-ai/snek/issues/741)):**
   - Inspect [`snek-ffi/src/rattle.rs:437-441`](/snek-ffi/src/rattle.rs#L437-L441) (regressed by PR `#692`) to determine whether a handle-only crate genuinely needs `proofs/Invariants.antt` for opaque borrow invariants or emits it spuriously; either suppress the unneeded file when no goals require it or update [`rattle/test.sh:793`](/rattle/test.sh#L793) and its unit test in [`snek-ffi/src/rattle/test.rs`](/snek-ffi/src/rattle/test.rs) to match the proven invariant surface.
3. **Gate `rattle/test.sh` in [`quest.toml`](/quest.toml):**
   - Wire `rattle/test.sh` (path-scoped to `snek`, `snek-ffi`, `rattle/snek_*`, and `rattle/test.sh`, running on Linux proving hosts) into `quest.toml` so `just ci` catches future end-to-end regressions on `main` (coordinate with PR `#746` if `scripts/quest_paths.py` has landed).
4. **Fix both multi-threaded `cargo test` races at the root cause:**
   - ([#724](https://github.com/kixel-ai/snek/issues/724)) In `snek/src/store/collect` (around `snek/src/store/collect/test.rs:908`), explicitly unlock the `flock` before closing the descriptor so concurrent test threads calling `fork`/`exec` cannot hold the lock via an inherited FD.
   - ([#730](https://github.com/kixel-ai/snek/issues/730)) In `snek/src/ffi/pack/test.rs` (`kotlin_tools`), invoke the fake `kotlinc` via `sh SCRIPT` (or a committed static helper script) instead of executing a just-written file directly, eliminating `ETXTBSY` under concurrent `fork`/`exec`.
5. **Fix `mir2llvm-tv` `finds_pairs` local/alloca mismatch ([#743](https://github.com/kixel-ai/snek/issues/743)):**
   - Fix `finds_pairs` in [`mir2llvm-tv/src/lockstep.rs:811`](/mir2llvm-tv/src/lockstep.rs#L811) where `rangemap::cases::act<RangeInclusive<u64>, ..>` pairs a local with the wrong `alloca` at join points on `linux-x64` and `wasm32`.
   - Add a focused unit/control test in `mir2llvm-tv/tests/` reproducing the multi-arm `match` join pattern and verify `just tv rattle/rangemap` passes on `linux-x64` and `wasm32` (without removing `rangemap` from `shadow-exempt` in `coverage.toml`).
6. **Verification (proven vs validated vs tested):**
   - **Proven:** 64-bit MIR of `snek_plan` / `snek_runner` if modified.
   - **SMT-validated:** `just tv` + `just tv rattle/rangemap` on `linux-x64` and `wasm32`.
   - **Tested only:** full `rattle/test.sh` on both `x86_64-linux` and `aarch64-linux`, repeated `cargo test -p snek` runs for `#724`/`#730`, and `just ci`.

## Closes

- [prove --o3 --notes is refused by the native runner: the plan check knows no diagnostic flags](https://github.com/kixel-ai/snek/issues/721)
- [rattle/test.sh fails on main: a handle alone now gets Invariants.antt](https://github.com/kixel-ai/snek/issues/741)
- [Flaky: only_old_unpinned_toolchains_and_idle_remote_trees_expire finds an idle tree locked](https://github.com/kixel-ai/snek/issues/724)
- [test(snek): fake kotlinc in ffi::pack tests can fail with "Text file busy"](https://github.com/kixel-ai/snek/issues/730)
- [mir2llvm-tv: refutes rangemap::cases::act, apparently by pairing a local with the wrong alloca](https://github.com/kixel-ai/snek/issues/743)

## Related

- [Derive and check the paths of quest.toml mechanically](/quest/m9/generate-quest-toml-paths.md) - regenerates `quest.toml` paths if landed before this quest
- [mir2llvm-tv gate over all permanent crates](https://github.com/kixel-ai/snek/pull/739) - surfaced `#743`

## Hosts

- linux - runs `rattle/test.sh` on x86-64 (native `snek_runner`) and ARM64 plus `mir2llvm-tv`
- x86_64
- aarch64
