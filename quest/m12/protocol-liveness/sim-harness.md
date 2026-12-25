# [M] Reusable dual-engine sim/ harness (klaw + seeded adversarial sim)

## Goal

Build a reusable workspace verification crate (`sim/`) whose sans-IO protocol adapters, adversarial fault primitives, and invariant predicates drive both **exhaustive `klaw 0.6` model checking** (small finite bounds, safety + `Fair` liveness) and a **seeded adversarial discrete-event simulator** (large realistic scale with deterministic trace shrinking), and migrate [`generated/kuic_streams/tests/endpoints.rs`](/generated/kuic_streams/tests/endpoints.rs) onto it.

## Plan

Decided 2026-12-24:
- ✅ Build a shared dual-engine `sim/` harness (exhaustive `klaw` + seeded adversarial simulator sharing one set of adapters, fault models, and invariants) rather than copy-pasting per-crate `World` boilerplate or leaving large-scale tests as ad-hoc scripts (rejected: `klaw`-only harness leaving ad-hoc random scripts behind; per-crate standalone models).
- ✅ Target `klaw 0.6` now without blocking on `kixel-ai/klaw`'s planned `quest/m1/graph-properties` (`recoverable`, `eventually_within`, `once`/`since`), and design predicate hooks cleanly to adopt those operators once shipped (rejected: gating `rattle2` quests on `klaw` m1 via `## Waiting`).

- **Core dual-engine architecture (workspace crate `sim/`):**
  - Define clean sans-IO adapter traits (`Peer` / `ProtocolNode`: `step`, `next_deadline`, `poll_out`, `invariants`) so any protocol suite registers once and runs under:
    1. **Exhaustive `klaw` driver (`Machine` + `Explore` + `Fair` + `Property`):** checks invariants, quiet states, `.cover()` witnesses, `.audit()` soundness checks, and temporal liveness (`eventually`, `leads_to`, `settles`, `steps_settle`).
    2. **Seeded discrete-event simulator (`SeededSim`):** deterministic SplitMix64/ChaCha schedule over larger topologies (4–16 nodes, real CWND, 100s of streams/groups, 10k+ steps) running the exact same invariant predicates and bounded-time liveness assertions, plus greedy event-trace shrinking on failure to emit a minimal reproducible regression trace.
- **Shared adversarial fault primitives:**
  - **`PacketFabric<P>`:** canonical `BTreeMap<P, u8>` multiset of in-flight packets (collapses arrival-order permutations in `klaw`), supporting bounded drop/duplication/reorder budgets, link up/down partitions, ordered-stream lanes (replacing duplicated logic in [`generated/session_model.rs`](/generated/session_model.rs)), and `MtuBlackHole(limit)` (dropping packets above `limit` to exercise PMTUD and `kuic_loss` `black_hole`).
  - **`RelativeClock`:** next-deadline jumping (`FireTimer(node)`) with bounded peer clock skew (`|clock[a] - clock[b]| <= max_skew`) and `min_time` timestamp rebasing (`t -> t - min_clock`) so periodic timers (PTO, keepalive, token refresh, drain) form closed finite SCCs in `klaw::Checker::live` instead of diverging to infinity.
  - **`FaultAlloc` (deterministic OOM injection):** thread-local fault-injecting `#[global_allocator]` (generalizing [`generated/moq_route/tests/edits.rs`](/generated/moq_route/tests/edits.rs)'s `Counting` allocator) that fails `rt::allocate`/`reallocate` on deterministic `InjectOom(node)` events to verify `specs/Allows.antt` (`fallible_allocations`) crates never abort, leak slabs, or wedge credit, and recover once OOM clears.
  - **`CrashRestart` controller:** reusable fault driver for graceful drain, `KillProcess(node)`, successor spawn, and reconnect transitions.
- **Proving ground — migrate `kuic_streams`:**
  - Replace the ad-hoc PRNG loop in [`generated/kuic_streams/tests/endpoints.rs`](/generated/kuic_streams/tests/endpoints.rs) with `sim/` tests covering both:
    - Exhaustive `klaw` liveness over tiny windows (`1–2` streams, loss/reorder/dup) checking `EveryByteDeliveredOnceInOrder` and `NoFlowControlDeadlock` (including planted dropped-`MAX_DATA`-wake negative control).
    - Seeded large-scale stress preserving (and improving) the existing randomized multi-stream throughput coverage.
- **Verification:** run `sim/` unit tests + `.audit()` + `kuic_streams` exhaustive and seeded suites in `just ci` (`quest.toml`), keeping exhaustive `klaw` bounds fast enough for CI and documenting all bounds and assumptions clearly as tested (not unbounded proofs).

## Related

- [Opt-in structural Clone, Eq, and Hash snapshots in mir2rs](/quest/m12/protocol-liveness/mir2rs-snapshots.md) - enables $O(1)$ state cloning and merging for owned Rattle cores inside `sim/`
- [Multi-endpoint kuic_connection and kuic_endpoint liveness](/quest/m12/protocol-liveness/kuic-connection-endpoint.md) - downstream consumer of `sim/`'s packet fabric and relative clock
