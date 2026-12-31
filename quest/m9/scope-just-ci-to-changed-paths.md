# [S] Scope default just ci to changed paths while preserving host-only proof trust

## Goal

Remove `--all` from the default `just ci` recipe in [`justfile`](/justfile) so local and agent runs match [`.githooks/pre-push`](/.githooks/pre-push) and [`.github/workflows/queue-build.yml`](/.github/workflows/queue-build.yml) by running only diff-scoped gate tasks (keeping `just ci --all` for full sweeps), keep all 6 intentionally uncached gate tasks `cache = false` under `task_cache = "public"`, and audit the non-proof regression suites currently bundled inside `[tests.prove]` so only suites whose inputs are fully covered by `scripts/quest_paths.py` and independent of host-only proof trust move into narrower cacheable tasks.

Non-goals: consolidating `.tmp/targets/*` directories or changing `MBX_LEARNED_INCREMENTAL=false` (already measured and retired in [#686](https://github.com/kixel-ai/snek/pull/686), which saved only 1.9% / 321 MiB: `17,041,816 KiB` → `16,720,120 KiB`); setting `cache = true` on `[tests.prove]`, `[tests.standalone]`, `[tests.native]`, `[tests.uploaded]`, `[tests.docs]`, or `[tests.quest-check]`.

## Plan

Decided 2026-12-30 (afk, `/quest-afk`): Narrow default `just ci` to diff-scoped after #746, keep all 6 proof/external tasks `cache = false`, and keep per-task `.tmp/targets/*` per PR #686 (held for `/quest-back` confirmation).

Verified baseline on `main`:
- [`justfile:8-12`](/justfile#L8-L12) defines `ci *args:` as `quest test --tier gate --all {{ args }}` (with `[env("MBX_LEARNED_INCREMENTAL", "false")]`), forcing every task on every `just ci` invocation regardless of diff, whereas [`.githooks/pre-push:18-21`](/.githooks/pre-push#L18-L21) and [`.github/workflows/queue-build.yml:98`](/.github/workflows/queue-build.yml#L98) already run `quest test --tier gate` without `--all`.
- [`AGENTS.md:28`](/AGENTS.md#development), [`README.md:21`](/README.md#quickstart), [`docs/development.md:16`](/docs/development.md#core-and-proving), and [`docs/testing.md:22`](/docs/testing.md#what-is-tested) describe `just ci` as running all gate checks / all locally runnable test columns rather than diff-scoped gate checks (`just ci --all` for full sweeps).
- Under `task_cache = "public"` ([`quest.toml:11`](/quest.toml#L11)), exactly 6 gate tasks set `cache = false`, each for a host-local or external-state reason:
  1. `[tests.docs]` ([`quest.toml:167-175`](/quest.toml#L167-L175), `cache = false` at [`L171`](/quest.toml#L171)) — scans all tracked file names across the repo (`phase = "fast"`).
  2. `[tests.uploaded]` ([`quest.toml:178-191`](/quest.toml#L178-L191), `cache = false` at [`L190`](/quest.toml#L190)) — checks live remote R2/release object availability (`phase = "fast"`).
  3. `[tests.prove]` ([`quest.toml:195-284`](/quest.toml#L195-L284), `cache = false` at [`L231`](/quest.toml#L231)) — enforces host-local proof trust per [`docs/proving.md`](/docs/proving.md) (`L71`, `L112`: no host takes another host's public task-cache pass for a proof).
  4. `[tests.standalone]` ([`quest.toml:286-313`](/quest.toml#L286-L313), `cache = false` at [`L310`](/quest.toml#L310)) — proves a crate in an isolated repo on proving hosts or fetches from remote releases elsewhere.
  5. `[tests.native]` ([`quest.toml:1494-1514`](/quest.toml#L1494-L1514), `cache = false` at [`L1509`](/quest.toml#L1509)) — tests host kernel UDP behavior and CPU-selected `rind` paths.
  6. `[tests.quest-check]` ([`quest.toml:2165-2170`](/quest.toml#L2165-L2170), `cache = false` at [`L2169`](/quest.toml#L2169)) — runs the host-installed `quest` binary (`phase = "fast"`).
- `[tests.prove]` ([`quest.toml:232-283`](/quest.toml#L232-L283)) also bundles several non-whole-repo regression suites:
  - On x86-64 Linux ([`quest.toml:259`](/quest.toml#L259)): [`rattle/test_runner.sh`](/rattle/test_runner.sh), which compiles and runs `rattle/snek_runner/process_test.c` under ASan/UBSan ([`L14-L16`](/rattle/test_runner.sh#L14-L16)), compares whole-repo `snek status` snapshots against `${XDG_CACHE_HOME:-$HOME/.cache}/snek/steps` ([`L18-L33`](/rattle/test_runner.sh#L18-L33)), checks missing/tampered runner and publish refusals ([`L34-L71`](/rattle/test_runner.sh#L34-L71)), and runs `cargo test -p snek --bin snek runner:: -- --ignored` ([`L76`](/rattle/test_runner.sh#L76)), [`rattle/test_for_tests.sh`](/rattle/test_for_tests.sh) ([`L77`](/rattle/test_runner.sh#L77)), and [`rattle/test_library.sh`](/rattle/test_library.sh) ([`L78`](/rattle/test_runner.sh#L78)).
  - On ARM64 Linux ([`quest.toml:268-277`](/quest.toml#L268-L277)): whole-repo `snek status --runner` comparison, `cargo test -p snek --bin snek runner:: -- --ignored` ([`L274`](/quest.toml#L274)), [`rattle/test_library.sh`](/rattle/test_library.sh) ([`L275`](/quest.toml#L275)), and the failing-runner negative control ([`L277`](/quest.toml#L277)).
- Open PR [#746](https://github.com/kixel-ai/snek/pull/746) (`generate-quest-toml-paths.md`) introduces `scripts/quest_paths.py` and fixes 5 missing-path bugs on `main`; dropping `--all` before `#746` lands would risk silently skipping affected gates.

Implementation steps (start after `generate-quest-toml-paths.md` lands):

1. **Drop `--all` from default `just ci` and update docs:**
   - In [`justfile:8-12`](/justfile#L8-L12), change `ci *args:` to invoke `quest test --tier gate {{ args }}` (preserving `SNEK_NO_CACHE=1` on `--no-cache` and `[env("MBX_LEARNED_INCREMENTAL", "false")]`), keeping `just ci --all` as the explicit full-sweep invocation and updating the recipe comment at [`justfile:8`](/justfile#L8).
   - Update [`AGENTS.md:28`](/AGENTS.md#development), [`README.md:21`](/README.md#quickstart), [`docs/development.md:16`](/docs/development.md#core-and-proving), and [`docs/testing.md:22`](/docs/testing.md#what-is-tested) to state that `just ci` runs diff-scoped gate checks (`just ci --all` for a full sweep). Note: editing `AGENTS.md` triggers `agent_rules` ask-first review at implementation time.
   - Keep `cache = false` unchanged on all 6 tasks (`docs`, `uploaded`, `prove`, `standalone`, `native`, `quest-check`).

2. **Audit and selectively split non-proof regression suites out of `[tests.prove]`:**
   - Audit each regression suite bundled inside `[tests.prove]` (`rattle/snek_runner/process_test.c`, [`rattle/test_runner.sh`](/rattle/test_runner.sh), [`rattle/test_library.sh`](/rattle/test_library.sh), [`rattle/test_for_tests.sh`](/rattle/test_for_tests.sh), and `runner:: --ignored`):
     - Keep whole-repo proof verification (`snek prove --check`, `snek prove --tests klaw`, `catalog.py --check --status`, `native_klaw_handoff`/`lifecycle`, and whole-repo `snek status` runner parity against host-local `~/.cache/snek/steps`) inside uncached `[tests.prove]`.
     - Split out self-contained regression suites (such as `process_test.c`, `test_for_tests.sh`, `test_library.sh`, and/or `runner:: --ignored`, comparable to `[tests.prove-end-to-end]` at [`quest.toml:531-555`](/quest.toml#L531-L555)) into narrower cacheable task(s) **only** where:
       1. `scripts/quest_paths.py` (from `#746`) mechanically derives and checks every input file the split task reads (verified with negative controls for changed inputs);
       2. The split task does not depend on host-only `~/.cache/snek/steps` proof receipts or relax host-only proof trust ([`docs/proving.md`](/docs/proving.md), `L71`, `L112`); and
       3. Any runner executable dependency is gated explicitly via `after = ["prove", "snek"]` or pinned inputs so stale runner binaries are never tested silently.
     - Run `just quest-paths` so `quest.toml` stays mechanically in sync with `scripts/quest_paths.py`.

3. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** No `.rt`, `.antt`, or MIR files change; existing 64-bit MIR proofs are unchanged, and host-local proof verification remains `cache = false`.
   - **SMT-validated (`mir2llvm-tv`, pre-`opt` LLVM IR):** Unchanged.
   - **Tested only:**
     - Measure before/after gate task selection and CPU/wall time across representative diffs: a non-catalog docs edit outside `[tests.prove]`'s `paths` (such as `quest/` or `README.md`, which skips `[tests.prove]` and Rust/FFI tasks), a `docs/*.md` edit (confirming `[tests.prove]` still runs because [`quest.toml:205`](/quest.toml#L205) verifies `**Proven**` rows via `docs/catalog.py --check --status`), a single Rust crate edit (runs only affected tasks), a `rattle/` edit (runs `[tests.prove]` and affected downstream tasks), and explicit `just ci --all` (runs full sweep).
     - Verify negative controls for any split task (editing a covered script/source invalidates the task; `just quest-paths --check` fails on missing paths) and verify `just docs` (`docs/catalog.py --check`), `just ci`, and `just ci --all` pass.

## Closes

- [Stop just ci from forcing --all and uncached re-runs of prove/standalone/native (697 CPU-h / 48h)](https://github.com/kixel-ai/snek/issues/790)

## Related

- [Dynamically follow live quest worker share in snek prove without changing proven snek_schedule](/quest/m9/prove-concurrency-under-quest-workers.md) - complementary concurrency work in `just ci`'s `[tests.prove]`
- [#686](https://github.com/kixel-ai/snek/pull/686) - measured and retired `.tmp/targets/*` consolidation (`#647`)
- [#746](https://github.com/kixel-ai/snek/pull/746) - open PR implementing `generate-quest-toml-paths.md`

## Hosts

- linux - verifies diff-scoped `just ci`, `just ci --all`, `scripts/quest_paths.py`, and split runner/library regression tasks
- x86_64 - verifies `rattle/test_runner.sh` and native runner gate behavior
- aarch64 - verifies ARM64 Linux `[tests.prove]` and `rattle/test_library.sh` / `runner:: --ignored` split behavior
