# [M] Multi-router moq_route mesh convergence and loop-freedom in sim/

## Goal

Replace static recorded-trace settlement checks on [`rattle/moq_route`](/rattle/moq_route) with exhaustive `klaw` multi-router safety and convergence verification (3–4 `moq_route::Node`s) plus seeded 8–16 router adversarial simulation in `sim/`, checking forwarding loop freedom, claim conservation, drain migration, and settlement under asynchronous reordering and link churn.

## Plan

Decided 2026-12-24: ✅ build multi-router `moq_route` liveness on `mir2rs` structural snapshots + the shared `sim/` dual-engine harness using `klaw 0.6` now (rejected: keeping only static recorded scripts in `generated/moq_route/tests/moq.rs`).

- **Exhaustive `klaw` model (3–4 `moq_route::Node` instances in `sim/`):**
  - Topologies: 3-node triangle (cyclic backup path) and 4-node diamond (asymmetric costs + draining intermediate relay), connected over `sim/`'s bounded asynchronous links with peer connect/disconnect, origin announce/unannounce, cost/priority edits, and GOAWAY/drain events.
  - Use direct `mir2rs` snapshotted `moq_route::Node` state (zero history replay) and `klaw`'s `.canonical()` symmetry reduction for safety checks on symmetric topologies, plus `.audit().exact()` on a small instance.
  - **Safety invariants (checked at every intermediate state, even mid-reconvergence):**
    - `NoForwardingLoop`: following `forward()` across all live nodes never forms a cycle.
    - `NoPhantomClaim`: once an origin withdraws and all in-flight updates drain, no node retains a claim for it.
    - `ScopedRightsEnforced`: no node advertises or forwards a broadcast outside a peer's `Role::Scoped` prefixes.
  - **Temporal liveness properties (`Fair` + `Checker::live`):**
    - `MeshSettles` (`Property::settles`): once topology edits stop, all routers reach `is_settled` with empty wire queues.
    - `RouteConvergesToReachable` (`Property::leads_to`): every subscriber eventually sees a valid route iff a live non-draining path to the origin exists.
    - `DrainMigratesWithoutBlackHole`: draining relay B while relay C stays live leaves subscribers converging onto C without wedging.
- **Seeded adversarial simulation (8–16 routers in `sim/`):**
  - Drive random link flaps, partition/heal cycles, concurrent prefix reshapes, and cost oscillations over 10k+ steps, checking the same safety invariants at every step and bounded-step convergence after each quiet period.
  - Exercise `FaultAlloc` OOM injection on any fallible `moq_route` paths to confirm zero aborts and recovery after OOM clears.
- **Negative controls & CI:**
  - Plant at least two bugs (e.g., dropping loop-detection chain propagation or dropping withdrawal flush on disconnect) and confirm `klaw` catches each with a shortest trace/lasso.
  - Wire into `quest.toml` CI gate and update [`README.md`](/README.md) noting exact model bounds (tested within finite bounds, distinct from Rattle's MIR and Agda route-algebra proofs).

## Required

- [Opt-in structural Clone, Eq, and Hash snapshots in mir2rs](/quest/m12/protocol-liveness/mir2rs-snapshots.md) - allows `moq_route::Node` directly in `klaw` state without replay
- [Reusable dual-engine sim/ harness (klaw + seeded adversarial sim)](/quest/m12/protocol-liveness/sim-harness.md) - supplies shared fabric, clock, OOM injector, and dual engines
