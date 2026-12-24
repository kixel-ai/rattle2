# [L] Port and prove kuic's connection

## Goal

A QUIC connection, from the handshake to its close, is proven never to panic on what a peer sends, and to keep the state that the crates below it rely on. Two of them, joined by a lossy network, finish a handshake and deliver their streams.

## Plan

The quest's advisor ruled `split` into three parts: see the decisions in https://github.com/kixel-ai/rattle2/pull/135. The first, [the streams and the queues of datagrams](/README.md#quic-streams), is done.

The second, a connection on one path, lands bottom-up in up to six PRs, as ruled in https://github.com/kixel-ai/rattle2/pull/207, which brought [the keys](/README.md#the-keys-of-a-connection). These five crates of about 1,000 lines each are left. Each may have a PR of its own, or share one where that is natural, such as the last two. A library that lands before `kuic_connection` has its theorem proven, and its PR says that the translation to Rust and the comparison with `kuic` come with that program. Build no comparison for it that is thrown away later.

1. **`kuic_loss`:** what an ACK does, finding losses, and probe timeouts. Prove that each packet leaves flight once. Also prove that the timer is set while anything in flight asks for an ACK, except where [RFC 9002](https://www.rfc-editor.org/rfc/rfc9002#section-6.2.1) forbids it: at the limit for an address that isn't validated, for 1-RTT before the handshake is confirmed, and once the connection is closed.
2. **`kuic_packets_out`:** the packet builder, `populate_packet` and `transmit_on`, which have 25 and 52 goals. Split both by what they write. Prove that a datagram fits its MTU, or the peer's limit for an MTU probe, which may be larger. Prove that nothing goes beyond the congestion window but the probes that may, by name, and at most 3 times what came from an address that isn't validated. `anti_amplification_budget` in [`kuic_paths`](/rattle/kuic_paths/src/address.rt) has that limit.
3. **`kuic_packets_in`:** a datagram to packets to frames, with bounded buffers for packets that come before their keys. Prove that no bytes make it panic, that it keeps a bounded amount, and that at each level only the frames are read that [RFC 9000's table 3](https://www.rfc-editor.org/rfc/rfc9000#section-12.4) allows there.
4. **`kuic_conn`:** `Route`, the life of a connection, the handshake, timers and the close. Prove that a closed connection stays closed, and for each path that its counter of packet numbers is at or above every key's `next`. [`sealing.rt`](/rattle/kuic_recovery/src/sealing.rt) is a worked example of that invariant.
5. **`kuic_connection`:** what Rust calls, the scripts, and the comparison with `kuic`.

The third part is several paths: `multipath`, and what `connection` has for it.

- The caller wakes its tasks, as in [`kuic_streams`](/rattle/kuic_streams), whose [`edge.rt`](/rattle/kuic_streams/src/edge.rt) already has the connection's part around the streams: what each packet carried, and what happens when it is acknowledged, lost, probed or sent twice.
- **Ask the [`Keyring`](/rattle/kuic_keys/src/keyring.rt) before each packet.** `prepare` starts a key phase in time, and says when the packet has to be a close. Packets of a closed connection count too. Two calls are the connection's to make: `on_acked` only for a packet that was sent, and `forget_prev` three probe timeouts after `open` said that the peer uses our key phase.
- **Drain `next_report`** right after the ACKs of a packet, before any task that was woken runs. `kuic` runs a callback there, and a stream keeps only its latest report.
- **Change the shape first**, in Rattle and with the same behavior:
  - `Route::Paths<T>`, a generic associated type, leaves 99 errors in the prover. Use two plain associated types, one for the states of paths and one for connection IDs, and a function for `Route::ZERO`.
  - `replace_inner`'s raw pointers become `Option::take` or a `Slot`.
- **Prove** `#![never_panics]` on any datagram, and that every call ends. The streams' crates already prove the limits for flow, and the keyring when a key phase may start.
- **Check two endpoints** in a `klaw` model over a transport that loses, repeats and reorders: the handshake ends, and lost data arrives in the end. See it catch a planted lost probe. This is tested within the model's bounds, and not proven. [The keys' own model](/generated/kuic_recovery/tests/keys.rs) already has key updates on both sides at once.
- Compare with `kuic` in its own simulator, in the lockstep way of [`kongest`](/README.md#inside-moq): both get the same events and have to give the same datagrams, timers and errors. Its flows fill the send window, so `kuic` has to charge it for [our slabs](/parity/kuic_streams/kuic/slabs.rs), as in the comparison of the streams. Test the translation in debug, release, ASan and Miri.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
