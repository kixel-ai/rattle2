# [M] Eliminate quadratic loops in proven snek kernel crates

## Goal

The three algorithmic bottlenecks in the kept 6-crate verified `snek` kernel (`snek_schedule`, `snek_plan`, and `snek_ledger`) run in near-linear `O(V + E)` / `O(N log N)` time with all existing soundness theorems preserved, keeping total native kernel decision time under 100 ms on a 500-crate (~6,500-step) workspace so [cutting over `m12`](/quest/m12/snek-native-rattle.md) never regresses speed at scale.

Non-goals: scaling `snek_maker` or `snek_manifest` (both retired by [Trim m12 native Rattle TCB to the 6 proven kernel crates](/quest/m12/snek-kernel-trim.md)), writing the native I/O shell or switching the default binary (handled in [snek-native-rattle.md](/quest/m12/snek-native-rattle.md)), or changing any verdict or cache-key contract.

## Plan

Decided 2026-12-25: ✅ upgrade the kept verified kernel crates (`snek_schedule`, `snek_plan`, `snek_ledger`) off quadratic scans and deep clones and re-prove their theorems as a prerequisite to `m12`'s default native cutover, while dropping `snek_maker` and `snek_manifest` scaling since those crates are retired from the TCB (rejected: cutting `m12` over with `O(S^2)`/`O(C^2 * I^2)` scans intact; scaling retired planner/manifest crates).

- **`rattle/snek_schedule` (`O(S^2)` -> `O(V + E)` + weighted concurrency budget):**
  - Replace the full `0..self.marks.len()` scan in [`Schedule::next`](/rattle/snek_schedule/src/schedule.rt) with precomputed producer-to-consumer `waiters`, per-step unresolved input counters (`remaining`), and rank-bucketed ready queues.
  - Extend `Schedule` and its `IsSound` invariant from a flat `running <= jobs` count to a step-weighted budget (`running_weight <= budget`, matching the heavy vs light step weights in [snek-scale-status.md](/quest/m9/snek-scale-status.md) so `m12` keeps weighted parallelism after cutover), and extend `parity/tests/schedule` to compare both uniform and weighted schedules step-for-step against Rust `Session`.
  - Keep every soundness theorem in `rattle/snek_schedule/specs/Story.antt` and `Ledger` proven by Rattle (tying `remaining`, `running_weight`, and queue membership to `marks` via a ghost invariant so an invalid queue entry or budget overrun is ruled out by proof).
- **`rattle/snek_plan` (`O(C^2 * I^2)` -> linear in unique steps & sorted inputs):**
  - Replace quadratic `are_in`/`are_apart` in [`covers.rt`](/rattle/snek_plan/src/covers.rt) with `O(I)` single-pass scans over sorted inputs, and memoize verified library `Planned` step-tuples across claims in one plan so shared dependencies are verified once per run while keeping `Covers` proven.
- **`rattle/snek_ledger` (eliminate per-transition deep clones):**
  - Add a zero-copy `has_asked(&self, id)` readiness check in [`ledger.rt`](/rattle/snek_ledger/src/ledger.rt) so `is_ready()` stops cloning `Toolchain`, `command`, `outputs`, and all `inputs` on every `passed`/`found`/`failed`/`missed` call, and index output lookups cleanly.
- **Proven vs tested:**
  - **Proven** by Rattle (64-bit MIR): all existing theorems of `snek_schedule`, `snek_plan`, and `snek_ledger` continue to hold with zero new axioms.
  - **Tested:** exact step-order and verdict parity across `parity/tests/{schedule,plan,ledger}`, all planted bugs in both code and specs, and a 500-crate / ~6,500-step benchmark timing all three crates (verifying `<100 ms` total decision time at `opt-level = 1` and in Rattle's native x86-64 binary).

## Related

- [Sub-second snek status, O(V+E) weighted Rust scheduler, and multi-crate check](/quest/m9/snek-scale-status.md) - matching `O(V + E)` scheduler in Rust `snek`
- [Trim m12 native Rattle TCB to the 6 proven kernel crates](/quest/m12/snek-kernel-trim.md) - retires `snek_maker` and `snek_manifest`
- [Move snek's proof kernel to a native Rattle runner](/quest/m12/snek-native-rattle.md) - requires this quest before switching the default on x86-64 Linux

## Hosts

- linux - proving `rattle/snek_*` in Rattle requires x86-64 Linux
- x86_64
