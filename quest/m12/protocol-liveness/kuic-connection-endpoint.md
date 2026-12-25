# [L] Multi-endpoint kuic_connection and kuic_endpoint liveness

## Goal

Verify full sans-IO QUIC multi-endpoint progress, handshake completion, congestion and flow-control deadlock freedom, concurrent key-update liveness, PMTUD black-hole recovery, and endpoint CID demux/Retry correctness across real translated `kuic_connection` and `kuic_endpoint` cores in `sim/` (both exhaustive `klaw` and seeded multi-MB/BBR3/CUBIC adversarial simulation).

## Plan

Decided 2026-12-24: ✅ build full `kuic_connection` + `kuic_endpoint` multi-endpoint verification on `mir2rs` snapshots + the shared `sim/` dual-engine harness using `klaw 0.6` now (rejected: leaving `quest/m10/README.md` with ad-hoc per-crate `klaw` scripts).

- **Exhaustive `klaw` model in `sim/`:**
  - Build on [`kuic_connection`](/README.md#a-connection-for-rust) and [its first model](/generated/kuic_connection/tests/endpoints/model.rs), which picks what is lost and runs each schedule from the start.
  - Wire real `kuic_endpoint` (managing server admission, Retry tokens, and CID demux) + 2 `kuic_connection` endpoints (plus a 2-client scenario for CID collision/retirement/migration) over `sim/`'s `PacketFabric` (loss, reorder, duplicate, `MtuBlackHole`) and `RelativeClock` (PTO, idle, pacing, key-phase timers, bounded peer clock skew).
  - Configure minimal finite bounds (tiny CWND = 1–2 MSS, tiny stream/connection windows, small bounded loss/dup/key-update budgets, mock/deterministic crypto provider) and verify `.audit().exact()` on a small instance plus `.cover()` witnesses for tail loss, PTO fire, zero-window block, MTU black hole, and simultaneous key update.
  - **Safety invariants:**
    - `EachByteDeliveredOnceInOrder`, `CidMapsToAtMostOneConnection`, `RetiredCidNeverReused`, `AmplificationLimitRespected` (≤3x unvalidated bytes), `NoKeyNonceReuse`.
  - **Temporal liveness properties (`Fair` + `Checker::live`):**
    - `HandshakeCompletes` (`Property::eventually`): under strong fairness of packet delivery and weak fairness of transmit/PTO, client and server reach established state (with and without Retry).
    - `NoCongestionDeadlock` (`Property::leads_to`): with CWND = 1 packet and tail loss, PTO breaks the stall so queued bytes are eventually acknowledged or the connection cleanly hits idle timeout.
    - `NoFlowControlDeadlock` (`Property::leads_to`): with tiny stream and connection receive windows and dropped `MAX_DATA`/`MAX_STREAM_DATA`, `STREAM_DATA_BLOCKED` + PTO unblock progress until all stream bytes arrive.
    - `KeyUpdateLiveness` (`Property::leads_to`): concurrent key phase updates from both sides under packet reorder converge to the new phase and retire previous keys.
    - `MtuBlackHoleRecovery`: dropping packets above a shrunk path MTU triggers black-hole detection (`kuic_loss` `black_hole`), drops oversized probes/datagrams, and restores stream delivery.
    - `OomRecovery`: exercise `FaultAlloc` OOM injection on fallible paths and verify zero aborts and recovery once memory returns.
- **Seeded adversarial simulation in `sim/`:**
  - Realistic multi-MB transfers across BBR3 and CUBIC (`kongest`), 20% loss + burst reorder + path migration + MTU black hole + multiple concurrent clients on one `kuic_endpoint`, checking all invariants and throughput/completion bounds with trace shrinking on failure.
- **Negative controls & CI:**
  - Plant bugs (drop PTO re-arming, drop `MAX_DATA` wake on `give_back`, drop `STREAM_DATA_BLOCKED` emission, fail to lift amplification limit upon address validation) and verify `klaw` catches every single one with a shortest lasso.
  - Wire into `quest.toml` CI gate and document exact bounds, fairness assumptions, and tested-vs-proven status in [`README.md`](/README.md).

## Required

- [Opt-in structural Clone, Eq, and Hash snapshots in mir2rs](/quest/m12/protocol-liveness/mir2rs-snapshots.md) - enables direct snapshotting of `kuic_connection` and `kuic_endpoint` state
- [Reusable dual-engine sim/ harness (klaw + seeded adversarial sim)](/quest/m12/protocol-liveness/sim-harness.md) - supplies packet fabric, relative clock, OOM injector, and dual engines
- [Port and prove kuic's endpoint](/quest/m10/kuic-endpoint.md) - provides the translated `kuic_endpoint` crate
