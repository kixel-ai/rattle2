# [L] Port and prove kuic's connection

## Goal

A QUIC connection, from the handshake to its close, is proven never to panic on what a peer sends, and to keep the state that the crates below it rely on. Two of them, joined by a lossy network, finish a handshake and deliver their streams.

## Plan

- Port `connection`, `multipath`, `packet_builder`, `forward` and `route`, about 8,600 lines, and the queues of `datagram`, to crates of under 1,000 lines by what they do: receiving, sending, paths and lifecycle. The waiters of `waits` become events, as in the [track engine](/README.md#tracks), and the caller wakes its tasks.
- **Streams stand on [QMux's crates](/README.md#qmux)**, which have flow control, scheduling and the close, over a transport that keeps the order. Add what only QUIC needs: data that arrives out of order, on `kuic_buffer`'s assembler, sending lost data again, also when a packet was declared lost by mistake, limits on the rate, and to quiesce.
- **Change the shape first**, in Rattle and with the same behavior:
  - `Route::Paths<T>`, a generic associated type, leaves 99 errors in the prover. Use two plain associated types, one for the states of paths and one for connection IDs, and a function for `Route::ZERO`.
  - `transmit_on` has 52 goals and `populate_packet` 25. Split both by what they write.
  - `replace_inner`'s raw pointers become `Option::take` or a `Slot`.
- **Prove** `#![never_panics]` on any datagram, that every call ends, that nothing is sent beyond the limits for flow, congestion and unvalidated addresses, that we follow a peer's new key phase only after a packet of it was opened, and start one of our own only as [RFC 9001](https://www.rfc-editor.org/rfc/rfc9001#section-6.1) allows, and that a closed connection stays closed.
- **Check two endpoints** in a `klaw` model over a transport that loses, repeats and reorders: the handshake ends, lost data arrives in the end, and a key update on both sides at once settles. See it catch a planted lost probe and a planted early key update. This is tested within the model's bounds, and not proven.
- Compare with `kuic` in its own simulator, in the lockstep way of [`kongest`](/README.md#inside-moq): both get the same events and have to give the same datagrams, timers and errors. Test the translation in debug, release, ASan and Miri.
- Prove the crates bottom-up, so that each rests only on contracts that hold.

## Required

- [Loss recovery](/quest/m10/kuic-recovery.md) - packet spaces, paths and timers

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
