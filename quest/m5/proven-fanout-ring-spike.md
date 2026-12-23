# [L] Spike a proven lock-free fanout ring in Rattle with eviction, max-age, and route switches

## Goal

Revisit `moq`'s closed fanout-ring experiment (`moq#13172`) in native Rattle using proven atomics, `std::slot::Slots`, and `std::algebra::Half` ghost state—adding the eviction, max-age expiry, and route-switch semantics that `moq#13172` omitted—and benchmark whether it retains the 4-worker (159k → 110k) and 16-worker (232k → 125k) instructions/frame wins while beating or complementing per-worker engines.

## Plan

- Implement a native-Rattle single-writer / multi-reader lock-free fanout ring over `std::slot::Slots` and Rattle's atomic primitives, using `std::algebra::Half` (or custom monotonic ghost log) so unlocked readers prove slot immutability and sequence validity without locking.
- Include full production semantics from day one: overwrite/eviction with safe lag detection, max-age expiry, and clean route-switch handoff without stranded readers or use-after-overwrite.
- Prove memory safety, `#![never_panics]`, slot-lifetime invariants, and lag-detection correctness in Rattle (testing planted race/wraparound/eviction bugs to verify Rattle refuses them), and translate through `mir2rs`.
- Verify concurrency under Miri / `klaw` / Loom-style exhaustive interleavings and benchmark `swole sim` instructions/frame at 1, 4, and 16 workers against `moq-net` and `per-worker-engines-spike`.

## Related

- [Spike one single-owner Rattle engine per worker joined by queues](/quest/m5/per-worker-engines-spike.md)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
