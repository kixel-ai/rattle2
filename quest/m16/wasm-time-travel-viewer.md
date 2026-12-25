# [M] WASM linear-memory time-travel debugger and trace viewer

## Goal

Compile the composed three-layer deterministic simulator ([`full-stack-sim.md`](/quest/m12/protocol-liveness/full-stack-sim.md): `kuic_connection` → `moq_session::Endpoint` → `moq_jitter::Jitter`) to `wasm32-unknown-unknown`, exposing a single-copy `WebAssembly.Memory` linear-memory snapshot/restore API (`O(memory size)`, independent of tick or object count, with bounded forward replay from the nearest keyframe) and a minimal zero-install static HTML trace viewer so developers and agents can scrub lossy/stall traces backward and forward packet-by-packet without adding `Clone` or serialization machinery to any Rattle crate.

Non-goals: running fuzzing inside the browser (stays native Rust in `sim/`), replaying raw encrypted production UDP pcaps without keylogs, or shipping a hosted backend service.

## Plan

Decided 2026-12-25: ✅ build a `wasm32` linear-memory snapshot engine plus a minimal static HTML trace viewer over the same WASM module and JSON trace format (rejected: staying strictly headless with no HTML viewer; implementing time-travel snapshots in `mir2js`'s JS object graph).

- **WASM linear-memory snapshot engine (`wasm32-unknown-unknown`):**
  - Export a thin `wasm32` facade around `full-stack-sim.md` (accepting JSON scenario/trace events, stepping by tick/packet, and returning structured JSON cross-layer state inspection).
  - Implement single-copy keyframe snapshots on the host side by copying `WebAssembly.Memory` directly (`new Uint8Array(memory.buffer.slice())` every $K$ ticks, plus restoring `new Uint8Array(memory.buffer).set(snapshot)` and bounded deterministic forward stepping from the nearest keyframe — cost scales only with linear-memory size, not tick or object count, with zero `Clone`/serde changes to Rattle crates and zero hidden allocations inside the WASM module after rewind).
  - Verify bit-identical state equality after arbitrary backward rewind + forward replay across lossy/reordering/path-migration/stall scenarios in Node and headless Chromium, and measure snapshot MB per 1,000 ticks and zero linear-memory growth on repeated rewinds.
- **Minimal zero-install static HTML trace viewer:**
  - Build a self-contained static page (zero backend, loads the local `.wasm` + JS glue) that loads any JSON trace emitted by `sim/`'s headless CLI or built-in failure scenarios and scrubs packet-by-packet across:
    - **QUIC (`kuic_connection`):** packet timeline (lost/reordered/retransmitted), CWND, bytes in flight, PTO timers, key phase.
    - **MoQ (`moq_session` + `track_engine` + `kixel_node`):** active streams, credit/backpressure, slab cache occupancy, group evictions/resets, announcements, GOAWAY state.
    - **Playout (`moq_jitter`):** queued frames, playout deadlines, margin/drift stats, late drops, sync-frame recovery.
  - Follow the quest guide's user-facing launch rule: when this lands, file a GitHub issue asking the maintainer to try and promote the viewer.
- **Verification & docs:**
  - Test the headless `wasm32` rewind/replay suite in Node/headless Chromium in `just ci` (`quest.toml`), and document in [`README.md`](/README.md) that the viewer and simulator test cross-layer behavior (not an unbounded proof, and using 32-bit checked `.strict` arithmetic on `wasm32` unless certified by `verdict32`).

## Required

- [Full-stack kuic_connection, moq_session, and moq_jitter simulator](/quest/m12/protocol-liveness/full-stack-sim.md) - supplies the composed 3-layer simulator and canonical JSON event-trace format
