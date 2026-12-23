# [M] Spike one single-owner Rattle engine per worker joined by queues

## Goal

Empirically test whether sharding single-owner Rattle engines one-per-worker thread (joined by bounded SPSC/MPSC queues and zero shared state locks) beats `moq-net`'s shared-state relay architecture at 1, 4, and 16 workers, settling whether a shared lock-free fanout ring is even needed.

## Plan

- Build a runnable multi-worker benchmark harness (over `rattle/slab` and the single-owner track/fanout engine pattern) where each worker owns its local state with `&mut self` and communicates cross-worker publishes, subscribes, route switches, and evictions via bounded message queues with explicit backpressure/drop policies.
- Prove the per-worker core's panic-freedom, `#[total]` step bounds, and linear message/lease accounting in native Rattle (keeping queue transport/thread spawning in thin Rust, tested under TSan/ASan/Miri on the single-threaded core).
- Benchmark instructions/frame (`swole sim`) and wall-clock throughput on a `chat`-style multi-worker fanout workload at 1, 4, and 16 workers against `moq-net`, documenting exact cross-worker copy costs, tail latency, and memory overhead vs the shared lock-free ring alternative.

## Related

- [Spike and prove single-owner MoQ Track Engine with linear Owed tokens](/quest/m5/track-engine.md)
- [Measure the proven fanout ring inside moq-relay](/quest/m5/proven-fanout-ring-spike.md). `just fanout-bench` has a workload that this can share

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
