# [L] Port and prove kuic's connection

## Goal

A QUIC connection, from the handshake to its close, is proven never to panic on what a peer sends, and to keep the state that the crates below it rely on. Two of them, joined by a lossy network, finish a handshake and deliver their streams.

## Plan

The quest's advisor ruled `split` into three parts: see the decisions in https://github.com/kixel-ai/rattle2/pull/135. The first, [the streams and the queues of datagrams](/README.md#quic-streams), is done.

The second is a connection on one path, bottom-up. Its Rattle is done and proven: [the keys](/README.md#the-keys-of-a-connection), [loss recovery](/README.md#quic-recovery), [what a path sends](/README.md#quic-sending), [how a datagram is read](/README.md#quic-receiving), and [the connection itself](/README.md#quic-connection), which [two of them](/rattle/kuic_packets_script/src/conns.rt) try over a bad network. One crate is left:

**`kuic_connection`:** what Rust calls, the scripts, and the comparison with `kuic`.

The third part is several paths: `multipath`, and what `connection` has for it.

For `kuic_connection`:

- **Call [`Connection`](/rattle/kuic_conn/src/conn.rt)** with one type for each of its eight parameters, as `mir2rs` exports nothing generic. After each call, take `next_event` until there is none, then wake whom `streams_mut().0.waits` names, and then ask `transmit` until there is nothing and `next_timeout`. [`node.rt`](/rattle/kuic_packets_script/src/node.rt) does it all, and [`edge.rt`](/rattle/kuic_streams/src/edge.rt) has the tasks and their wakers.
- **What `connection/mod.rs` has beside it:** `set_congestion`, `set_probe_target`, `poll_quiesce`, `discard_unread`, the getters, and all `poll_*` that wake a task. The streams' part of them is in [`kuic_stream_state`](/rattle/kuic_stream_state) and `edge.rt`. The endpoint makes the tokens and IDs, and checks before `on_datagram` that a datagram is no larger than we said that we take.
- **Check two endpoints** in a `klaw` model over a transport that loses, repeats and reorders: the handshake ends, and lost data arrives in the end. See it catch a planted lost probe. This is tested within the model's bounds, and not proven. [The keys' own model](/generated/kuic_recovery/tests/keys.rs) already has key updates on both sides at once.
- **Compare with `kuic`** in its own simulator, in the lockstep way of [`kongest`](/README.md#inside-moq): both get the same events and have to give the same datagrams, timers and errors. Test the translation in debug, release, ASan and Miri.
  - Where [`transmit`](/README.md#quic-sending), [`open`](/README.md#quic-receiving) and [the connection](/README.md#quic-connection) do something else on purpose, as those lists say, give each a case of its own that shows what ours does. That a datagram counts after its packets were read shows whenever a path moves, and not only with broken packets.
  - A run in lockstep allows none of them: one that gets there stops with that cause by name, or changes `kuic` with a patch, as [`kuic_streams`](/parity/kuic_streams) does, and any other difference fails.
  - Its flows fill the send window, so `kuic` has to charge it for [our slabs](/parity/kuic_streams/kuic/slabs.rs), as in the comparison of the streams.

For several paths:

- [`Route<C>`](/rattle/kuic_route/src/route.rt) is one path with its IDs, and [`PathMap`](/rattle/kuic_paths/src/map.rt) can hold several, the first one inline. So [`Core`](/rattle/kuic_core/src/core.rt) gets a map of routes, and its four invariants hold of each. No trait is needed, nor a generic associated type, which the prover can't take.
- What no call undoes ([`Lasts`](/rattle/kuic_core/specs/Calls.antt)) then holds of each path, and [`Heard`](/rattle/kuic_conn/specs/Steps.antt) of a number on any of them.
- `forward`'s `replace_inner` becomes `Option::take` or a `Slot`.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
