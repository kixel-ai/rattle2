# [M] Cross-layer kuic_streams and moq_session flow-control liveness

## Goal

Compose real translated [`kuic_streams::Endpoint`](/rattle/kuic_streams) and [`moq_session::Endpoint`](/rattle/moq_session) instances directly in `sim/` (removing the mocked-stream blind spot of [`generated/session_model.rs`](/generated/session_model.rs)) to exhaustively check cross-layer flow-control and backpressure deadlock freedom under tight shared QUIC connection `MAX_DATA` and `MAX_STREAMS` windows, plus seeded multi-track stress.

## Plan

Decided 2026-12-24: ✅ verify cross-layer `kuic_streams` + `moq_session` composition on `mir2rs` snapshots + `sim/` using `klaw 0.6` now (rejected: relying solely on mocked-`Lane` `moq_session` models that cannot observe shared connection-level QUIC flow-control starvation).

- **Cross-layer adapter in `sim/`:**
  - Wire two peers, each owning a real `moq_session::Endpoint` stacked directly atop a real `kuic_streams::Endpoint`, joined by `sim/`'s `PacketFabric` (loss, reorder, duplicate) and `RelativeClock` (session deadlines, auth expiry, drain timers).
  - Configure intentionally tight shared QUIC limits (`send_window`, connection `receive_window`, `stream_receive_window`, `max_bi`, `max_uni`) so media group streams directly contend with MoQ control, announce, subscribe, and GOAWAY streams.
- **Exhaustive `klaw` properties (`Fair` + `Checker::live` + `.audit()`):**
  - `ControlStreamNotStarvedByMedia`: `Property::leads_to` ensuring `GOAWAY`, `UNSUBSCRIBE`, `SUBSCRIBE_UPDATE`, and auth-expiry closes still reach the peer even when unconsumed media groups saturate QUIC connection-level `MAX_DATA` or `MAX_STREAMS`.
  - `NoCrossLayerCreditDeadlock`: two endpoints with tiny connection/stream windows always deliver every subscribed group or terminate cleanly with a valid reason — never wedging with unread bytes stuck behind a blocked control stream.
  - `BoundedMemoryAndOomRecovery`: exercise `FaultAlloc` OOM injection on fallible paths and verify zero panics, zero slab leaks, and recovery once OOM clears.
  - `.cover()` witnesses proving the search actually reaches saturated `MAX_DATA`, saturated `MAX_STREAMS`, concurrent `GOAWAY` + group writes, and stream resets.
- **Seeded adversarial simulation:**
  - Multi-track, multi-group stress with bursty publishers, slow readers, mid-stream unsubscribes, and lossy/reordered QUIC packets checking all invariants and bounded-time completion.
- **Negative controls & CI:**
  - Plant cross-layer bugs (e.g., failing to prioritize/flush control frames when media fills `send_window`, or dropping a `Wake::Read` → `give_back` credit return) and confirm `klaw` produces a shortest lasso counterexample.
  - Wire into `quest.toml` CI gate and document exact bounds and tested-vs-proven status in [`README.md`](/README.md).

## Required

- [Opt-in structural Clone, Eq, and Hash snapshots in mir2rs](/quest/m12/protocol-liveness/mir2rs-snapshots.md) - enables direct snapshotting of stacked `kuic_streams` + `moq_session` state
- [Reusable dual-engine sim/ harness (klaw + seeded adversarial sim)](/quest/m12/protocol-liveness/sim-harness.md) - supplies packet fabric, relative clock, OOM injector, and dual engines

## Related

- [Multi-endpoint kuic_connection and kuic_endpoint liveness](/quest/m12/protocol-liveness/kuic-connection-endpoint.md) - adds full QUIC handshake, loss recovery, and congestion control beneath streams
