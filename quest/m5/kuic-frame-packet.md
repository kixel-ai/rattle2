# [M] Port and prove kuic QUIC frame, packet, and transport_parameters codecs

## Goal

Port and prove `kuic`'s untrusted wire parsers from [`rattle/KUIC_PORTING.md`](/rattle/KUIC_PORTING.md) (`frame.rs`, `packet.rs`, `transport_parameters.rs`, and `transport_error.rs` — ~4,000 LOC) in native Rattle, proving `#![never_panics]` and `#[total]` termination on arbitrary peer datagrams plus round-trip properties for core frames, compiled via `mir2rs` and differentially tested against `kuic`.

## Plan

- Build on [`rattle/kuic_base`](/quest/m5/kuic-wire-base.md) (`varint`, `coding`, `range_set`), taking borrowed `&[u8]` slices (no `bytes::Buf` or `&mut dyn Buf` generics per `rattle/KUIC_PORTING.md`) and keeping crypto header protection / AEAD behind explicit trait/stand-in contracts.
- Replace handwritten `Eq`/`Ord` impls that owe algebraic proofs (`transport_error::Error`, `ResetToken`) with derived impls or plain methods, keeping constant-time `ResetToken` comparison on the trusted Rust crypto side.
- Prove `#![never_panics]`, `#[total]` termination on arbitrary peer bytes, and round-trip encode↔decode proofs for core QUIC frames (`ACK`, `STREAM`, `CRYPTO`, `MAX_DATA`, `MAX_STREAM_DATA`, `CONNECTION_CLOSE`) and `TransportParameters`.
- Plant parser/bounds bugs and confirm Rattle refuses them, translate via `mir2rs` (64-bit, `wasm32`, `armv7`), verify differential parity against `moq`'s `rs/kuic` across randomized/fuzzed packet corpora, and track upstream files in `rattle/moq.tsv`.

## Required

- [Port and prove kuic varint and range_set in native Rattle](/quest/m5/kuic-wire-base.md)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
