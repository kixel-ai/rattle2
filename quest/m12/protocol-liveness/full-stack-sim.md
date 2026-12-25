# [L] Full-stack kuic_connection, moq_session, and moq_jitter simulator

## Goal

Compose the proven sans-IO transport, session/track/route, and playout layers (`kuic_connection` → `moq_session::Endpoint` → `moq_jitter::Jitter`) directly on top of `sim/` into one deterministic two-endpoint simulator with an agent-first headless JSON CLI, portable event-trace format, and seeded adversarial cross-layer fuzzer/shrinker that hunts QUIC↔MoQ↔jitter emergent stalls and starvation.

Non-goals: raw encrypted production UDP pcap replay (requires TLS keylogs and application-call timestamps), browser-hosted fuzzing (stays native Rust), or re-checking already-proven single-crate invariants at runtime.

## Plan

Decided 2026-12-25: ✅ gate directly on `quest/m10/kuic-connection.md` so the simulator builds once on the real QUIC loss-recovery/congestion/PTO path rather than maintaining a throwaway `kuic_streams`-only adapter (rejected: starting immediately on `kuic_streams` without loss recovery or CWND).

- **Three-layer sans-IO composition inside `sim/`:**
  - Wire two peers, each owning:
    1. **Transport:** real translated `kuic_connection` driven by deterministic toy TLS and deterministic cleartext/XOR packet & header keys (matching `rattle/kuic_packets_script/src/tls.rt` and `toys.rt`) so every packet, frame, CWND change, PTO timer, and key update is deterministic, fast, and inspectable.
    2. **Session + tracks + routes:** real translated `moq_session::Endpoint` (which already embeds `track_engine::Engine` and `kixel_node::Node`), wired onto `kuic_connection`'s streams and datagrams.
    3. **Playout:** real translated `moq_jitter::Jitter`, consuming frames from `moq_session`'s track reader stamped with virtual arrival times from `sim/`'s `RelativeClock`.
  - Reuse `sim/`'s `PacketFabric` (loss, burst loss, reorder, duplication, link partitions, path migration, `MtuBlackHole`), `RelativeClock` (timers and bounded peer clock skew), and `FaultAlloc` (OOM injection) with zero duplicated fabric code.
- **Agent-first headless JSON CLI and portable trace format:**
  - Expose a deterministic CLI binary (`sim-cli` or `sim` subcommand) accepting JSON scenario configs and trace scripts (`step`, `inject_loss`, `partition`, `migrate_path`, `publish_group`, `subscribe`, `advance`, `inspect`, `replay`, `shrink`), emitting structured JSON snapshots of cross-layer state (QUIC CWND/in-flight/PTO/key-phase, MoQ active streams/cache occupancy/evictions/resets/GOAWAY, `moq_jitter` queued/dropped/late/deadline/margin stats).
  - Keep the JSON event-trace schema self-contained so the downstream `wasm32` linear-memory time-travel viewer consumes identical traces.
- **Seeded adversarial cross-layer stress and invariants (tested, not unbounded proof):**
  - Hunt emergent cross-layer bugs that single-crate proofs cannot state:
    - QUIC congestion/PTO stall cascading into `moq_session` old-group reset loops or control-stream starvation under saturated `MAX_DATA`/`MAX_STREAMS`.
    - `moq_track` cache eviction + mid-stream unsubscribe/update racing with retransmitted QUIC stream frames.
    - Burst loss / reordering / path migration interacting with `moq_jitter` playout deadlines, clock drift estimation, and post-loss sync-frame recovery.
  - Run greedy event-trace shrinking on any invariant violation to output a minimal reproducible JSON trace.
- **Negative controls & CI:**
  - Plant at least three cross-layer faults in the adapter/driver (e.g., failing to prioritize MoQ control writes when media fills QUIC `send_window`, delaying `moq_session::advance` past `due()` so old groups never reset, or feeding unadjusted arrival timestamps into `moq_jitter` causing spurious `Lag`/`Drift` refusal) and verify the simulator catches and shrinks each into a minimal trace.
  - Wire a bounded deterministic seed suite into `just ci` (`quest.toml`) and document clearly in [`README.md`](/README.md) what is proven per crate vs. tested end-to-end across layers.

## Required

- [Port and prove kuic's connection](/quest/m10/kuic-connection.md) - provides the translated `kuic_connection` crate for the transport layer
- [Reusable dual-engine sim/ harness (klaw + seeded adversarial sim)](/quest/m12/protocol-liveness/sim-harness.md) - supplies `PacketFabric`, `RelativeClock`, `FaultAlloc`, and trace shrinking

## Related

- [Cross-layer kuic_streams and moq_session flow-control liveness](/quest/m12/protocol-liveness/kuic-moq-session.md) - exhaustive `klaw` flow-control check on the stream layer
- [Multi-endpoint kuic_connection and kuic_endpoint liveness](/quest/m12/protocol-liveness/kuic-connection-endpoint.md) - exhaustive `klaw` check on QUIC transport and endpoint admission
- [WASM linear-memory time-travel debugger and trace viewer](/quest/m16/wasm-time-travel-viewer.md) - compiles this simulator to `wasm32` with single-copy linear-memory snapshot rewind and a static HTML viewer
