# [M] End-to-end relay restart and handoff liveness

## Goal

Compose real translated `moq_handoff` (`Old`/`New`), `moq_drain`, `moq_route::Node`, `moq_session::Endpoint`, and `moq_dialer` cores in `sim/` to exhaustively check zero-orphan socket handoff, graceful client migration, bounded drain termination, and clock-skew tolerance under arbitrary `KillOld`/`KillNew` crashes and restarts, plus seeded multi-client rolling-restart stress.

## Plan

Decided 2026-12-24: ✅ verify full end-to-end relay handoff (`moq_handoff` + `moq_drain` + `moq_route` + `moq_session` + `moq_dialer`) in `sim/` on `mir2rs` snapshots using `klaw 0.6` now (rejected: keeping [`generated/moq_relay/tests/handoff.rs`](/generated/moq_relay/tests/handoff.rs)'s isolated boolean-drain handoff model as the only restart check).

- **Composed 3-actor world in `sim/`:**
  - **Old Relay:** `moq_handoff::Old` + `moq_drain` + `moq_route::Node` + `moq_session::Endpoint`.
  - **New Relay:** `moq_handoff::New` + `moq_route::Node` + `moq_session::Endpoint` (spawnable up to bounded `starts` times after failed handoffs).
  - **Client:** `moq_dialer` + `moq_session::Endpoint` subscribing to a live broadcast through Old Relay and migrating on `GOAWAY` or transport loss.
  - Driven by `sim/`'s `CrashRestart`, `PacketFabric`, and `RelativeClock` with bounded clock skew (`±Δ` between Old Relay's drain clock, New Relay's patience clock, and Client's GOAWAY/reconnect clock).
- **Exhaustive `klaw` properties (`Fair` + `Checker::live` + `.audit()`):**
  - `NoSocketOrphan` (safety): every listening socket has a live owner or is in-flight to a live successor unless both sides were killed in an unavoidable cut window (matching and strengthening `handoff.rs` with real listener acceptance).
  - `GracefulMigrationNoUnexplainedDrop` (`Property::eventually`): when no abrupt kill occurs, Old Relay issues one `GOAWAY` + deadline, New Relay confirms all sockets and advertises routes, Client migrates via `moq_dialer` to New Relay without losing track visibility, and Old Relay exits cleanly.
  - `OldRelayExitsByDeadlineEvenIfClientStalls` (`Property::leads_to`): even if a malicious or stalled client ignores `GOAWAY`, Old Relay closes sessions and exits once its drain deadline expires.
  - `ClientRecoversAfterKill` (`Property::leads_to`): if Old Relay is killed after New Relay serves (or New Relay is killed before confirm and Old takes back), Client reconnects and resumes delivery.
  - `ClockSkewTolerance`: verify graceful handoff succeeds across bounded positive/negative clock skew between Old Relay and Client.
- **Seeded adversarial simulation:**
  - Rolling restarts across 3–4 chained relay generations with 8+ concurrent clients, mid-handoff kills, delayed socket batches, and skewed clocks, verifying zero leaked sessions/sockets and bounded recovery time.
- **Negative controls & CI:**
  - Plant bugs (premature `Old` retire before `New` confirms, stalled client preventing drain exit, missing `GOAWAY` reconnect trigger in `moq_dialer`) and confirm `klaw` catches every one with a shortest trace/lasso.
  - Wire into `quest.toml` CI gate and document exact model bounds and tested-vs-proven boundaries in [`README.md`](/README.md).

## Required

- [Opt-in structural Clone, Eq, and Hash snapshots in mir2rs](/quest/m12/protocol-liveness/mir2rs-snapshots.md) - enables direct snapshotting of composed relay/session/route/dialer state
- [Reusable dual-engine sim/ harness (klaw + seeded adversarial sim)](/quest/m12/protocol-liveness/sim-harness.md) - supplies crash/restart, fabric, relative clock skew, and dual engines
