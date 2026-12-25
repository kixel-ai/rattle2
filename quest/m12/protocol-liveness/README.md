# Multi-endpoint protocol liveness with klaw and adversarial simulation

## Goal

Verify multi-endpoint progress, temporal liveness, congestion and flow-control deadlock freedom, OOM recovery, and crash/restart handoff across Rattle's sans-IO `kuic` and `moq` cores using a shared dual-engine verification harness (exhaustive [`klaw`](https://github.com/kixel-ai/klaw) model checking + seeded adversarial discrete-event simulation) backed by opt-in `mir2rs` structural state snapshots, while keeping exhaustive-within-bounds testing strictly distinct from Rattle's unbounded MIR proofs.

Non-goals: unbounded mathematical liveness proofs in Rattle/AnTT, replacing Tokio/QUIC integration tests, or blocking `rattle2` verification on unreleased `klaw` features.

## Plan

- **Remove the `mir2rs` snapshot bottleneck:** add opt-in structural `Clone + Eq + Hash` emission in [`mir2rs`](/mir2rs) for acyclic owned `Drop` types so `klaw` explores translated Rattle state machines directly in $O(1)$ per step with exact state merging instead of full-history replay.
- **Unify fault injection and invariants in one `sim/` crate:** share sans-IO adapters, canonical multiset packet fabric, relative-time clock skew, deterministic OOM allocation fault injection (for `specs/Allows.antt` crates), and crash/restart drivers between exhaustive `klaw` (small finite domains, Tarjan SCC liveness) and a seeded adversarial simulator (realistic multi-node/multi-MB scale with trace shrinking).
- **Start on `klaw 0.6` now:** build the multi-endpoint suites (`kuic_connection`+`kuic_endpoint`, `moq_route` mesh, cross-layer `kuic_streams`+`moq_session`, end-to-end relay handoff, and full 3-layer `kuic_connection` → `moq_session` → `moq_jitter` deterministic CLI/trace simulation) without waiting on `kixel-ai/klaw`'s planned `quest/m1/graph-properties` (`recoverable`, `eventually_within`, `once`/`since`), adopting those operators once shipped to drop ghost flags and simplify outage/OOM recoverability.
- **Verify every suite with planted-bug negative controls:** every liveness and safety rule must catch a deliberately planted protocol bug with a shortest counterexample/lasso, and every `klaw` model must pass `.audit()` on a small instance.
