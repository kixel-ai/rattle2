# [XS] Reserve measured CPU/memory for snek-ffi-drivers and ffi-release-consume-swift and drop slab from ffi-release-consume

## Goal

Measure actual peak CPU and memory of `[tests.snek-ffi-drivers]` on `x86_64-linux` (exercising the full `snek-ffi/drivers/consume.sh` ASan/TSan + `rattle/snek.sh prove --check courier` path) and `[tests.ffi-release-consume-swift]` on `macos`, declare measured `cpus` and `memory` (+10% headroom per [`quest.toml:37-40`](/quest.toml#L37-L40)) in [`quest.toml`](/quest.toml), add `except = ["slab"]` to `[ffi-release-consume]` plus a `[[scope]]` regression check in [`scripts/quest_paths.toml`](/scripts/quest_paths.toml), and regenerate [`quest.toml`](/quest.toml) via `just quest-paths`.

Non-goals: adding the `NAME-ffi-v*` tag gate check mentioned in [`#1012`](https://github.com/kixel-ai/snek/issues/1012) (already tracked in [`quest/m20/README.md:14`](/quest/m20/README.md)), guessing reservations without measuring both host classes, or folding [`#1010`](https://github.com/kixel-ai/snek/issues/1010)'s cold-`prove` calibration into this task.

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-import` for [`#1012`](https://github.com/kixel-ai/snek/issues/1012)):
- ✅ Plan as a focused `[XS]` `m9` quest with `Hosts: linux, x86_64, macos` so both `snek-ffi-drivers` (`x86_64-linux`-only sanitizer/prover tail) and `ffi-release-consume-swift` (`macos`-only Xcode SwiftPM build) are empirically measured rather than guessed, and coordinate cleanly with open PR `#919` on `quest.toml` / `scripts/quest_paths.toml` (rejected: single-host fix PR guessing macOS Swift or `x86_64` ASan/TSan memory; folding into `#1010`).

Verified baseline on `main`:
- **Missing reservations in [`quest.toml`](/quest.toml):**
  - [`quest.toml:2362-2409`](/quest.toml#L2362-L2409) declares `[tests.ffi-release-consume]` with `cpus = 4`, `memory = "10G"`, running `ffi/release/consume.sh c cpp go python kotlin node web` (line 2408).
  - [`quest.toml:2412-2448`](/quest.toml#L2412-L2448) declares `[tests.ffi-release-consume-swift]` (`os = ["macos"]`) with **no** `cpus` or `memory` (falling back to Quest's 4 CPU / 4 GiB default) even though [`ffi/release/consume.sh:46-57`](/ffi/release/consume.sh#L46-L57) and [`ffi/release/consume.sh:295-336`](/ffi/release/consume.sh#L295-L336) pack `moq_wire` + `slab` XCFrameworks and run Xcode `/usr/bin/swift run` and `/usr/bin/swift build`.
  - [`quest.toml:2451-2479`](/quest.toml#L2451-L2479) declares `[tests.snek-ffi-drivers]` with **no** `cpus` or `memory`, even though [`snek-ffi/drivers/test.sh:74-108`](/snek-ffi/drivers/test.sh#L74-L108) (gated by `[ "$host" = linux-x64 ] || exit 0`) runs [`snek-ffi/drivers/consume.sh:16-59`](/snek-ffi/drivers/consume.sh#L16-L59) (Go `-asan`/`-race`, nightly `-Zbuild-std -Zsanitizer=address` and `-Zsanitizer=thread` builds of `courier`, C/Python sanitizer replays) plus `rattle/snek.sh prove --check courier`.
- **Stale `rattle/slab*` globs on `[tests.ffi-release-consume]`:**
  - [`ffi/release/consume.sh:54-57`](/ffi/release/consume.sh#L54-L57) packs `slab` only when `swift` is among the requested languages, so `[tests.ffi-release-consume]` never touches `slab`.
  - Yet [`quest.toml:2385-2392`](/quest.toml#L2385-L2392) still includes all 8 `rattle/slab*` globs (`slab`, `slab_c`, `slab_kt`, `slab_node`, `slab_node_raw`, `slab_py`, `slab_pyraw`, `slab_store`) because `[ffi-release-consume]` at [`scripts/quest_paths.toml:312-324`](/scripts/quest_paths.toml#L312-L324) lacks `except = ["slab"]`.
  - [`scripts/quest_paths.py:765-769`](/scripts/quest_paths.py#L765-L769) subtracts `except` from `crates` *before* `checkout.of_rattle(...)` expands glue crates, so adding `except = ["slab"]` cleanly removes all 8 `rattle/slab*` globs from `[tests.ffi-release-consume]` while keeping `rattle/slab*` on `[tests.ffi-release-consume-swift]`.
- Note overlap: open PR `#919` ([`tier-heavy-gate-checks-to-nightly-and-release.md`](/quest/m9/tier-heavy-gate-checks-to-nightly-and-release.md)) also edits `[tests.ffi-release-consume]` and `[tests.snek-ffi-drivers]` in `quest.toml` and `scripts/quest_paths.toml`; rebase cleanly if `#919` lands first.

Implementation steps:

1. **Measure both tasks on their full-coverage hosts:**
   - On `x86_64-linux`, run `[tests.snek-ffi-drivers]` end-to-end (confirming `consume.sh` ASan/TSan and `prove --check courier` execute) and capture peak RSS and CPU time / wall time.
   - On `macos`, run `[tests.ffi-release-consume-swift]` end-to-end and capture peak RSS and CPU time / wall time.
   - Declare measured `cpus` and `memory` (rounded up with Quest's 10% headroom, keeping at least the 4 CPU / 4 GiB floor) on `[tests.snek-ffi-drivers]` and `[tests.ffi-release-consume-swift]` in [`quest.toml`](/quest.toml), recording the exact measured values in the PR `## Validation` section (and updating any reservation note in `quest.toml` if helpful).
2. **Drop `slab` from `[ffi-release-consume]` and lock with a `[[scope]]` check:**
   - Add `except = ["slab"]` to `[ffi-release-consume]` in [`scripts/quest_paths.toml:312-324`](/scripts/quest_paths.toml#L312-L324).
   - Add a `[[scope]]` entry in [`scripts/quest_paths.toml`](/scripts/quest_paths.toml) asserting that `rattle/slab/src/lib.rt` reaches `ffi-release-consume-swift` (and `ffi-release-reproduce`) and misses `ffi-release-consume`.
   - Run `just quest-paths` and verify all 8 `rattle/slab*` globs are removed from `[tests.ffi-release-consume]` while `[tests.ffi-release-consume-swift]` retains `rattle/slab/**`, `rattle/slab_c/**`, and `rattle/slab_store/**`.
3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged.
   - **Tested only:** `scripts/quest_paths.py --check`, `python3 scripts/quest_paths_test.py`, measured peak RSS/CPU runs for `snek-ffi-drivers` (`x86_64-linux`) and `ffi-release-consume-swift` (`macos`), `just fix`, and `nix develop --command just ci`.

## Closes

- [quest.toml: reserve memory for the FFI driver and Swift tasks, and drop slab from ffi-release-consume](https://github.com/kixel-ai/snek/issues/1012)

## Related

- [Tier heavy gate checks to nightly and release gates with exact-SHA release verification](/quest/m9/tier-heavy-gate-checks-to-nightly-and-release.md) - open PR `#919` modifies `[tests.ffi-release-consume]` and `[tests.snek-ffi-drivers]` in `quest.toml` and `scripts/quest_paths.toml`
- [Measure and calibrate prove, docs-status, and crates memory reservations across host sizes](/quest/m9/calibrate-prove-memory-reservation.md) - sibling `quest.toml` reservation calibration quest (`#1010`)

## Hosts

- linux - runs `scripts/quest_paths.py --check` and full `snek-ffi-drivers` measurement
- x86_64 - executes `snek-ffi/drivers/test.sh:74-108` (`consume.sh` ASan/TSan + `prove --check courier`)
- macos - executes and measures `ffi-release-consume-swift` with Xcode SwiftPM
