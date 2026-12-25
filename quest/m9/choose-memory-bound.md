# [XS] Bound record/choose.py fork-worker memory by cgroup and phase

## Goal

Keep `just record` (specifically [`record/choose.py`](/record/choose.py)) comfortably within workstation `background.slice` memory headroom on high-core hosts (such as 24-core `desktop` with 30 GiB `MemoryHigh`, 32-core `fedora`, and 64-core `azure-x64`) by measuring peak RSS on `moq_wire`, bounding default `LANES` from Linux cgroup v2 memory limits and `MemAvailable`, and separating the `lane` and `choose` worker pools so `Shape.known` caches do not stack on top of `choose()` bitmasks — while preserving byte-identical `rattle/<crate>/mir/cases.txt` outputs and the explicit `LANES` environment override.

Non-goals: auditing [`justfile`](/justfile) or [`rattle/snek.sh`](/rattle/snek.sh) for "per-case `quest gate` churn" (verified false premise: `rattle/snek.sh` never invokes `quest gate`, `justfile` has no per-case `quest gate` loops, and host gate contention is owned by [`ci-speedup`](/quest/m9/ci-speedup/README.md) and [`split-justfile-and-fast-paths`](/quest/m9/dag-and-conflicts/split-justfile-and-fast-paths.md)), changing the case-selection algorithm or `cases.txt` format, or reintroducing the deleted `record/chosen/choose.py`.

## Plan

Context from triage of [#361](https://github.com/kixel-ai/rattle2/issues/361):
- [PR #343](https://github.com/kixel-ai/rattle2/pull/343) deleted `record/chosen/choose.py` (which accumulated all case bitmasks in a single parent `found` dict) and replaced it with [`record/choose.py`](/record/choose.py), which writes per-batch pickles to disk, adds `KEPT = 4_000_000` / `INPUTS = 256`, and supports a `LANES` env var.
- However, [`record/choose.py`](/record/choose.py) still sets `LANES = int(os.environ.get("LANES", max(1, (os.cpu_count() or 2) // 2)))` (12 on `desktop`, 16 on `fedora`, 32 on `azure-x64`) with no memory/cgroup cap, caches up to `KEPT = 4_000_000` counter entries per `Shape` × 2 builds inside every forked worker, and submits `choose()` to the same `ProcessPoolExecutor(LANES, fork)` pool while `SHAPES` and `Shape.known` remain resident.

Implementation:

- **Reproduce and explain the number first:**
  - On x86-64 Linux, measure before-change peak tree RSS (parent + forked workers, e.g. via cgroup `memory.peak` or `/proc` RSS sampling) and wall time of `just record moq_wire` through `quest gate`, breaking down `lane()` (`Shape.known`) vs `choose()` (`code`/`counts`/`reached`/`often`) memory.
- **Memory-bounded default `LANES` ([`record/choose.py`](/record/choose.py)):**
  - Extract a small pure helper that computes default worker count when `LANES` is unset: read the tightest numeric Linux cgroup v2 `memory.high` / `memory.max` along `/proc/self/cgroup` up to `/sys/fs/cgroup` and `/proc/meminfo` `MemAvailable`, reserve headroom for the host/parent, divide by the measured per-worker peak RSS (with a conservative ceiling so 32–64 core hosts do not spawn excessive workers), and clamp to `[1, max(1, (os.cpu_count() or 2) // 2)]`.
  - Preserve explicit `LANES=<n>` override (failing loudly if `< 1` or non-integer).
- **Separate `lane()` and `choose()` pools and bound `Shape.known` ([`record/choose.py`](/record/choose.py)):**
  - Run all `lane()` batches in the first `ProcessPoolExecutor(LANES, multiprocessing.get_context("fork"))` block, let that pool shut down to release all worker `Shape.known` memory, clear `SHAPES` and `builds` in the parent, and then run `choose()` across functions in a second `ProcessPoolExecutor(min(LANES, len(found)), multiprocessing.get_context("fork"))` block (each worker inherits zero `SHAPES` state).
  - If before/after measurement shows per-worker `Shape.known` (`KEPT = 4_000_000`) still dominates peak RSS across `LANES`, scale `KEPT` inversely with `LANES` (or lower the per-worker cap) so total cache footprint stays bounded without noticeably hurting wall time.
- **Verification (tested, not proven):**
  - Add automated unit tests (run by `cargo test -p record` under `[tests.tools]` or `python3 -m unittest` invoked from `record/src/test.rs`) covering cgroup v2 hierarchy traversal (`memory.high`, `memory.max`, `"max"` sentinel, missing files), `MemAvailable` fallback, and explicit `LANES` env override/validation.
  - Re-measure `just record moq_wire` peak RSS and wall time via `quest gate` on x86-64 Linux, confirm `rattle/moq_wire/mir/cases.txt` is byte-identical, and run `just ci`.

## Hosts

- linux - `record/choose.py` executes x86-64 Linux instrumented Rust test binaries and reads Linux cgroup v2 / `/proc/meminfo`
- x86_64

## Closes

- [#361](https://github.com/kixel-ai/rattle2/issues/361)

## Related

- [Eliminate CI lock convoys, warm-check overhead, and test harness stalls](/quest/m9/ci-speedup/README.md) - owns CI/host gate contention and warm-check overhead
- [Split justfile into domain modules and add scoped local fast-path recipes](/quest/m9/dag-and-conflicts/split-justfile-and-fast-paths.md) - owns `justfile` organization and scoped inner-loop recipes
