# [S] Prove QUIC packet sealing keys never reuse a (path, packet number) nonce

## Goal

Make AEAD nonce reuse under a single QUIC sealing key unrepresentable — including across multipath QUIC (`RFC 10069 §2.4`, where the nonce combines `PathId` and packet number) — by wrapping the sealing key in a linear Rattle type with a strictly increasing per-path ghost packet-number map.

## Plan

- Build a small crate on [`rattle/kuic_packet`](/rattle/kuic_packet) (and [`rattle/kuic_fields`](/rattle/kuic_fields)) defining a linear sealing key handle (`!Copy`, `!Drop`) whose ghost state maps each `PathId` to the highest packet number sealed on that path (`last_pn: PathId -> Option<u64>`), matching [`rattle/kuic_packet/src/crypto.rt`](/rattle/kuic_packet/src/crypto.rt)'s `encrypt(&self, path: PathId, number: u64, ..)`.
- Require `pn > last_pn[path]` (or `last_pn[path] == None` for the first packet on a newly opened path) on every `seal(path, pn, ..)` call, updating `last_pn[path] = Some(pn)` and returning the updated linear handle (or consuming the key explicitly on key-phase rotation / connection close via `retire(self)`).
- Keep the foreign AEAD/header-protection calls behind the existing crypto traits (axioms for secrecy/authenticity); the proof covers strictly monotonic `(PathId, packet number)` usage per key and single key-phase retirement.
- Test single-path, multipath (opening path 1 at packet 0 after sealing packet 100 on path 0 under the same 1-RTT key), key-phase updates, and close paths against `kuic`.
- Keep linearity enforced inside Rattle's connection/packet-builder crates (since safe Rust can forget values if exported directly through `mir2rs`).

## Related

- [Port and prove kuic's connection](/quest/m10/kuic-connection.md) - integrates multipath packet sealing and RFC 9001 key-phase updates
- [Native x86-64 QUIC relay](/quest/m16/native-quic-relay.md) - uses linear sealing keys in the native QUIC data plane

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
