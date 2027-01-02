# [S] Fix just miri double-quest-gate budget collapse

## Goal

Eliminate the double-`quest gate` feedback loop in [`just/miri.sh:9-14`](/just/miri.sh#L9-L14) introduced by [PR #921](https://github.com/kixel-ai/snek/pull/921) so `just miri` scales Miri interpreters to the real host/outer budget (up to `MIRI_MOST = 32`) instead of throttling itself to the default inner `quest gate` reservation (`--cpus 4 --memory 4G`), and route all Miri runs in [`just/test.just:19-21`](/just/test.just#L19-L21) through the same budget.

Non-goals: changing `MIRI_MIB` / `MIRI_REST_MIB` / `MIRI_MOST` constants or replacing `HeavySlots` / nextest wrapper scripts unless needed by measurement.

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-plan` PR audit + `--role advice`):
- ✅ Split the `#921` Miri budget fix into its own `[S]` `m9` quest gated by an upfront empirical measurement of `quest gate rattle/snek.sh test --miri-budget` (rejected: bundling with unrelated host/runner fixes or guessing without measuring the inner gate's `QUEST_WORKERS`/cgroup output).

Verified baseline on `main`:
- [`just/miri.sh:9`](/just/miri.sh#L9) runs `budget=$(quest gate rattle/snek.sh test --miri-budget)` under a default `quest gate` (`--cpus 4 --memory 4G`), which sets `QUEST_WORKERS=4` (and any default cgroup limit).
- [`snek/src/jobs.rs:84, 150-165`](/snek/src/jobs.rs#L84) caps `miri()` by `workers(usize::MAX)` (which honors `QUEST_WORKERS`) and `heavy::memory_limit()`, clamping `(4096 - 9216) / 1024` to `1` interpreter (or `4` without a cgroup cap) while still emitting `mib = 10240` (`10 GiB`) even on hosts with `< 10 GiB` total RAM.
- [`just/test.just:19-21`](/just/test.just#L19-L21) runs `strict_provenance_on_both_pointer_widths` under a default `quest gate` outside `just/miri.sh`'s budget and `SNEK_MIRI_JOBS`.

Implementation steps:

1. **Measure the live bug first:**
   - Record the exact output of `quest gate rattle/snek.sh test --miri-budget` vs running `snek test --miri-budget` outside the inner `quest gate` on Linux (x86-64 and ARM64) and record the numbers in the PR body.
2. **Fix `just/miri.sh`, `snek/src/jobs.rs`, and `just/test.just`:**
   - Ensure `snek` is built inside `quest gate` (e.g. a cheap build-only step or `rattle/snek.sh --build-only`) and then invoke the built `snek` binary directly **outside** the default 4-CPU/4-GiB `quest gate` to compute `--miri-budget` against the real outer environment (`SNEK_MIRI_JOBS` / host cores / outer cgroup or `MemTotal`).
   - On hosts with `< 10 GiB` available memory, cap the requested `--memory` to available host memory (or fail clearly if below minimum) instead of requesting more memory than the machine has.
   - Route `just miri`'s `strict_provenance_on_both_pointer_widths` check (`just/test.just:19-21`) under the same `SNEK_MIRI_JOBS`/budget reservation.
3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged.
   - **Tested only:** unit tests in `snek/src/jobs.rs` covering small-memory hosts and ambient `QUEST_WORKERS`, shell check of `just/miri.sh`, `just fix`, and `nix develop --command just ci`.

## Related

- [PR #921](https://github.com/kixel-ai/snek/pull/921) - introduced `just/miri.sh` and `snek test --miri-budget`

## Hosts

- linux - empirically measures `quest gate` vs outer `--miri-budget` and runs `just ci`
- macos - verifies `just/miri.sh` budget output under `hw.memsize`
