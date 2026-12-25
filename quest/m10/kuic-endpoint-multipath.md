# [M] Support multiple paths per connection in kuic_endpoint

## Goal

Enable RFC 10069 multi-path QUIC connections in [`rattle/kuic_endpoint`](/rattle/kuic_endpoint) once [`kuic-connection`](/quest/m10/kuic-connection.md) lands `max_paths`, routing incoming datagrams to `(connection, path)` by destination connection ID, issuing per-path CIDs (`Event` naming the path), forwarding `Transmit.socket` so each path transmits out of the socket requested by `open_path`, cleaning up CIDs and stateless reset tokens on path and connection teardown, proving all invariants in AnTT, and verifying multi-path differential parity against `kuic` in [`parity/kuic_endpoint`](/parity/kuic_endpoint).

Non-goals: altering single-path connection semantics or adding OS socket I/O inside `rattle/kuic_endpoint`.

## Plan

Follow-up of [PR #327](https://github.com/kixel-ai/rattle2/pull/327) (`kuic_endpoint`) and [PR #331](https://github.com/kixel-ai/rattle2/pull/331) (`kuic_connection`).

Decided 2026-12-25:
- ✅ Keep `rattle/kuic_endpoint` gated strictly on [`kuic-connection`](/quest/m10/kuic-connection.md) so it builds directly on the settled multi-path `kuic_connection` API, proving CID/socket/reset-token ownership invariants per path in AnTT and matching `kuic`'s endpoint behavior lockstep in `parity/kuic_endpoint` (rejected: duplicating temporary stubs before `kuic_connection` lands; rejected: keeping `max_paths: None` hardcoded in the endpoint).

Implementation:

- **Thread `max_paths` and per-path CID routing ([`rattle/kuic_endpoint/src/endpoint.rt`](/rattle/kuic_endpoint/src/endpoint.rt), [`rattle/kuic_endpoint/src/ids.rt`](/rattle/kuic_endpoint/src/ids.rt), [`rattle/kuic_endpoint/src/packets.rt`](/rattle/kuic_endpoint/src/packets.rt), [`rattle/kuic_endpoint/src/types.rt`](/rattle/kuic_endpoint/src/types.rt)):**
  - Thread `max_paths` from endpoint configuration into created connections instead of passing `max_paths: None`.
  - Issue and track destination connection IDs per `(connection, path)` so `Event` names the path and incoming packets route directly to both the owning connection and path.
- **Socket forwarding and teardown cleanup ([`rattle/kuic_endpoint/src/sockets.rt`](/rattle/kuic_endpoint/src/sockets.rt), [`rattle/kuic_endpoint/src/resets.rt`](/rattle/kuic_endpoint/src/resets.rt), [`rattle/kuic_endpoint/src/endpoint.rt`](/rattle/kuic_endpoint/src/endpoint.rt)):**
  - Propagate `Transmit.socket` so packets for a path leave through the socket bound by `open_path`.
  - Reclaim a path's CIDs and stateless reset tokens when that path closes/abandons, and reclaim all remaining connection CIDs and stateless reset tokens when the connection's last path closes (proving no leaked table entries or stale CID/reset-token references).
- **Proofs and MIR:**
  - Prove `#![never_panics]`, `#![total]`, and the endpoint's CID/reset-token/socket invariants across multiple paths in [`rattle/kuic_endpoint/proofs`](/rattle/kuic_endpoint/proofs).
  - Run `just mir --upload kuic_endpoint` on x86-64 Linux to refresh and upload MIR.
- **Multi-path parity and verification (proven vs tested):**
  - **Proven:** `rattle/kuic_endpoint`'s 64-bit Rattle MIR (all contracts, CID/reset-token cleanup invariants, `#![never_panics]`, and `#![total]`). **Tested only:** `mir2rs` translation, Rust integration tests, and lockstep differential comparison against `kuic` in [`parity/kuic_endpoint`](/parity/kuic_endpoint).
  - Add multi-path scripts (opening, switching, failing, and abandoning paths across multiple sockets, plus stateless reset cleanup) to [`parity/kuic_endpoint`](/parity/kuic_endpoint) matching `parity/kuic_connection`'s multi-path coverage.
  - Run `just parity kuic_endpoint`, `just test kuic_endpoint`, and `just ci`.

## Required

- [Give kuic's connection several paths](/quest/m10/kuic-connection.md) - adds multi-path `max_paths` support and path-scoped events to `kuic_connection`

## Closes

- [kuic_endpoint: several paths for one connection](https://github.com/kixel-ai/rattle2/issues/345)

## Hosts

- linux - proving `rattle/kuic_endpoint` and uploading MIR requires Rattle on x86-64 Linux
- x86_64
