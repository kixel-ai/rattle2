# [S] Fix hygiene gate nested-crate resolution, on.sh ci refusal, stale quest commands, and setup build-dir sharing

## Goal

Close all five verified follow-ups from PR [`#909`](https://github.com/kixel-ai/snek/pull/909) ([`#1003`](https://github.com/kixel-ai/snek/issues/1003)):

1. Fix [`scripts/hygiene.py`](/scripts/hygiene.py) to resolve each new `.rt` file's nearest ancestor `snek.toml` strictly below `rattle/` (while still allowing new `.rt` files inside existing manifest-less toolchain/corpus directories whose folder already held `.rt` files in `old`, such as `rattle/mirtext/src`), eliminating both the nested-crate false positive (refusing valid `rattle/X/part/snek.toml` with `# permanent: ...`) and the manifest-less existing-parent false negative (missing unmarked nested crates under a manifest-less group directory such as `rattle/zlib/`), backed by unit tests in [`scripts/hygiene_test.py`](/scripts/hygiene_test.py).
2. Make [`rattle/on.sh`](/rattle/on.sh) fail closed on `just ci` / `ci` (preventing both unborn-repo `scripts/hygiene.py` failure and `quest gate` double-gating) and document that `just on HOST ci` is unsupported in [`docs/development.md`](/docs/development.md).
3. Replace stale `nix develop --command quest gate just ci` with `nix develop --command just ci` across all active quest files (preserving [`quest/m24/README.md:58`](/quest/m24/README.md)'s explicit warning against double-gating).
4. Coordinate with `batch-armv7-ci-and-unify-snek-sh-builds.md` (PR `#920`) and A/B-measure `--config build.build-dir` sharing across `[setup.ffi-tools]`, `[setup.ffi-examples]`, and `[setup.snek]` in [`quest.toml`](/quest.toml), keeping only measured wall/CPU gains with zero Cargo lock regression or env leakage.
5. Update [`.agents/skills/rattle/references/features.md:114`](/.agents/skills/rattle/references/features.md) to drop the deleted-allowlist wording and state that no file may newly gain `#![dialect(Rust)]`. Note: editing `.agents/skills/` is a human-only decision under repo rules and requires maintainer pick on the implementing PR.

Non-goals: removing the temporary `bit_loops` nightly allowance (tracked separately in [`remove-bit-loops-nightly-allowance.md`](/quest/m9/remove-bit-loops-nightly-allowance.md) for [`#984`](https://github.com/kixel-ai/snek/issues/984)), shipping full git history in `rattle/on.sh`, or blindly restoring `CARGO_BUILD_BUILD_DIR` across concurrent `quest.toml` setups without measurement.

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-import` for [`#1003`](https://github.com/kixel-ai/snek/issues/1003)):
- ✅ Plan all five `#909` hygiene/doc/build-dir follow-ups in one `[S]` quest, settling `just on HOST ci` as fail-closed refusal in `rattle/on.sh` + documentation in `docs/development.md` (rather than shipping git object history and un-gating `on.sh`), closing both directions of the nested-crate bug in `scripts/hygiene.py`, gating setup `build.build-dir` sharing on post-`#920` A/B measurement, and flagging the `.agents/skills/` edit for maintainer pick on the implementing PR (rejected: immediate fix PR modifying `.agents/skills/` without maintainer pick or guessing setup `build-dir` lock contention; splitting into five `[XS]` PRs).

Verified baseline on `main`:
- **Nearest-ancestor `snek.toml` in [`scripts/hygiene.py`](/scripts/hygiene.py):**
  - [`scripts/hygiene.py:22`](/scripts/hygiene.py#L22) builds `roots` from 2-segment prefixes (`rattle/<first>`), and [`scripts/hygiene.py:72-79`](/scripts/hygiene.py#L72-L79) checks `if name.startswith("rattle/") and len(path.parts) >= 3 and root not in roots and name.endswith(".rt"): if not Path(root, "snek.toml").is_file(): ...`.
  - `rattle/` already contains 14 nested crates (`rattle/fanout/fanout_race`, `rattle/flate/*`, `rattle/lockdown/probe`, `rattle/native_relay/shard`, `rattle/wait/wait_race`, `rattle/zlib/*`), so a new `rattle/X/part/snek.toml` (`# permanent: ...`) + `rattle/X/part/src/lib.rt` is wrongly rejected for missing `rattle/X/snek.toml`.
  - Conversely, because `root not in roots` skips existing top-level directories, a new unmarked nested crate under a manifest-less group directory (such as `rattle/zlib/new_shadow/src/lib.rt` with no `snek.toml` anywhere above it below `rattle/`) currently slips past the guard.
  - Meanwhile, 13 existing manifest-less toolchain/corpus folders under `rattle/` already hold tracked `.rt` files in `old` with no ancestor `snek.toml` (`rattle/mirtext/src`, `rattle/kuic_packets_script/src`, `rattle/hosted/{src,example/src}`, `rattle/interpret/src`, `rattle/lines/src`, `rattle/native_bench/src`, `rattle/parity/src`, `rattle/snek_bench/src`, `rattle/thread_costs/src`, and `rattle/corpus/{bench,join,operators}/src`); adding a new `.rt` file inside one of those existing source folders (e.g. `rattle/mirtext/src/union.rt`) must stay allowed.
  - [`scripts/hygiene_test.py:41-54`](/scripts/hygiene_test.py#L41-L54) tests top-level new crates only, with no nested-crate positive or negative cases.
- **`rattle/on.sh` + `just on HOST ci`:**
  - [`just/core.just:96-97`](/just/core.just#L96-L97) runs `rattle/on.sh {{ host }} just {{ recipe }}`.
  - [`rattle/on.sh:28`](/rattle/on.sh#L28) runs `git init -q && git add -A && exec nix develop --command quest gate --timeout 12h ...` on the remote copy, leaving no `HEAD`, no `origin/main`, and no `QUEST_BASE` — so [`scripts/hygiene.py:102`](/scripts/hygiene.py#L102) deterministically fails `git merge-base origin/main HEAD` under `[tests.hygiene]` ([`quest.toml:251-258`](/quest.toml#L251-L258)).
  - In addition, [`justfile:11-12`](/justfile#L11-L12) invokes `quest test --tier gate`, so `rattle/on.sh`'s outer `quest gate --timeout 12h` double-gates `just ci`.
  - [`docs/development.md:54`](/docs/development.md) and [`docs/development.md:62-66`](/docs/development.md) do not warn that `just on HOST ci` is unsupported.
- **Cold setup intermediate sharing:**
  - PR `#909` removed `CARGO_BUILD_BUILD_DIR="$PWD/.tmp/targets/setup"` from [`quest.toml:42`](/quest.toml#L42), [`quest.toml:110-113`](/quest.toml#L110-L113) (`[setup.ffi-tools]`), and [`quest.toml:136-139`](/quest.toml#L136-L139) (`[setup.ffi-examples]`), leaving `[setup.snek]` at [`quest.toml:216`](/quest.toml#L216) separate so concurrent setups cannot clobber each other (`#893`).
  - Open PR `#920` (`batch-armv7-ci-and-unify-snek-sh-builds.md`) passes `--config build.build-dir=...` inside `rattle/snek.sh` (avoiding `CARGO_BUILD_*` env leakage into `snek` test cache keys) and does not modify `quest.toml`. Re-sharing `build.build-dir` across concurrent `quest.toml` setup tasks would serialize them on Cargo's lock unless measured to win on total cold wall and CPU time.
- **Stale `quest gate just ci` in `quest/`:**
  - 55 active files under `quest/` still contain `nix develop --command quest gate just ci` (56 grep hits total, minus [`quest/m24/README.md:58`](/quest/m24/README.md), which warns against double-gating).
- **Stale Rattle skill reference:**
  - [`.agents/skills/rattle/references/features.md:114`](/.agents/skills/rattle/references/features.md) still reads: ``Legacy: `just ci` refuses it outside the allowlisted files, as [VISION.md](../../../../VISION.md) rules the dialect out.``

Implementation steps:

1. **Fix nearest-ancestor `snek.toml` resolution in [`scripts/hygiene.py`](/scripts/hygiene.py) and add unit tests in [`scripts/hygiene_test.py`](/scripts/hygiene_test.py):**
   - For every new `.rt` file under `rattle/` (`name not in old` and `name.startswith("rattle/")` and `len(path.parts) >= 3`), walk `path.parent` upward strictly below `rattle/` (`ancestor != Path("rattle")`) to find the nearest `ancestor / "snek.toml"`.
   - Accept the new `.rt` file if **either**:
     1. an ancestor `snek.toml` exists strictly below `rattle/` (whose role / generated-source rules are enforced by the existing `snek.toml` check), **or**
     2. `path.parent` (an existing manifest-less source folder such as `rattle/mirtext/src`) already contained at least one `.rt` file in `old`.
   - Otherwise fail closed (rejecting both brand-new manifest-less crates and unmarked nested crates under manifest-less group directories like `rattle/zlib/new_shadow/src/lib.rt`, while accepting valid nested crates like `rattle/X/part/src/lib.rt` + `rattle/X/part/snek.toml` and new modules inside existing manifest-less toolchain folders like `rattle/mirtext/src/union.rt`).
   - Add unit tests in [`scripts/hygiene_test.py`](/scripts/hygiene_test.py) covering:
     - New nested crate `rattle/nested/part/src/lib.rt` + `rattle/nested/part/snek.toml` (`# permanent: fixture`) -> accepted.
     - New nested crate `rattle/nested/part/src/lib.rt` without `snek.toml` (or unmarked `snek.toml`) -> refused.
     - Unmarked nested crate under a manifest-less group directory (`rattle/group/existing/snek.toml` in `old`, then new `rattle/group/shadow/src/lib.rt` with no `snek.toml`) -> refused fail-closed.
     - New `.rt` file in a subfolder of an existing crate with `snek.toml` (`rattle/clock/sub/src/lib.rt` resolving to `rattle/clock/snek.toml`) -> accepted.
     - New `.rt` file in an existing manifest-less toolchain folder (`rattle/mirtext/src/lib.rt` in `old`, then new `rattle/mirtext/src/union.rt`) -> accepted.
2. **Fail closed on `just on HOST ci` in [`rattle/on.sh`](/rattle/on.sh) and document in [`docs/development.md`](/docs/development.md):**
   - Have [`rattle/on.sh`](/rattle/on.sh) inspect its command arguments before syncing/SSHing and fail closed with an actionable error when asked to run `just ci` (or `quest test`) — explaining that `on.sh` creates a git-history-less copy and already wraps its command in `quest gate`, so CI must run in a real checkout on the target host.
   - Document in [`docs/development.md`](/docs/development.md) near line 54 / lines 62–66 that `just on HOST ci` is unsupported (use a real checkout on the remote host instead).
3. **Clean up stale `nix develop --command quest gate just ci` across `quest/`:**
   - Replace `nix develop --command quest gate just ci` with `nix develop --command just ci` in all active quest files (leaving [`quest/m24/README.md:58`](/quest/m24/README.md)'s explicit warning and [`quest/m9/README.md`](/quest/m9/README.md)'s triage prose intact) and verify via `grep -rn 'nix develop --command quest gate just ci' quest/` that 0 matches remain once this quest file is deleted.
4. **A/B-measure `--config build.build-dir` sharing across `quest.toml` setup tasks:**
   - Check whether PR `#920` has landed; run ≥5 alternating cold A/B measurements via `quest gate` comparing isolated `.tmp/targets/setup/*` dirs against `--config build.build-dir=...` sharing across `[setup.ffi-tools]`, `[setup.ffi-examples]`, and `[setup.snek]` (verifying no `CARGO_BUILD_*` env leakage and no concurrent-setup clobbering).
   - Keep `--config build.build-dir` sharing in [`quest.toml`](/quest.toml) **only** if it delivers a clear measured wall + CPU reduction without serializing parallel setups; otherwise document the measurement and keep isolated setup build dirs.
5. **Update [`.agents/skills/rattle/references/features.md:114`](/.agents/skills/rattle/references/features.md):**
   - Update line 114 to state that `just ci` refuses any file newly gaining `#![dialect(Rust)]` (matching [`scripts/hygiene.py:96-97`](/scripts/hygiene.py#L96-L97)), removing the stale allowlist phrasing.
   - Because modifying `.agents/skills/` is a human-only decision per `quest context`, note the exact one-line diff in the implementing PR for maintainer pick before landing.
6. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged.
   - **Tested only:** `python3 -m unittest scripts/hygiene_test.py`, negative test confirming `rattle/on.sh <host> just ci` fails closed before SSH, `grep -rn 'nix develop --command quest gate just ci' quest/` returning 0 matches after deleting this quest, cold setup A/B timing table if `quest.toml` setup flags change, `just fix`, `quest check`, `python3 docs/catalog.py --check`, and `nix develop --command just ci`.

## Closes

- [Follow-ups from the hygiene gate and nightly coverage PR (#909)](https://github.com/kixel-ai/snek/issues/1003)

## Related

- [Remove temporary bit_loops allowance from x86-nightly.yml after green main run](/quest/m9/remove-bit-loops-nightly-allowance.md) - sibling `#909` follow-up tracked separately in `#984`
