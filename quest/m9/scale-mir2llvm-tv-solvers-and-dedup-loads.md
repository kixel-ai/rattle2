# [M] Scale mir2llvm-tv solvers, memoize goal extraction, and deduplicate package loads

## Goal

Eliminate the structural bottlenecks in [`mir2llvm-tv`](/mir2llvm-tv) that currently split validation into `--fast` vs `mir2llvm-tv-heavy` (`10 CPUs`, `31 GiB`) and drove nightly demotion — scaling SMT solving to host hardware limits, removing $O(G \cdot F \cdot |\text{DAG}|)$ goal-extraction blowup, and removing 2–6× redundant `.rpkg.zst` loads per crate — so full `--all-targets` SMT validation runs fast enough to return to blocking `tier = "gate"` and retire `--fast`.

Non-goals: weakening SMT soundness, dropping `Bitwuzla` or `Z3` dual-solver racing, changing SMT-LIB2 semantics, skipping negative controls (`mir2llvm-tv/tests/controls.rs`), or conflating pre-`opt` SMT validation with post-`opt` LLVM verification.

## Plan

Decided 2027-01-02 (maintainer, `/quest-plan` root-causes & physics-limits audit):
- ✅ Fix `mir2llvm-tv`'s solver concurrency cap (`PAIRS = 4`), static batch subprocess churn, unmemoized `unknowns()` traversal, per-target redundant package reloads, and per-token IR parser allocations directly, with a measured re-promotion trigger to bring `[tests.mir2llvm-tv-heavy]` back into blocking `tier = "gate"` and delete `--fast` once wall time and RSS fit gate budgets (rejected: leaving `mir2llvm-tv --all-targets` permanently split/demoted to nightly as a workaround for a 4-pair cap and redundant parsing).

Verified baseline on `main`:
- [`mir2llvm-tv/src/smt.rs:785-806`](/mir2llvm-tv/src/smt.rs#L785-L806) hardcodes `const PAIRS: usize = 4` (max 8 solver processes, idling >90% of a 128-core host unless `SNEK_JOBS` is explicitly set; `QUEST_WORKERS`/`CARGO_BUILD_JOBS` can only lower it, never raise it).
- [`mir2llvm-tv/src/smt.rs:607-733, 811-843`](/mir2llvm-tv/src/smt.rs#L607-L733) chunks questions statically (`BATCH = (200, 16)`) with no difficulty scheduling or per-query work-stealing, spawns 2 fresh solver processes + 6 OS threads per batch, recursively spawns a fresh surviving solver for leftovers (`L699-L708`), and spawns another fresh process per refuted goal in `model()` (`L716-L733`).
- [`mir2llvm-tv/src/smt.rs:514-537`](/mir2llvm-tv/src/smt.rs#L514-L537) recomputes `unknowns(terms, fact)` from scratch for every fact in `facts` on every `Walk::must()` call (`mir2llvm-tv/src/walk.rs:416`), turning goal extraction into $O(G \cdot F \cdot |\text{DAG}|)$ repeated traversals.
- [`mir2llvm-tv/src/coverage.rs:411-430`](/mir2llvm-tv/src/coverage.rs#L411-L430) calls `package(&entry.path)` independently for every `(crate, target, variant)` entry (`linux-x64`, `wasm32`, `x86-64-v3`, `simd128`, `units`, `linux-arm64`, `windows-x64`), reloading, decompressing, hashing, and double-parsing `.rpkg.zst` 2–6× per crate.
- [`mir2llvm-tv/src/llvm.rs:638-680`](/mir2llvm-tv/src/llvm.rs#L638-L680) lexes emitted LLVM IR by allocating a heap `String` per token.

Implementation steps:

1. **Profile baseline and compute hardware limits:**
   - Measure `mir2llvm-tv --all-targets` wall time, CPU time, peak RSS, walk vs solve breakdown, unique question count, and per-phase flamegraph/timings (`package load`, `IR emit + parse`, `lockstep + question()`, `solver race`) on Linux (`x86_64` and `aarch64`).
   - Compute hardware limits: `available_parallelism()` (bounded by `QUEST_WORKERS` / `--jobs` / host RAM) solver throughput vs observed queries/sec and memory/worker.

2. **Persistent core-scaled solver pool with dynamic work-stealing ([`mir2llvm-tv/src/smt.rs`](/mir2llvm-tv/src/smt.rs)):**
   - Scale solver pairs from effective CPU budget (`solver_jobs` > `SNEK_JOBS` > `QUEST_WORKERS` > `available_parallelism()`, bounded by safe per-solver RSS headroom) instead of capping at `PAIRS = 4`.
   - Replace per-batch subprocess spawning with persistent Z3 + Bitwuzla worker pairs communicating interactively over stdin/stdout `(push 1) ... (check-sat) (pop 1)` (flushing per query or micro-batch), pulling individual questions from a shared work-stealing queue (longest/hardest queries scheduled first or dynamic stealing to eliminate tail stragglers).
   - Keep dual-solver race semantics intact (canceling/draining or racing cleanly; detecting contradictions fail-closed; restarting a worker cleanly on crash/timeout with fail-closed error reporting if a solver exits unexpectedly) and reuse a live solver for `(get-value ...)` on `sat` instead of spawning a third process in `model()`.

3. **Memoize `unknowns()` and optimize lockstep/question extraction ([`mir2llvm-tv/src/smt.rs`](/mir2llvm-tv/src/smt.rs), [`mir2llvm-tv/src/walk.rs`](/mir2llvm-tv/src/walk.rs), [`mir2llvm-tv/src/lockstep.rs`](/mir2llvm-tv/src/lockstep.rs)):**
   - Memoize `unknowns(terms, T)` per `Terms` arena (or cache `(fact, unknowns)` once when each fact is added to `State.facts`) so `smt::question()` never retraverses unchanged fact sub-DAGs on every goal.
   - Profile `lockstep::check()` and `State` cloning at branches (`lockstep.rs:66-112`); apply only measured structural wins (e.g., persistent/Rc fact sharing or avoiding redundant full-function re-walks when learned facts don't affect earlier blocks).

4. **Deduplicate per-crate package loads and eliminate IR lexer token allocations ([`mir2llvm-tv/src/coverage.rs`](/mir2llvm-tv/src/coverage.rs), [`mir2llvm-tv/src/llvm.rs`](/mir2llvm-tv/src/llvm.rs)):**
   - Load each unique crate's `Package` once into an `Arc<Package>` (preserving fail-closed `rattle_ir::proof::package` hash verification) and share it across all target/feature/unit entries for that crate in `Run::check()`.
   - Switch `mir2llvm-tv/src/llvm.rs` lexer tokens from owned `String` to zero-copy `&str` slices over the IR buffer (avoiding millions of per-token heap allocations).

5. **Measure A/B gains and evaluate gate re-promotion:**
   - Run ≥5 alternating A/B trials via `quest gate` comparing `mir2llvm-tv --all-targets` wall time, CPU seconds, peak RSS, and identical goal/verdict counts (0 regressions). Keep only changes with measured gains.
   - Update `[tests.mir2llvm-tv-heavy]` `cpus`/`memory` reservations in [`quest.toml`](/quest.toml) to measured values; if `--all-targets` wall time and peak RSS fit comfortably within `tier = "gate"` budgets (replacing `--fast` + nightly-only `--all-targets` without regressing gate latency), re-promote `--all-targets` back to `tier = "gate"` and retire `--fast` (and update `docs/testing.md`).

6. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged.
   - **SMT-validated (`mir2llvm-tv`, pre-`opt` LLVM IR):** `mir2llvm-tv --check-coverage --all-targets` validates every covered crate/target with zero weakened checks or new exceptions; all planted-bug negative controls in `mir2llvm-tv/tests/controls.rs` and `mir2llvm-tv/tests/terms.rs` still catch every bug.
   - **Tested only:** solver worker restart/contradiction/timeout unit tests in `mir2llvm-tv/src/smt/test.rs`, ≥5 alternating A/B trials via `quest gate`, `cargo test -p mir2llvm-tv`, and `nix develop --command just ci`.

## Related

- [Move heavy non-PR-blocking validation suites to Quest nightly and release-gate tiers](/quest/m9/tier-heavy-gate-checks-to-nightly-and-release.md) - temporary nightly tiering for `mir2llvm-tv-heavy` to re-promote once fast
- [Fast rattle-ir package loading, mir2rs build pipeline, and parallel C/FFI builds](/quest/m9/fast-rattle-ir-loading-and-build-pipeline.md) - companion `rattle-ir` libzstd + single-pass JSON speedup that further cuts `mir2llvm-tv` startup
- [Port mir2llvm-tv to native Rattle](/quest/m24/rattle-mir2llvm-tv.md) - native Rattle port should adopt this persistent-worker + memoized architecture directly

## Hosts

- linux - profiles and benchmarks `mir2llvm-tv --all-targets` with Z3 and Bitwuzla
- aarch64 - verifies `azure-arm` gate wall-time and peak RSS targets
- x86_64 - verifies `x86_64` parity and solver scaling
