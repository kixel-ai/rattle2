# [S] Bound Miri concurrency to one CPU- and memory-aware budget

## Goal

Bound `snek test --target miri` and `just miri` concurrency to one memory- and CPU-aware interpreter budget without multiplying across Miri target lanes, fragmenting `~/.cache/snek/tests` pass keys, or reducing Miri test or target coverage.

Non-goals: hardcoding `test-threads` in [`.config/nextest.toml`](/.config/nextest.toml) (which bottlenecks 128-core Azure hosts, still multiplies across `target_lanes`, and hashes into `Passes.miri` via `miri::version`), dropping any Miri target or test filter, or editing [`quest.toml`](/quest.toml) / [`scripts/quest_paths.py`](/scripts/quest_paths.py) (handled independently in [`quest-toml-task-budgets-and-cache-scope.md`](/quest/m9/quest-toml-task-budgets-and-cache-scope.md)).

## Plan

Decided 2026-12-31 (orchestrator, `/quest-import` for [`#882`](https://github.com/kixel-ai/snek/issues/882)):
- ✅ Split `#882` into two independently landable `[S]` quests — this Miri concurrency/budget quest (`snek/src/tester/*`, `snek/src/jobs.rs`, `snek/src/heavy.rs`, `just/test.just`) and [`quest-toml-task-budgets-and-cache-scope.md`](/quest/m9/quest-toml-task-budgets-and-cache-scope.md) (`quest.toml`, `scripts/quest_paths.py`) — so each lands independently around different open PRs (`#860`/`#858` vs `#871`), and compute a dynamic CPU+RAM Miri budget injected at exec time rather than hardcoding `test-threads = 4` in `.config/nextest.toml` (rejected: bundling both scopes into one PR blocked on three overlapping PRs; hardcoding `test-threads = 4` in `.config/nextest.toml`, which hurts 128-core Azure hosts, still multiplies by `target_lanes`, and hashes into `Passes.miri`).

Verified baseline on `main`:
- [`snek/src/testing/targets.rs:402-443`](/snek/src/testing/targets.rs#L402-L443): `--target miri` selects 6 targets (`miri`, `miri-scalar`, `miri-i686`, `miri-s390x`, `miri-i586`, `miri-aarch64`), of which 5 (`miri`, `miri-scalar`, `miri-i686`, `miri-s390x`, `miri-aarch64`) execute `miri::interpret` while `miri-i586` runs refusal checks only (`cargo miri test --no-run`).
- [`snek/src/tester.rs:34-40,100-102,173-174`](/snek/src/tester.rs#L34-L40): `cpus = crate::jobs::workers(thread::available_parallelism()?.get())?` and `target_lanes(cpus, 6) = cpus.div_euclid(4).max(1).min(6)`. Because standalone `quest gate` does not set `QUEST_WORKERS`, up to 5 executing Miri targets run in parallel on 24–32+ core hosts.
- [`snek/src/tester/scratch.rs:106-119`](/snek/src/tester/scratch.rs#L106-L119): `Scratch::join` sets `MAKEFLAGS=-j --jobserver-auth=fifo:...` (or `CARGO_BUILD_JOBS=1`), which bounds Cargo compilation only; `cargo-nextest` ignores `MAKEFLAGS` when scheduling test processes.
- [`snek/src/tester/miri.rs:78-88`](/snek/src/tester/miri.rs#L78-L88) (`miri::interpret`) and [`snek/src/tester/cli.rs:129-179`](/snek/src/tester/cli.rs#L129-L179) (`cli::run_cargo`, invoked by `just miri <args>`): neither passes `--test-threads`, so each concurrent `cargo miri nextest run` defaults to `num-cpus` test threads — yielding up to `5 × nproc` simultaneous 350–550 MiB Miri interpreters under [`just/test.just:18`](/just/test.just#L18)'s default `quest gate` (`4 CPU / 4 GiB`).
- [`snek/src/tester/miri.rs:54-60`](/snek/src/tester/miri.rs#L54-L60) (`miri::version`) hashes [`.config/nextest.toml`](/.config/nextest.toml) into `Passes.miri`, and [`snek/src/tester/passes.rs:280-318`](/snek/src/tester/passes.rs#L280-L318) hashes all `NEXTEST*` environment variables because `ignored` ([`L303-L308`](/snek/src/tester/passes.rs#L303-L308)) omits `NEXTEST_TEST_THREADS`.
- [`snek/src/heavy.rs:139-158`](/snek/src/heavy.rs#L139-L158) reads `/proc/meminfo` `MemTotal` (and macOS `hw.memsize`) without checking Linux cgroup v2 `memory.max`.
- Coordinate on claim if still open: [PR #860](https://github.com/kixel-ai/snek/pull/860) overlaps `snek/src/tester/{miri,passes,process,scratch}.rs` and `snek/src/heavy.rs`; [PR #858](https://github.com/kixel-ai/snek/pull/858) overlaps `just/test.just`.

Implementation steps:

1. **Measure peak Miri per-interpreter `VmHWM` and extend host/cgroup memory probing:**
   - Measure peak single-interpreter `VmHWM` on a full `just miri` run to ground the exact MiB/interpreter constant (cited in code comments alongside `#882`'s observed 350–550 MiB range and leaving headroom for Cargo/nextest and concurrent host work).
   - Extend [`snek/src/heavy.rs:139-183`](/snek/src/heavy.rs#L139-L183) with a separate cgroup-aware available-memory helper for the per-process Miri budget that respects finite Linux cgroup v2 `memory.max` limits (walking the process's `/proc/self/cgroup` hierarchy under `/sys/fs/cgroup` and taking the minimum finite limit, capped by `/proc/meminfo` `MemTotal`) alongside macOS `hw.memsize`. Keep host-wide `HeavySlots` (`host_slots` in [`snek/src/heavy.rs:139-151`](/snek/src/heavy.rs#L139-L151)) reading host `MemTotal` / `hw.memsize` directly (never the cgroup limit), matching [`scale-prover-threads-from-host-budget.md`](/quest/m9/scale-prover-threads-from-host-budget.md) so a constrained cgroup cannot shrink `~/.cache/snek/heavy-slots/0..count` and serialize unrelated processes on the host.

2. **Compute one CPU- and memory-aware `miri_threads` budget with fail-closed overrides:**
   - Derive one total Miri interpreter budget `miri_budget >= 1` from `crate::jobs::workers(...)` ([`snek/src/jobs.rs:79-90`](/snek/src/jobs.rs#L79-L90)) capped by the host/cgroup available memory divided by the measured MiB/interpreter constant.
   - Support explicit override via `--jobs` / `SNEK_JOBS` and `SNEK_MIRI_JOBS` (precedence: `SNEK_MIRI_JOBS` > `--jobs` / `SNEK_JOBS` > derived CPU+RAM cap), failing closed on `0`, empty, non-UTF-8, or non-integer values in [`snek/src/jobs.rs`](/snek/src/jobs.rs).

3. **Eliminate `target_lanes × test-threads` multiplication and pass `--test-threads` dynamically:**
   - In [`snek/src/tester.rs:173-185`](/snek/src/tester.rs#L173-L185), stop `Tool::Miri` targets from multiplying `miri_budget` across parallel lanes: serialize `Tool::Miri` targets so 1 active Miri target receives the full `miri_budget` (best wall-clock per crate and lowest contention; refusal-only `miri-i586` needs no interpreter slots), or divide `miri_budget` across active Miri lanes so `active_miri_lanes × per_lane_test_threads <= miri_budget` with at least `1` thread per active lane.
   - Pass `--test-threads <N>` dynamically on the `cargo miri nextest run` CLI in [`miri::interpret`](/snek/src/tester/miri.rs#L77-L88); do **not** hardcode `test-threads` in [`.config/nextest.toml`](/.config/nextest.toml).
   - In [`cli::run_cargo`](/snek/src/tester/cli.rs#L129-L179), when `target.tool == Tool::Miri` and `words.cargo` invokes `nextest run` without an explicit `--test-threads` or `-j` flag (before `--`), inject `--test-threads <miri_budget>` by default while passing explicit caller flags through untouched.

4. **Preserve `~/.cache/snek/tests` pass-key invariance across concurrency budgets:**
   - Add `"NEXTEST_TEST_THREADS"` to `ignored` in [`snek/src/tester/passes.rs:303-308`](/snek/src/tester/passes.rs#L303-L308) so ambient `NEXTEST_TEST_THREADS` never fragments `~/.cache/snek/tests` keys.
   - Keep [`.config/nextest.toml`](/.config/nextest.toml) free of `test-threads` so `miri::version` ([`snek/src/tester/miri.rs:54-60`](/snek/src/tester/miri.rs#L54-L60)) emits identical `Passes.miri` digests across hosts and budgets. Update [`snek/src/tester/test.rs:413-478`](/snek/src/tester/test.rs#L413-L478) if any new file is added under `snek/src/tester/`.

5. **Tie `just miri`'s `quest gate` reservation and runtime interpreter budget to one value:**
   - Because standalone `quest gate` does not export `QUEST_WORKERS`, update [`just/test.just:18`](/just/test.just#L18) so `just miri` computes one host-aware budget `N` (honoring explicit `SNEK_MIRI_JOBS` when set, otherwise bounded by host/cgroup CPUs and RAM so it fits both 24–32 core workstations and 128-core Azure hosts without oversubscription) and passes **that same** `N` to both `quest gate --cpus "$N" --memory "${MEM}G"` (where `MEM` is derived from `N` × measured MiB/interpreter plus headroom) and `SNEK_MIRI_JOBS="$N"` for `snek test --target miri`. That guarantees the gate reservation and spawned interpreter concurrency always agree instead of defaulting to `4 CPU / 4 GiB` or letting an uncapped `snek` run exceed its gate reservation.

6. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged (no `.rt`, `.antt`, MIR, or `mir2llvm` edits).
   - **Tested only:** `cargo test -p snek tester::` (and `jobs::` / `heavy::`) covering CPU+RAM+cgroup v2 `memory.max` budget sizing (plus verifying `HeavySlots::host_slots` remains host-sized and unaffected by cgroup `memory.max`), fail-closed `SNEK_MIRI_JOBS` / `SNEK_JOBS` validation, `active_miri_lanes × per_lane_test_threads <= miri_budget`, `cli::run_cargo` default `--test-threads` injection and explicit-flag passthrough, `passes::settings` ignoring `NEXTEST_TEST_THREADS`, and `~/.cache/snek/tests` pass-key invariance across worker counts; plus a live `just miri -E 'package(slab)'` run confirming bounded concurrent `miri` child count matching the `quest gate` reservation, and `just ci`.

## Related

- [perf: bound miri concurrency and adopt quest task-cache to cut 2,029 CPU-h/7d gate burn](https://github.com/kixel-ai/snek/issues/882) - parent issue (closed by `quest-toml-task-budgets-and-cache-scope.md`)
- [Declare quest.toml task resource budgets and narrow setup cache blast radius](/quest/m9/quest-toml-task-budgets-and-cache-scope.md) - sibling `#882` quest for `quest.toml` and `scripts/quest_paths.py`
- [Scale prover --threads from host and quest budget without fragmenting cache keys](/quest/m9/scale-prover-threads-from-host-budget.md) - related host/cgroup budget and cache-key-invariance work in `snek/src/jobs.rs` and `snek/src/heavy.rs`
- [PR #860](https://github.com/kixel-ai/snek/pull/860) - overlapping edits in `snek/src/tester/{miri,passes,process,scratch}.rs` and `snek/src/heavy.rs`
- [PR #858](https://github.com/kixel-ai/snek/pull/858) - overlapping edits in `just/test.just`

## Hosts

- linux - measures Miri `VmHWM`, tests cgroup v2 `memory.max` parsing, runs `cargo test -p snek tester::`, live `just miri -E 'package(slab)'`, and `just ci`
