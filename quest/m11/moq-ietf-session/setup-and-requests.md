# [M] Finish IETF moq-transport setup, requests, and updates

## Goal

Finish the remaining GOAWAY surface, request-limit scenes, and dedicated wire interop for the setup and request state already ported into modular single-owner sans-IO Rattle crates integrated into [`rattle/moq_ietf_session`](/rattle/moq_ietf_session).

## Plan

- Expose application-visible GOAWAY state, including redirect URI and timeout, and complete drain behavior for existing requests.
- Add dedicated two-endpoint `klaw` scenes that exhaust stream and request limits.
- Add dedicated bidirectional interop coverage against `moq-net`'s IETF driver in `parity/wire` for GOAWAY and request limits.
- Keep the existing Rattle proofs for totality, no-panics, request-ID parity and monotonicity, bounded peer buffering, single stream close, and request queue progress intact.
- **Trust base:** Rattle proves 64-bit MIR only; `mir2rs` and interop tests are tested only. Run `just mir --upload` and `just ci`.

## Hosts

- linux - proving the new Rattle crates and uploading MIR requires `x86_64` Linux
- x86_64
