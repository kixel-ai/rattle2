# [M] Add dormant two-file quest-land queue workflows on public x86-64 runners

## Goal

Add the org-wide two-file `.github/workflows/queue.yml` + `.github/workflows/queue-build.yml` Kixel Quest candidate gate on `public` (`azure-x64`)—triggering only on `push` to `quest-queue/main/candidate`, with no GitHub Actions `concurrency:` group, exact repository/protected-ref/case-sensitive-bash guards, `id-token: write` for public remote task-cache writes, local `mbx` setup, and diff-scoped `quest test --tier gate --base "$BASE" --fail-fast` (`timeout-minutes: 60`)—while keeping [`.githooks/pre-push`](/.githooks/pre-push) and [`quest.toml`](/quest.toml)'s `ci = false` intact until [`kixel-ai/dotfiles#2005`](https://github.com/kixel-ai/dotfiles/issues/2005) allowlists `kixel-ai/snek/.github/workflows/queue-build.yml@refs/heads/main`, enrolls `snek` in `quest-land.toml`, and applies the `Quest land` ruleset.

Non-goals: using GitHub's `merge_group` trigger, a single-file workflow, or a GitHub Actions `concurrency:` group (all violate `quest-land` / `dotfiles`' `ci-public-workflows.nix` allowlist and candidate-ref cancellation rules); adding a second `public-linux-arm64` job (`azure-arm` is spared); running unconditional `just ci --fail-fast` (`--all`) or adding a separate `CHECK_QUEUE=1` tier; or deleting `.githooks/pre-push` or changing `quest.toml` `ci = false` before `kixel-ai/dotfiles#2005` enrolls `snek` (per `dotfiles/py/dotfiles/cli/repo_settings.py` `hook_drift`).

## Plan

Decided 2026-12-29 (maintainer, `/quest-import` for [`#700`](https://github.com/kixel-ai/snek/issues/700)):
- ✅ Adopt the org-wide two-file `.github/workflows/queue.yml` + `.github/workflows/queue-build.yml@main` pattern matching `kixel-ai/rind`, `kixel-ai/klaw`, `kixel-ai/quest`, and `moq-dev/kodecs`—correcting `#700`'s literal `merge_group`/single-file/`concurrency:` draft—with `id-token: write` (public remote task-cache writes) on `public` (`azure-x64`) only (`Queue build / Build`), running the full x86-64 gate including native runner tests while sparing `azure-arm` (rejected: dual `public` + `public-linux-arm64`; `public-linux-arm64` only; hosted `ubuntu-24.04`; closing `#700`).
- ✅ Run diff-scoped `quest test --tier gate --base "$BASE" --fail-fast` against `git merge-base refs/remotes/origin/main HEAD` (matching `moq-dev/kodecs`, with `mbx` local store + public remote task cache, `timeout-minutes: 60`) (rejected: `just ci --fail-fast` running `--all` + uncached tests unconditionally; adding a separate `CHECK_QUEUE=1` tier).
- ✅ Land dormant `.github/workflows/queue.yml` + `.github/workflows/queue-build.yml` in `snek` now without waiting on `kixel-ai/rattle#122`, keeping `.githooks/pre-push` intact until `kixel-ai/dotfiles#2005` allowlists `snek/.github/workflows/queue-build.yml@refs/heads/main`, enrolls `snek` in `quest-land.toml`, and enables the `Quest land` ruleset so `dotfiles` controls canary ordering and a follow-up removes `.githooks/pre-push` upon enrollment (rejected: marking this quest `Waiting` on `kixel-ai/rattle#122`).

Verified baseline on `main`:
- `.github/workflows/` currently contains only [`armv7.yml`](/.github/workflows/armv7.yml) and [`release.yml`](/.github/workflows/release.yml) (using `actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1`).
- [`quest.toml:10-13`](/quest.toml#L10-L13) already configures `task_cache = "public"` and `ci = false`, and [`justfile:9-11`](/justfile#L9-L11) + [`.githooks/pre-push:19-21`](/.githooks/pre-push#L19-L21) set `MBX_LEARNED_INCREMENTAL=false` so `mbx` caches frequently modified crates across checkouts.
- [`flake.nix`](/flake.nix) uses `quest.lib.mkFlake`, which places the `mbx` Cargo shim ahead of the dev shell's pinned toolchain once `mbx setup --yes` installs it.
- Note on workflow trust boundary: adding `.github/workflows/queue*.yml` with `id-token: write` on self-hosted runners requires explicit maintainer review/pick on merge.

Implementation steps:

1. **Add `.github/workflows/queue.yml` (thin caller invoking `@main`):**
   - `name: Queue`
   - `on: push: branches: [quest-queue/main/candidate]` — **no** `merge_group`, **no** `concurrency:` block (document why: every candidate shares one ref, so a rerun of an older run would cancel the current candidate; Kixel Quest cancels superseded runs by commit instead).
   - Top-level `permissions: { contents: read }`.
   - Single caller job `build` (`name: Queue build`) calling `uses: kixel-ai/snek/.github/workflows/queue-build.yml@main` (with `# zizmor: ignore[unpinned-uses]` comment matching `kixel-ai/quest` / `moq-dev/kodecs`) and job `permissions: { contents: read, id-token: write }` (matching `kixel-ai/rind` / `kixel-ai/klaw` so the `workflow_call` callee can grant `id-token: write` for public remote task-cache writes).

2. **Add `.github/workflows/queue-build.yml` (allowlisted reusable build on `public`):**
   - `name: Queue build`, `on: workflow_call:`, top-level `permissions: { contents: read }`.
   - Single job `build` (`name: Build`, producing the stable required check context `Queue build / Build`):
     - `if: github.repository == 'kixel-ai/snek' && github.event_name == 'push' && !github.event.deleted && github.ref_protected && github.ref == 'refs/heads/quest-queue/main/candidate'` (confirm `github.ref_protected` aligns with `dotfiles`'s `Queue candidate` ruleset, matching `kixel-ai/quest` and `kixel-ai/klaw`).
     - `runs-on: [self-hosted, public]` (labels alone, not `group: public`), `timeout-minutes: 60`.
     - Job `permissions: { contents: read, id-token: write }`.
     - Step 1 (before checkout): case-sensitive bash guard verifying `$GITHUB_EVENT_NAME == "push"`, `$GITHUB_REF == "refs/heads/quest-queue/main/candidate"`, and `$GITHUB_WORKFLOW == "Queue"` (because Actions expressions are case-insensitive while Git refs/rulesets are case-sensitive).
     - Step 2: `actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1` with `persist-credentials: false`, `fetch-depth: 0`, `filter: blob:none`.
     - Step 3: resolve `BASE`: ensure `refs/remotes/origin/main` exists (fetching `--no-tags --filter=blob:none origin refs/heads/main:refs/remotes/origin/main` if absent), compute `base=$(git merge-base refs/remotes/origin/main HEAD)`, validate 40-hex SHA, write `BASE=$base` to `$GITHUB_ENV`.
     - Step 4: `jdx/mr-boxington-action@fa2438baea736deb5fc7c78eb80d1d1625f34bed # v1.10.2` (`id: mbx`, no `version:` pin per `dotfiles` `repo-settings`, `backend: local`, `empty-volume-fallback: false`).
     - Step 5: `mbx` cache version stamp check (cleaning `$RUNNER_WORKSPACE` on version change) and read-only global config `mbx settings get gc.auto == false` verification (matching `moq-dev/kodecs`'s `queue-build.yml`).
     - Step 6: `mbx setup --yes` and verify `mbx setup --status` resolves an executable Cargo shim (failing closed if missing).
     - Step 7: run the diff-scoped gate with `QUEST_GATE_PRIORITY: 1` (so queue candidates do not wait behind host agent load) and `MBX_LEARNED_INCREMENTAL=false`:
       `exec nix develop --command env MBX_LEARNED_INCREMENTAL=false quest test --tier gate --base "$BASE" --fail-fast`
       (verify how `quest test --tier gate --base "$BASE" --fail-fast` interacts with `QUEST_GATE_PRIORITY=1`, `quest.toml`'s `[repo] ci = false`, and `cache = false` tests such as `docs`/`uploaded`/`prove`/`standalone` — confirming unchanged paths skip heavy `prove`/`standalone`/`uploaded` tests while always running fast pathless checks).

3. **Keep `.githooks/pre-push` and `quest.toml` enrollment-safe, and coordinate follow-up:**
   - Leave [`.githooks/pre-push`](/.githooks/pre-push) untouched and keep `ci = false` in [`quest.toml`](/quest.toml#L13) until `kixel-ai/dotfiles#2005` allowlists `kixel-ai/snek/.github/workflows/queue-build.yml@refs/heads/main`, enrolls `snek` in `quest-land.toml`, and applies the `Quest land` ruleset (updating a comment in `quest.toml` only if clarifying the dormant state).
   - On PR landing, comment on (or coordinate with) [`kixel-ai/dotfiles#2005`](https://github.com/kixel-ai/dotfiles/issues/2005) with the exact check context (`Queue build / Build`) and reusable workflow path (`kixel-ai/snek/.github/workflows/queue-build.yml@refs/heads/main`), and track removing `.githooks/pre-push` + flipping `quest.toml` `ci` once the merge queue is live.

4. **Verification (proven vs tested):**
   - **Proven:** No Rattle crate sources or MIR change; all existing 64-bit MIR proofs are unchanged.
   - **Tested only:**
     - Validate both workflow YAML files with `actionlint` (and `zizmor` / `yamllint` if available in Nix) plus `shellcheck` on embedded bash blocks.
     - Run `quest test --tier gate --base origin/main --dry-run` (and a live `quest test --tier gate --base origin/main --fail-fast` with `MBX_LEARNED_INCREMENTAL=false`) locally on `x86_64-linux` to verify diff-scoped task selection against `origin/main`.
     - Verify `just ci` passes cleanly.

## Closes

- [Add minimal .github/workflows/queue.yml for quest-land merge-queue batching](https://github.com/kixel-ai/snek/issues/700)

## Related

- [`kixel-ai/dotfiles#2005`](https://github.com/kixel-ai/dotfiles/issues/2005) - allowlists `queue-build.yml@refs/heads/main`, enrolls `snek` in `quest-land.toml`, and applies `Quest land` / `Queue candidate` rulesets after `kixel-ai/rattle` canary
- [`kixel-ai/rattle#122`](https://github.com/kixel-ai/rattle/issues/122) - upstream `rattle` canary controlling `dotfiles#2005` rollout order (does not block landing dormant workflows in `snek`)

## Hosts

- linux - validates workflow YAML and runs `quest test --tier gate --base origin/main --fail-fast` and `just ci`
- x86_64 - matches the target `public` (`azure-x64`) queue runner architecture
