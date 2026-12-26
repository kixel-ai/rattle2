# [M] Port QUIC 0-RTT early data to kuic Rattle cores

## Goal

Support QUIC 0-RTT early data across `rattle/kuic_*` (`kuic_keys`, `kuic_packets_in`, `kuic_packets_out`, `kuic_conn`, `kuic_endpoint`, `kuic_connection`) — including linear `SealingKey` nonce safety for 0-RTT keys, early-data transport parameter validation, server rejection fallback, and 0-RTT packet buffering — tested differentially against `moq`'s `kuic`.

Non-goals: porting `qlog` into Rattle (stays in thin Rust), or modifying TLS session-ticket cryptography (stays behind `kuic_crypto` / `rustls`).

## Plan

- **Key & nonce safety (`kuic_keys`, `kuic_crypto`, `kuic_provider`):** add the 0-RTT key level using the same linear [`SealingKey`](/README.md#the-key-that-seals) abstraction so 0-RTT packet numbers are proven never to repeat with one key, and retire 0-RTT keys cleanly once 1-RTT completes or early data is rejected.
- **Packet parsing, buffering & rejection (`kuic_packets_in`, `kuic_packets_out`, `kuic_conn`, `kuic_endpoint`):**
  - Replace `kuic_packets_in/src/datagram.rt`'s current unread skip of 0-RTT packets with bounded early-data decryption/buffering (respecting `Kept`'s packet/byte caps before 0-RTT keys arrive).
  - Validate remembered transport parameters (refusing 0-RTT stream/datagram limits exceeding saved server grants) and prove clean state rollback/retransmission when the server rejects 0-RTT.
- **Verification (proven vs tested):**
  - **Proven:** 64-bit Rattle MIR of modified `kuic_*` crates (panic/overflow/OOB freedom, termination, linear 0-RTT nonce uniqueness, bounded early-packet buffering). **Tested only:** `mir2rs` translation, foreign `rustls` 0-RTT session tickets, and differential parity against `moq`'s `kuic` (accepted 0-RTT, rejected 0-RTT, reordered 0-RTT before Initial, malformed 0-RTT) across debug, release, ASan, and Miri.
  - Run `just mir --upload` on affected `kuic_*` crates and `just ci`.

## Hosts

- linux - proving modified `kuic_*` crates and uploading MIR requires `x86_64` Linux
- x86_64
