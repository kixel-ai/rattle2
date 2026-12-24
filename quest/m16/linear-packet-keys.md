# [S] Prove QUIC packet sealing keys never reuse a packet number

## Goal

Make AEAD nonce / packet-number reuse under a single QUIC sealing key unrepresentable by wrapping the sealing key in a linear Rattle type with a strictly increasing ghost packet-number counter.

## Plan

- Build a small crate on [`rattle/kuic_packet`](/rattle/kuic_packet) (and [`rattle/kuic_fields`](/rattle/kuic_fields)) defining a linear sealing key handle (`!Copy`, `!Drop`) whose ghost state tracks the highest packet number sealed with that key (`last_pn: Option<u64>`).
- Require `pn > last_pn` on every `seal` call, updating `last_pn = Some(pn)` and returning the updated linear handle (or consuming the key explicitly on key-phase rotation / connection close via `retire(self)`).
- Keep the foreign AEAD/header-protection calls behind the existing crypto traits (axioms for secrecy/authenticity); the proof covers strictly monotonic packet-number usage per key and single key-phase retirement.
- Test key-phase updates and close paths against `kuic` (and verify a compile-time proof failure if a caller attempts to reuse a packet number or drop a live key unretired).
- Note whether `mir2rs` exposes an owned wrapper around the linear core (since safe Rust can forget values, keep linearity enforced inside Rattle's connection/packet-builder crates).

## Related

- [Port and prove kuic's connection](/quest/m10/kuic-connection.md) - integrates packet sealing and RFC 9001 key-phase updates
- [Native x86-64 QUIC relay](/quest/m16/native-quic-relay.md) - uses linear sealing keys in the native QUIC data plane

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
