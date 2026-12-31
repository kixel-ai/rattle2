# [S] Move queue-build.yml to public-linux-arm64 and add scheduled x86-64 nightly

## Goal

Switch [`.github/workflows/queue-build.yml`](/.github/workflows/queue-build.yml) from `runs-on: [self-hosted, public]` (`azure-x64`) to `runs-on: [self-hosted, public-linux-arm64]` (`azure-arm`, admitted in `kixel-ai/dotfiles#2123`) to relieve `azure-x64` CPU saturation and reuse warm ARM64 `mbx` caches, AND add a scheduled read-only x86-64 nightly workflow (`.github/workflows/x86-nightly.yml`) so x86-64-only gate checks that ARM64 skips are still run automatically on `main`.

Non-goals: running dual x86-64 + ARM64 jobs on every merge-queue candidate, loosening runner-group allowlist checks in `queue-build.yml`, or changing `[tests.prove]` host-only proof trust (`cache = false`).

## Plan

Decided 2026-12-31 (maintainer, `/quest-import` for [`#822`](https://github.com/kixel-ai/snek/issues/822), revising the 2026-12-29 `#735` runner pick):
- ✅ Switch `.github/workflows/queue-build.yml` to `runs-on: [self-hosted, public-linux-arm64]` **and** add a scheduled x86-64 nightly workflow covering x86-64-only `prove` (`rattle/test_runner.sh`, `[foreign]` crates, `native_klaw_lifecycle`) and `avx2`/`no-avx2`/`no-fma` SIMD targets (rejected: switching `queue-build.yml` to ARM64 with zero automated x86-64 CI on `main`; keeping `queue-build.yml` on saturated `azure-x64`).

Verified baseline on `main`:
- `kixel-ai/dotfiles#2123` merged on 2026-12-31 admitting `kixel-ai/snek/.github/workflows/queue-build.yml@refs/heads/main` to `public-linux-arm64.kixel-ai`.
- [`.github/workflows/queue-build.yml:26`](/.github/workflows/queue-build.yml#L26) currently pins `runs-on: [self-hosted, public]` (and its header comment at [`L3`](/.github/workflows/queue-build.yml#L3) says x86-64 `public`).
- No scheduled x86-64 workflow exists in `.github/workflows/` today (only [`.github/workflows/armv7.yml`](/.github/workflows/armv7.yml) runs on a schedule).
- On ARM64 Linux, [`quest.toml:255-296`](/quest.toml#L255-L296) skips `rattle/test_runner.sh` (native verified x86-64 `snek_runner`, tamper detection, `SNEK_SEED_CACHE`, and `--unsafe-rust-runner` refusal), `[foreign]` crates (`grep -L '^\[foreign\]'`), and `native_klaw_lifecycle`; [`rattle/test.sh:264,457`](/rattle/test.sh#L264) skips its x86-64-only checks in `[tests.prove-end-to-end]` (modified `rattle`/library refusal and `prove --o3 --notes`); and [`snek/src/testing/targets.rs:444-448`](/snek/src/testing/targets.rs#L444-L448) skips `avx2`, `no-avx2`, and `no-fma` (while gaining `neon`).

Implementation steps:

1. **Move `queue-build.yml` to `public-linux-arm64`:**
   - Update [`.github/workflows/queue-build.yml:26`](/.github/workflows/queue-build.yml#L26) to `runs-on: [self-hosted, public-linux-arm64]` and update the header comment at [`L3`](/.github/workflows/queue-build.yml#L3). Keep all ref/workflow guards, `id-token: write`, `mbx` checks, `QUEST_GATE_PRIORITY: 1`, and diff-scoped `quest test --tier gate --base "$BASE" --fail-fast` intact.
   - Add `public-linux-arm64` to `self-hosted-runner.labels` in [`.github/actionlint.yaml`](/.github/actionlint.yaml) so `actionlint` accepts the new label.
   - Check cold full-`prove` wall time on `azure-arm` under load (see [`prove-concurrency-under-quest-workers.md`](/quest/m9/prove-concurrency-under-quest-workers.md), which recorded ~6,384 s at `QUEST_WORKERS=1`) against `queue-build.yml`'s 60-minute `timeout-minutes` budget, raising the timeout (up to the queue's 90-minute ceiling) if needed or noting the bound.
2. **Add `.github/workflows/x86-nightly.yml`:**
   - Follow [`.github/workflows/armv7.yml`](/.github/workflows/armv7.yml)'s read-only structure (`permissions: contents: read`, `workflow_dispatch` + daily `schedule` cron, `concurrency` keyed by event/ref with `cancel-in-progress: false`, `if: github.repository == 'kixel-ai/snek' && github.ref == 'refs/heads/main'`, `runs-on: [self-hosted, public]`, `timeout-minutes: 90`).
   - Run the x86-64-only coverage inside `nix develop --command`:
     - `prove` and `prove-end-to-end` on x86-64 (via `quest test --tier gate --all --filter prove` / `prove-end-to-end`, or reusing the exact commands from `[tests.prove]` and `[tests.prove-end-to-end]` so `rattle/test_runner.sh`, `[foreign]` crates, `native_klaw_lifecycle`, and `rattle/test.sh`'s x86-64-only blocks stay covered without drift).
     - x86-64 SIMD target matrix: `rattle/snek.sh test --strict-targets --target avx2 --target no-avx2 --target no-fma` (matching [`snek/src/testing/targets.rs:444-448`](/snek/src/testing/targets.rs#L444-L448)).
   - Check `kixel-ai/dotfiles` runner-group allowlists (`repo-settings` skill): if `public` requires explicit workflow-ref admission for `x86-nightly.yml@refs/heads/main`, file a follow-up issue in `kixel-ai/dotfiles` in PR `## Follow-ups`.
3. **Update docs and `quest.toml`:**
   - Run `just quest-paths` if any workflow path list references `.github/workflows/*` and update [`docs/development.md`](/docs/development.md) / [`docs/testing.md`](/docs/testing.md) where the merge-queue runner or x86-64 CI coverage is described.
4. **Verification (proven vs SMT-validated vs tested):**
   - **Proven / SMT-validated:** unchanged (CI workflow and docs only; verified x86-64 MIR proving continues on x86-64 nightly and x86-64 hosts).
   - **Tested only:** validate YAML syntax / action pins (SHA-pinned checkout matching `queue-build.yml` and `armv7.yml`) and `actionlint`, run the exact x86-nightly commands locally on `x86_64-linux` under `nix develop`, verify `scripts/quest_paths.py --check`, `just docs`, and `just ci`.

## Closes

- [ci: move queue-build.yml main merge-queue job from x86 public to public-linux-arm64 (azure-arm)](https://github.com/kixel-ai/snek/issues/822)

## Related

- [Dynamically follow live quest worker share in snek prove without changing proven snek_schedule](/quest/m9/prove-concurrency-under-quest-workers.md) - governs cold full-`prove` wall time on `azure-arm` under `QUEST_WORKERS=1` vs `queue-build.yml`'s timeout

## Hosts

- linux - verifies x86-64 nightly commands and ARM64 queue-build compatibility
- x86_64 - runs the x86-64 nightly prove + SIMD commands locally before landing
