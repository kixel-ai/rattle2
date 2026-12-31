# [S] Isolate armv7 workflow concurrency groups and bound snek test target concurrency and jobserver tokens

## Goal

Stop [`.github/workflows/armv7.yml`](/.github/workflows/armv7.yml) from oversubscribing the 4-core Raspberry Pi (`public-aarch32`) and from letting `push` events evict pending manual `workflow_dispatch` or weekly `schedule` runs: keep `cancel-in-progress: false` (since GitHub concurrency groups already coalesce pending pushes to 1 running + 1 pending without killing 8–26 minute in-progress runs mid-flight), split the concurrency group by event, use `exec` so manual cancellation or timeout `SIGTERM` reaches `snek`'s process-group cleanup directly, replace `snek test`'s unbounded target fan-out in [`snek/src/tester.rs`](/snek/src/tester.rs) with `process::each` bounded by `target_lanes(cpus, job_count) = (cpus / 4).max(1).min(job_count)` (preserving per-target panic reporting), and fix [`snek/src/tester/scratch.rs`](/snek/src/tester/scratch.rs) to subtract each concurrent Cargo's implicit GNU Make jobserver slot so total concurrent `rustc` jobs never exceed `cpus`.

Non-goals: dropping `armv7-gnu` 32-bit refusal coverage ([`snek/src/testing/targets.rs:396-401`](/snek/src/testing/targets.rs#L396-L401)), adding Raspberry Pi runners, or changing `.github/workflows/armv7.yml` `permissions` (`contents: read`).

## Plan

Decided 2026-12-30 (afk, `/quest-afk`): Keep `push` trigger and `cancel-in-progress: false` on `.github/workflows/armv7.yml` while splitting concurrency groups by event (isolating `workflow_dispatch` and `schedule`) rather than `cancel-in-progress: true` (which would repeatedly kill 8–26m runs during 14–28m merge bursts, starving `main` of push verdicts) or schedule-only, and serialize targets + fix jobserver implicit tokens in `snek/src/tester.rs` (held for `/quest-back` confirmation).

Verified baseline on `main`:
- [`.github/workflows/armv7.yml:4-44`](/.github/workflows/armv7.yml#L4-L44) triggers on `workflow_dispatch`, `push` (`branches: [main]` + 27 `paths`), and weekly `schedule` (`30 2 * * 0`), with `permissions: contents: read` ([`L39-L40`](/.github/workflows/armv7.yml#L39-L40)) and `concurrency: { group: armv7-${{ github.ref }}, cancel-in-progress: false }` ([`L42-L44`](/.github/workflows/armv7.yml#L42-L44)). GitHub Actions concurrency groups already cap pending work at 1 in-progress + 1 pending run (replacing superseded pending runs automatically, observed live on 2026-12-30 when pending run `52758781259` was cancelled by `52762055587`), while live `armv7` runs on `public-aarch32` take 8–26 minutes against a 14–28 minute busy-period merge cadence; setting `cancel-in-progress: true` on `push` would repeatedly kill in-progress runs before completion. However, sharing one `armv7-${{ github.ref }}` group lets a `push` replace a pending `workflow_dispatch` or `schedule` run.
- [`.github/workflows/armv7.yml:59`](/.github/workflows/armv7.yml#L59) runs `nix develop --command sh -eu -c 'rattle/snek.sh fetch && rattle/snek.sh test --strict-targets --target armv7'` without `exec`, so `SIGTERM` on cancellation or timeout can stop at an intermediate shell before reaching `snek`'s `Processes::stop()` signal handler ([`snek/src/tester/process.rs:45-64,81-94`](/snek/src/tester/process.rs#L45-L64)). Note [`rattle/snek.sh:29-30`](/rattle/snek.sh#L29-L30) itself uses `exec cargo run ...` (and [`L15`](/rattle/snek.sh#L15) uses `exec` directly when `SNEK_BIN` is set).
- [`snek/src/testing/targets.rs:388-401`](/snek/src/testing/targets.rs#L388-L401) maps `--target armv7` to two targets (`armv7` / `armv7-unknown-linux-musleabihf` and `armv7-gnu` / `armv7-unknown-linux-gnueabihf`), and [`snek/src/tester.rs:168-186`](/snek/src/tester.rs#L168-L186) spawns one `thread::scope` thread per target with no concurrency bound, running both Cargo builds simultaneously on a 4-core Pi. [`snek/src/tester/process.rs:183-208`](/snek/src/tester/process.rs#L183-L208) already provides bounded `process::each` (note `process::each` joins threads with a generic `a thread panicked` error, whereas `snek/src/tester.rs:181-184` attaches the panicking target's name and still reports other targets' errors).
- [`snek/src/tester/scratch.rs:43-51,99-107`](/snek/src/tester/scratch.rs#L43-L51) pre-fills the shared jobserver FIFO with `cpus` `+` bytes (`jobs.write_all(&vec![b'+'; cpus])`) and sets `MAKEFLAGS=-j --jobserver-auth=fifo:<path>`. Under the GNU Make / Cargo jobserver protocol, each concurrent `cargo` invocation owns 1 implicit job slot before reading from the FIFO, so `L` concurrent Cargos plus `cpus` FIFO tokens permit up to `L + cpus` simultaneous `rustc` jobs (e.g., `2 + 4 = 6` on a 4-core Pi, driving the observed 92.3% CPU PSI stall and load `9.08`).
- [`snek/src/tester/passes.rs:300-305`](/snek/src/tester/passes.rs#L300-L305) already ignores `CARGO_BUILD_JOBS` and excludes `MAKEFLAGS` from pass cache keys, and [`snek/src/tester/test.rs:544-557`](/snek/src/tester/test.rs#L544-L557) excludes `tester.rs` and `tester/scratch.rs` from `DECIDING`, so changing target concurrency and jobserver wiring preserves test pass cache keys.

Implementation steps:

1. **Isolate workflow concurrency groups by event and wire direct `SIGTERM` delivery in [`.github/workflows/armv7.yml`](/.github/workflows/armv7.yml):**
   - Preserve `workflow_dispatch`, `push` (`branches: [main]` + existing `paths`), weekly `schedule`, `permissions: contents: read`, `cancel-in-progress: false`, and `runs-on: [self-hosted, public-aarch32]`.
   - Update `concurrency.group` ([`L42-L44`](/.github/workflows/armv7.yml#L42-L44)) to:
     - `group: armv7-${{ github.event_name }}-${{ github.event_name == 'workflow_dispatch' && github.run_id || github.ref }}`
     - `cancel-in-progress: false`
     so `push` runs still coalesce their single pending slot to the newest `main` tip without killing in-progress 8–26 minute runs mid-flight, while manual `workflow_dispatch` bisect runs and weekly `schedule` runs have isolated groups and cannot be evicted by pushes.
   - Update [`L59`](/.github/workflows/armv7.yml#L59) to `exec` through `nix develop` and the test command (`exec nix develop --command sh -eu -c 'rattle/snek.sh fetch && exec rattle/snek.sh test --strict-targets --target armv7'`; verify during testing that `SIGTERM` forwarded through `rattle/snek.sh` reaches `snek`'s `Processes::stop()` handler cleanly, or pre-build `snek` and `exec` the binary via `SNEK_BIN` if `cargo run` fails to forward `SIGTERM`).

2. **Bound target fan-out with `process::each` in [`snek/src/tester.rs`](/snek/src/tester.rs):**
   - Add a pure helper `target_lanes(cpus: usize, job_count: usize) -> usize` returning `0` when `job_count == 0` and `(cpus / 4).max(1).min(job_count)` otherwise (strictly `1` when `cpus <= 4`, scaling up on larger hosts).
   - Replace the unbounded `thread::scope` loop at [`snek/src/tester.rs:168-186`](/snek/src/tester.rs#L168-L186) with `process::each(&jobs, lanes, ...)`:
     - Wrap `deciding::gate(...)` inside `std::panic::catch_unwind(std::panic::AssertUnwindSafe(...))` inside the closure, converting any panic into `Err(anyhow!("it panicked")).with_context(|| target.name.to_owned())` and wrapping the per-target `Result<GateReport>` in `Ok(...)` so `process::each` never aborts early on a panic or error and preserves exact per-target panic naming and multi-target error aggregation ([`L181-L194`](/snek/src/tester.rs#L181-L194)).
     - Print each `GateReport` immediately as its target completes (recording completed targets even if a later target fails or the run is cancelled).

3. **Account for Cargo's implicit jobserver slot in [`snek/src/tester/scratch.rs`](/snek/src/tester/scratch.rs):**
   - Compute `fifo_tokens(cpus: usize, target_lanes: usize) -> usize` as `cpus.saturating_sub(target_lanes)` so `target_lanes + fifo_tokens <= cpus` holds for every host size (`cpus >= 2` always yields `fifo_tokens >= 1` because `(cpus / 4).max(1) < cpus`; `cpus == 1` yields `target_lanes == 1, fifo_tokens == 0`).
   - Account for the initialization order in [`snek/src/tester.rs:82-145`](/snek/src/tester.rs#L82-L145) (`Scratch::new` and `Processes::new` currently run at [`L85-L88`](/snek/src/tester.rs#L85-L88) before `deciding::parts` filters `jobs` at [`L128-L145`](/snek/src/tester.rs#L128-L145), while `chosen.targets.len()` is known at [`L82`](/snek/src/tester.rs#L82)): either pass `target_lanes(cpus, chosen.targets.len())` to `Scratch::new` (guaranteeing `actual_lanes + fifo_tokens <= cpus`) or write the FIFO tokens once `jobs.len()` is known (guaranteeing exact `actual_lanes + fifo_tokens == cpus` while `Scratch::join` still decides FIFO vs `CARGO_BUILD_JOBS=1` solely from `cpus > 1`).
   - In `Scratch::join` ([`snek/src/tester/scratch.rs:99-107`](/snek/src/tester/scratch.rs#L99-L107)):
     - When `fifo_tokens > 0` (`cpus >= 2`): set `MAKEFLAGS=-j --jobserver-auth=fifo:<path>` and remove any inherited `CARGO_BUILD_JOBS` so Cargo actually uses the shared jobserver instead of ignoring `MAKEFLAGS`.
     - When `fifo_tokens == 0` (`cpus == 1`): set `CARGO_BUILD_JOBS=1` and remove any inherited `MAKEFLAGS` (no FIFO created or exposed) so Cargo never deadlocks on a 0-token jobserver FIFO.

4. **Tests and verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** No `.rt`, `.antt`, or MIR files change; existing 64-bit MIR proofs are unchanged.
   - **SMT-validated (`mir2llvm-tv`, pre-`opt` LLVM IR):** Unchanged.
   - **Tested only:**
     - Add unit tests in [`snek/src/tester/test.rs`](/snek/src/tester/test.rs):
       - `target_lanes` serialization (`== 1`) on `cpus ∈ {1, 2, 3, 4}` vs multi-target scaling on `cpus ∈ {8, 32, 128}`, plus a panic-reporting test confirming a panicking target closure reports the target's name without dropping other targets' errors.
       - Exact `target_lanes + fifo_tokens <= cpus` invariant across `cpus ∈ {1, 2, 4, 8, 32, 128}` and multiple `job_count` values, plus verification of FIFO token count (`b'+'` bytes) when `cpus >= 2` and `CARGO_BUILD_JOBS=1` / no `MAKEFLAGS` (non-deadlock, including a real `cargo` invocation or jobserver probe) when `cpus == 1`.
       - Extend `what_it_started_ends_with_it` ([`snek/src/tester/test.rs:918-950`](/snek/src/tester/test.rs#L918-L950)) or add a companion test verifying that `SIGTERM` terminates child process groups **and** cleans up the run's `.tmp/ci/*` scratch folder (matching `snek/src/tester.rs:88`'s `scratch::remove` cleanup callback).
     - Validate [`.github/workflows/armv7.yml`](/.github/workflows/armv7.yml) YAML and concurrency expressions, and run `just ci`.

## Closes

- [ci(armv7): coalesce push runs and serialize dual Cargo builds to stop starving 4-core pi](https://github.com/kixel-ai/snek/issues/792)

## Related

- [Scope default just ci to changed paths while preserving host-only proof trust](/quest/m9/scope-just-ci-to-changed-paths.md) - complementary CI load reduction for `just ci`
- [Scale prover --threads from host and quest budget without fragmenting cache keys](/quest/m9/scale-prover-threads-from-host-budget.md) - complementary host CPU/memory budgeting for `snek prove`

## Hosts

- linux - runs `snek/src/tester/test.rs` jobserver, lane-serialization, and `SIGTERM` cleanup tests, workflow checks, and `just ci`
- aarch64 - `armv7.yml` executes natively on `public-aarch32` (4-core Raspberry Pi)
