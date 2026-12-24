# [M] Investigate pinning, linear Futures and cancellation-safety proofs

## Goal

Determine whether Rattle's built-in pinning (`&pin mut`, `pin` fields, `PinBox`, `PinDyn`), linear `Future<level m>` (`fn finish(pin self)`), `canceled { .. }` cancellation-safety clauses and `ghost suspends` are worth using for `moq-net` / `kuic` / `moq-relay` async state machines—and whether `mir2rs` should ever translate coroutines or keep sans-IO `&mut self` cores.

## Plan

- Prototype one realistic MoQ async task (e.g. a `moq-lite` track publisher/subscriber loop or `moq-relay` graceful drain/handoff task) as a Rattle `async fn` with `#[total]` (`ghost suspends`) and a non-trivial `canceled { .. }` invariant (proving no leaked slab ref, stranded reader, or unclosed stream if dropped at any `.await`), plus a linear `Future` using `fn finish(pin self)`.
- Compare proof size, readability and runtime ergonomics side-by-side with the sans-IO `&mut self` approach in [moq-sessions-sansio-spike](/quest/m11/moq-sessions-sansio-spike.md).
- Inspect what MIR coroutines (`rattle/compiler/proving/statements/README.md`, `mir2rs`) emit and estimate the complexity and trust-base cost of translating coroutines in `mir2rs` (and `mir2js`) vs restricting `async fn` to native Rattle binaries (`native_relay`, future Rattle-native `moq-relay`).
- Deliver a clear go/no-go decision on `mir2rs` coroutine support and where `canceled` proofs belong.

## Related

- [Spike moq-lite's session as a proven state machine](/quest/m11/moq-sessions-sansio-spike.md) - sans-IO `&mut self` baseline to compare against
- [Relay cluster links, handoff and shutdown](/quest/m11/moq-edge-protocols-and-relay/relay-handoff.md) - cancellation-sensitive drain/handoff flows

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
