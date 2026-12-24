# [L] Port and prove kuic's connection

## Goal

A QUIC connection, from the handshake to its close, is proven never to panic on what a peer sends, and to keep the state that the crates below it rely on. Two of them, joined by a lossy network, finish a handshake and deliver their streams.

## Plan

The quest's advisor ruled `split` into three PRs, as each lands something that is proven and compared with `kuic` by itself: see the decisions in https://github.com/kixel-ai/rattle2/pull/135. [The streams and the queues of datagrams](/README.md#quic-streams) are done. Two PRs are left, each of which leaves this quest with what remains.

1. **A connection on one path:** `connection`, `packet_builder`, `forward` and `route`.
2. **Several paths:** `multipath`, and what `connection` has for it.

- Together that is about 8,000 lines. Split them into crates of under 1,000 by what they do: receiving, sending, paths and lifecycle. The caller wakes its tasks, as in [`kuic_streams`](/rattle/kuic_streams), whose [`edge.rt`](/rattle/kuic_streams/src/edge.rt) already has the connection's part around the streams: what each packet carried, and what happens when it is acknowledged, lost, probed or sent twice.
- **Seal packets with [`SealingKey`](/README.md#the-key-that-seals)** of `kuic_seal`: one for each encryption level, and one for the current 1-RTT phase that all paths share. Its `seal` asks for a number at or above the path's `next`, so the connection keeps this invariant: for each path, the key's `next` is at most that path's packet-number counter. [`sealing.rt`](/rattle/kuic_recovery/src/sealing.rt) is a worked example.
- **Drain `next_report`** right after the ACKs of a packet, before any task that was woken runs. `kuic` runs a callback there, and a stream keeps only its latest report.
- **Change the shape first**, in Rattle and with the same behavior:
  - `Route::Paths<T>`, a generic associated type, leaves 99 errors in the prover. Use two plain associated types, one for the states of paths and one for connection IDs, and a function for `Route::ZERO`.
  - `transmit_on` has 52 goals and `populate_packet` 25. Split both by what they write.
  - `replace_inner`'s raw pointers become `Option::take` or a `Slot`.
- **Prove** `#![never_panics]` on any datagram, that every call ends, that nothing is sent beyond the limits for congestion and unvalidated addresses, that we follow a peer's new key phase only after a packet of it was opened, and start one of our own only as [RFC 9001](https://www.rfc-editor.org/rfc/rfc9001#section-6.1) allows, and that a closed connection stays closed. The streams' crates already prove the limits for flow.
- **Check two endpoints** in a `klaw` model over a transport that loses, repeats and reorders: the handshake ends, lost data arrives in the end, and a key update on both sides at once settles. See it catch a planted lost probe and a planted early key update. This is tested within the model's bounds, and not proven.
- Compare with `kuic` in its own simulator, in the lockstep way of [`kongest`](/README.md#inside-moq): both get the same events and have to give the same datagrams, timers and errors. Its flows fill the send window, so `kuic` has to count by [our slabs](/parity/kuic_streams/kuic/slabs.rs) in every profile, and not only with debug assertions. Test the translation in debug, release, ASan and Miri.
- Prove the crates bottom-up, so that each rests only on contracts that hold.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
