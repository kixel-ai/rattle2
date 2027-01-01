# [S] Split quest-paths tests onto a fast fixture, narrow snek-ffi/** globs, and cache deterministic FFI release tasks

## Goal

Fix three high-churn over-execution defects in [`quest.toml`](/quest.toml), [`scripts/quest_paths_test.py`](/scripts/quest_paths_test.py), and [`scripts/quest_paths.toml`](/scripts/quest_paths.toml) saving ~100–170 CPU-h/7d plus ~62.5s of serial `phase = "fast"` stall on every `just ci` (946 runs/7d) and Merge Queue run (70 runs/7d):

1. **Decouple `scripts/quest_paths_test.py` from the live 280-crate checkout and split `[tests.quest-paths]` ([`quest.toml:226-234`](/quest.toml#L226-L234)):** keep fast `scripts/quest_paths.py --check` (~2s, `cache = false`) in `phase = "fast"` checking the live checkout, and migrate `scripts/quest_paths_test.py` (currently 39 tests / 28 full-repo `Edited()` parses taking **62.5s** on every PR, including 2-line markdown edits!) onto a compact committed synthetic fixture checkout under `scripts/fixtures/quest_paths/` so it finishes in <2s AND can be legitimately path-scoped and cached as `[tests.quest-paths-test]` on `["scripts/quest_paths.py", "scripts/quest_paths_test.py", "scripts/fixtures/quest_paths/**"]` with zero stale-pass risk.
2. **Narrow over-broad `"snek-ffi/**"` globs in [`scripts/quest_paths.toml:250-296`](/scripts/quest_paths.toml#L250-L296):** replace blanket `"snek-ffi/**"` on `snek-ffi-c`, `snek-ffi-libraries`, `snek-ffi-python`, `snek-ffi-kotlin`, and `ffi-release-consume` with shared core (`snek-ffi/src/**`, `snek-ffi/include/**`, `snek-ffi/replay/**`, `snek-ffi/asan.sh`, `snek-ffi/example.sh`) plus each suite's own language directory so editing one Python test (e.g. `snek-ffi/python/tasks.py` in PR `#902`) stops triggering C, C++, Go, Kotlin, FFI fuzz, and 7-language pack/consume (~470s wall / ~0.5 CPU-h wasted per single-language FFI edit).
3. **Remove redundant `rattle/snek.sh fetch` from gated `ffi-release-{reproduce,consume}` runs so they pass `HOST_STATE` and become cacheable:** keep `HOST_STATE` ([`scripts/quest_paths.py:685-702`](/scripts/quest_paths.py#L685-L702)) 100% strict (never weakening `test_host_state_requires_uncached_tests`), and remove the redundant `rattle/snek.sh fetch` call from the gated code path of [`ffi/release/reproduce.sh`](/ffi/release/reproduce.sh#L32) and [`ffi/release/consume.sh`](/ffi/release/consume.sh#L48) (reusing the MIR already fetched by `[setup.mir]` via a clean flag/helper so `HOST_STATE` never matches) so both deterministic packaging suites (`ffi-release-consume` ran 184 times/7d at avg 239s) share remote Quest task passes cleanly. Keep `mir2llvm-fuzz-rt` and `snek-ffi-fuzz` at `cache = false` because they invoke `rattle/snek.sh toolchain` and execute the host Rattle compiler.

Non-goals: weakening `HOST_STATE` in `scripts/quest_paths.py`, caching host-compiler proof/fuzz runs (`prove`, `mir2llvm-fuzz-rt`, `snek-ffi-fuzz`), fixing `of_flake()` / `HOST_STATE` regex / `[frozen]` allowlists (already scoped in [`/quest/m9/fix-x86-nightly-coverage-and-quest-paths-hygiene.md`](/quest/m9/fix-x86-nightly-coverage-and-quest-paths-hygiene.md)), or retiring `scripts/quest_paths.py` ahead of [`kixel-ai/quest#3007`](https://github.com/kixel-ai/quest/issues/3007).

## Plan

Decided 2027-01-01 (orchestrator, `/quest-plan` CPU/CI audit):
- ✅ Move `scripts/quest_paths_test.py` off the live 280-crate checkout onto a small committed synthetic fixture checkout so it is fast (<2s) and legitimately cacheable with complete `paths` (keeping live-checkout `scripts/quest_paths.py --check` in `phase = "fast"` `cache = false`), narrow per-language `snek-ffi/**` globs to shared core + own language folder, and eliminate redundant `rattle/snek.sh fetch` calls from the gated paths of `ffi/release/{reproduce,consume}.sh` so they pass `HOST_STATE` cleanly and reuse remote Quest task-cache passes while leaving `mir2llvm-fuzz-rt`/`snek-ffi-fuzz` uncached (rejected: caching `quest_paths_test.py` against the live repo with only 4 `paths`, which would skip/reuse stale passes when `snek-ffi/test.sh` or `snek/build.rs` changes; loosening `HOST_STATE` to bypass `fetch`/`toolchain` guards; keeping blanket `"snek-ffi/**"` globs across unrelated language suites).

Verified baseline on `main`:
- Live Queue run `53173685309` (doc-only `#904`): `quest-paths` took **66.7s** (`Ran 39 tests in 62.487s`); every single Queue run (`53151943856`..`53085739199`) spent **58.9–66.7s** in `phase = "fast"` waiting on `quest-paths` before slow tasks started.
- [`scripts/quest_paths_test.py`](/scripts/quest_paths_test.py) reads live repo files (`snek-ffi/test.sh`, `snek/build.rs`, `rattle/slab_store/snek.toml`, `snek.toml`, `mir2llvm-tv/coverage.toml`, `flake.nix`, and workspace `cargo metadata`), which is why caching it against only 4 files would produce stale passes.
- Live Queue run `53098153119` (PR `#902`, 1 changed file `snek-ffi/python/tasks.py`): ran `snek-ffi-c` (102.6s), `snek-ffi-libraries` (72.8s), `snek-ffi-kotlin` (56.2s), `snek-ffi-fuzz` (81.0s), and `ffi-release-consume` (158.1s) in addition to `snek-ffi-python` (87.1s).
- [`scripts/quest_paths.py:685-702`](/scripts/quest_paths.py#L685-L702) (`check_cache`) checks `HOST_STATE` before `[cached-wrappers]`, rejecting any script that literally invokes `rattle/snek.sh fetch` ([`ffi/release/reproduce.sh:32`](/ffi/release/reproduce.sh#L32), [`ffi/release/consume.sh:48`](/ffi/release/consume.sh#L48)) or `rattle/snek.sh toolchain`.

Implementation steps:

1. **Migrate [`scripts/quest_paths_test.py`](/scripts/quest_paths_test.py) to a synthetic fixture checkout and split `[tests.quest-paths]`:**
   - Create a minimal committed fixture tree under `scripts/fixtures/quest_paths/` exercising every rule tested by `quest_paths_test.py` (Cargo metadata stub, `snek.toml`, a small Rattle dep + glue chain, shell scripts with `rattle/snek.sh`, `flake.nix` shell imports, `snek/build.rs` `BUNDLED`, and `[frozen]` / `HOST_STATE` controls), leaving zero reads of unrelated live repo files (and keeping a single live-repo check in `scripts/quest_paths.py --check`).
   - Keep `[tests.quest-paths]` (`phase = "fast"`, `cache = false`) running only `scripts/quest_paths.py --check` (~2s).
   - Add `[tests.quest-paths-test]` (`tier = "gate"`, `phase = "fast"`, cacheable, `paths = ["scripts/quest_paths.py", "scripts/quest_paths_test.py", "scripts/fixtures/quest_paths/**"]`) running `python3 scripts/quest_paths_test.py`.

2. **Narrow `"snek-ffi/**"` globs per language in [`scripts/quest_paths.toml`](/scripts/quest_paths.toml#L250-L296):**
   - Audit every file read by `snek-ffi/test.sh`, `snek-ffi/async.sh`, `snek-ffi/libraries.sh`, `snek-ffi/python/{test,tsan}.sh`, `snek-ffi/kotlin/test.sh`, `snek-ffi/drivers/test.sh`, and `ffi/release/consume.sh`.
   - Replace `"snek-ffi/**"` in `[snek-ffi-c]`, `[snek-ffi-libraries]`, `[snek-ffi-python]`, `[snek-ffi-kotlin]`, and `[ffi-release-consume]` with the exact shared files plus each suite's own language directory (remembering `scripts/quest_paths.py` already auto-derives `snek-ffi/src/**` and `snek-ffi/include/**` from `[setup.ffi-tools]` / `[setup.ffi-examples]`).
   - Add live-checkout scope invariants inside `scripts/quest_paths.py --check` (which already reads the live repo in ~2s on every run, preserving existing `test_setup_scope` guarantees) verifying that editing `snek-ffi/python/tasks.py` reaches `snek-ffi-python` and does **not** reach `snek-ffi-c`, `snek-ffi-libraries`, `snek-ffi-kotlin`, or `snek-ffi-javascript`.

3. **Extract `[tests.snek-ffi-drivers]` and make `ffi-release-reproduce` and `ffi-release-consume` genuinely cacheable without weakening `HOST_STATE`:**
   - First extract `snek-ffi/drivers/test.sh` out of `[tests.ffi-release-consume]` ([`quest.toml:2410-2415`](/quest.toml#L2410-L2415)) into its own `[tests.snek-ffi-drivers]` task (`tier = "gate"`, `cache = false` because `drivers/test.sh` runs `rattle/snek.sh fetch` at line 30 and real `rattle/snek.sh prove --check courier` proofs at lines 100 and 109), deriving its paths via `scripts/quest_paths.py` with `glue = ["c", "kt", "node", "py"]` so all eight courier crates (`courier`, `courier_raw`, `courier_c`, `courier_kt`, `courier_node`, `courier_node_raw`, `courier_py`, `courier_pyraw`) are included (with a live scope invariant in `scripts/quest_paths.py --check` confirming `rattle/courier_raw` and `rattle/courier_node` reach `snek-ffi-drivers`).
   - Split the standalone convenience `fetch` step out of the gated scripts (move standalone `rattle/snek.sh fetch` into `just/ffi.just` recipes `ffi-release` and `ffi-release-consume` while `ffi/release/reproduce.sh` and `ffi/release/consume.sh` assume MIR is already fetched—matching `snek-ffi/test.sh` and `snek-ffi/python/test.sh`—and copy/link pre-staged `.tmp/ffi-glue` into any temporary detached clone when needed).
   - Add `ffi-release-reproduce` and `ffi-release-consume` (now running only `ffi/release/consume.sh`) to `[cached-wrappers]` in [`scripts/quest_paths.toml:317-325`](/scripts/quest_paths.toml#L317-L325) and drop `cache = false` from those two tasks in [`quest.toml`](/quest.toml#L2313-L2346), verifying `scripts/quest_paths.py --check` and `test_host_state_requires_uncached_tests` pass with zero `HOST_STATE` loosening.
   - Keep `snek-ffi-drivers`, `mir2llvm-fuzz-rt`, and `snek-ffi-fuzz` at `cache = false`.

4. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged.
   - **Tested only:** `just quest-paths`, `python3 scripts/quest_paths_test.py` (confirming <2s runtime and zero reads outside `scripts/fixtures/quest_paths/`), `test_host_state_requires_uncached_tests`, `quest test --tier gate --explain-key ffi-release-consume`, `just ffi-release slab --lang c`, and `nix develop --command just ci`.

## Related

- [Restore x86-64 nightly coverage, fix quest_paths bugs, and replace duplicated [frozen] allowlists](/quest/m9/fix-x86-nightly-coverage-and-quest-paths-hygiene.md) - sibling `scripts/quest_paths.py` and `scripts/quest_paths.toml` hygiene quest
- [Move heavy non-PR-blocking validation suites to Quest nightly and release-gate tiers](/quest/m9/tier-heavy-gate-checks-to-nightly-and-release.md) - re-tiers `ffi-release-*` and `snek-ffi-fuzz` after scoping

## Hosts

- linux - runs `just quest-paths`, `scripts/quest_paths_test.py`, `quest test --explain-key`, and `just ci`
