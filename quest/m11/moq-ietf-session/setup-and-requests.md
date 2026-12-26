# [M] Port IETF moq-transport setup, requests, and updates

## Goal

Port `moq-transport`'s `SETUP`, bidirectional control request lifecycle, request ID monotonicity/limits, `REQUEST_UPDATE`, and error/GOAWAY handling into modular single-owner sans-IO Rattle crates (~1,000 LOC each) integrated into [`rattle/moq_ietf_session`](/rattle/moq_ietf_session), proven panic-free, total, and bounded.

## Plan

- Split into small crates (`<= 1,000` LOC each) under `rattle/` (e.g., `ietf_setup`, `ietf_requests`) reusing `moq_ietf`, `session_parts`, and `session_streams`.
- Prove `#![never_panics]`, `#![total]`, strict request-ID parity/monotonicity and max-request bounds, bounded peer buffering, single stream close, and `progress` contracts on request queues.
- Wire into `moq_ietf_session` and verify with two-endpoint `klaw` tests (exhausting stream/request limits) plus bidirectional interop tests against `moq-net`'s IETF driver in `parity/wire` (debug, release, ASan, Miri).
- **Trust base:** Rattle proves 64-bit MIR only; `mir2rs` and interop tests are tested only. Run `just mir --upload` and `just ci`.

## Hosts

- linux - proving the new Rattle crates and uploading MIR requires `x86_64` Linux
- x86_64
