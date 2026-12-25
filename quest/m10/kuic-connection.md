# [L] Port and prove kuic's connection

## Goal

A QUIC connection, from the handshake to its close, is proven never to panic on what a peer sends, and to keep the state that the crates below it rely on. Two of them, joined by a lossy network, finish a handshake and deliver their streams.

## Plan

The quest's advisor ruled `split` into three parts: see the decisions in https://github.com/kixel-ai/rattle2/pull/135. The first, [the streams and the queues of datagrams](/README.md#quic-streams), is done.

The second, a connection on one path, lands bottom-up in up to six PRs, as ruled in https://github.com/kixel-ai/rattle2/pull/207. [The keys](/README.md#the-keys-of-a-connection), [`kuic_loss`](/README.md#quic-recovery), what an ACK, a loss and a timeout do to a path, [`kuic_packets_out`](/README.md#quic-sending), what a path sends, and [`kuic_packets_in`](/README.md#quic-receiving), how a datagram is read, are done. These two crates of about 1,000 lines each are left. Each may have a PR of its own, or they share one. A library that lands before `kuic_connection` has its theorem proven, and its PR says that the translation to Rust and the comparison with `kuic` come with that program. Build no comparison for it that is thrown away later.

1. **`kuic_conn`:** `Route`, the life of a connection, the handshake, timers and the close. Prove that a closed connection stays closed, and that each path is always [`Good`](/rattle/kuic_packets_out/specs/Step.antt): no key sealed a number that it is still to send, none of those is in flight, and the timer of loss detection is right. `transmit` asks for that and keeps it.
2. **`kuic_connection`:** what Rust calls, the scripts, and the comparison with `kuic`.

The third part is several paths: `multipath`, and what `connection` has for it.

- The caller wakes its tasks, as in [`kuic_streams`](/rattle/kuic_streams), whose [`edge.rt`](/rattle/kuic_streams/src/edge.rt) already has the connection's part around the streams: what each packet carried, and what happens when it is acknowledged, lost, probed or sent twice.
- **Do what [`transmit`](/rattle/kuic_packets_out/src/transmit.rt) leaves to its caller:**
  - Before it, call `prepare_transmit` of the streams, which says `is_full`, and take the IDs of ours that the peer retired out of the queue, as `kuic`'s `forget_retired_new_cids` does.
  - Send `Outcome::transmit` first, also beside a fault. A `Fault` then closes the connection with its `reason`, or ends it without a word if it `is_fatal`.
  - `closed` says that the close went out. While `context.closed` is set, each call makes another, so `kuic`'s `close_sent` and its limit on how often are the connection's.
  - `asked` puts off the idle timeout, but only once after each packet that came (`permit_idle_reset`). `Timer::Pacing` and `Timer::KeepAliveProbe` mean to call again.
  - Forget the token of a client's Initial with its keys, which go as its first Handshake packet does.
  - Pick the path, and call until nothing comes back: an address before or beside the path's has a call of its own.
- **Do what [`open`](/rattle/kuic_packets_in/src/open.rt) leaves to its caller:**
  - Give it a `Reading` that is true: `handshaking`, `draining`, `may_move`, the token and the peer's stateless reset token for the path. Drop a datagram before it if it came after the idle deadline, or is larger than we said that we take.
  - After each packet, call `Kept::unlock` until nothing comes back, as a packet may bring the keys of another. Call `take_early` once the handshake is complete, and `clear` when the connection closes. `kuic` gives up what it keeps in `recover_crypto_early`.
  - A client compares the source ID of each Initial and Handshake packet with the peer's, and gives up one that differs. It checks a `Plain` packet as [RFC 9000](https://www.rfc-editor.org/rfc/rfc9000#section-6.2) says before that changes anything.
  - `Step::Handshake`, `Step::Data` and `Step::Early` start the idle timeout and the liveness again. A server drops its Initial keys on its first Handshake packet.
  - Act on a frame of a `DataPacket` while its other frames are still unread. `finish` gives `Read`, which says whether the path moves there: `is_newest` and not `probes`. Ask `take_size` at the first PATH_CHALLENGE.
  - An IMMEDIATE_ACK asks for `set_due` as it's read: after `finish`, the timer of the ACK would already run. STREAM_DATA_BLOCKED and STREAMS_BLOCKED need the checks in [`edge.rt`](/rattle/kuic_streams/src/edge.rt).
  - Count the `Credit` after the last packet of the datagram, also when the connection closes.
- **Prove that no call forgets a number** ([`Remembers`](/rattle/kuic_packets_in/specs/Once.antt)). With [`comes_goes`](/rattle/kuic_packets_in/lemmas/Once.antt) for each `open`, [`at_most_once`](/rattle/kuic_packets_in/lemmas/Once.antt) then says that a connection acts on no packet twice. [`at_numbers`](/rattle/kuic_packets_in/lemmas/Numbers.antt) and `at_dates` say that reading keeps what `Good` asks.
- **Two calls to the [`Keyring`](/rattle/kuic_keys/src/keyring.rt) are the connection's to make:** `on_acked` only for a packet that was sent, and `forget_prev` three probe timeouts after `open` said that the peer uses our key phase.
- **Pass on what [`on_ack`](/rattle/kuic_loss/src/ack.rt) returns** in `Heard`, before any task that was woken runs:
  - `reports`, the streams' reports of the ACK, for which `kuic` runs a callback. A stream keeps only its latest one.
  - `black_hole`: drop the queued datagrams that are too large by now, as `kuic` does in `detect_lost_packets`. `on_timeout` returns it too.
  - `heard_us`, to `Liveness::on_ack_progress`, and `ack_heard`, to the handshake.
  - After the last ACK of a packet, call `queue_max_streams`. After an ACK, a timeout and a new address, call `check_ack_frequency`, if the path carries data, there are 1-RTT keys and the peer knows the frame.
- **Call [`arm`](/rattle/kuic_loss/src/timer.rt) whenever a reason for no timer ends,** as its contract sees only the calls of `kuic_loss`: when a datagram comes from an address that isn't validated, once it is validated, when the handshake is confirmed, and when the path moves, goes back or stays. Prove that each does.
- **Prove that a path of the connection has a `History`,** as [`each_once`](/rattle/kuic_loss/lemmas/Once.antt) asks. What `transmit` adds to it is in [`Moves`](/rattle/kuic_packets_out/specs/Step.antt), and [`spans_history`](/rattle/kuic_packets_out/lemmas/Span.antt) gives it.
- **Still to port around `kuic_loss`:** `recover_crypto_early`, and `kuic`'s own part of `discard_space`, such as the token and the crypto streams.
- **Change the shape first**, in Rattle and with the same behavior:
  - `Route::Paths<T>`, a generic associated type, leaves 99 errors in the prover. Use two plain associated types, one for the states of paths and one for connection IDs, and a function for `Route::ZERO`.
  - `replace_inner`'s raw pointers become `Option::take` or a `Slot`.
- **Prove** `#![never_panics]` on any datagram, and that every call ends. The streams' crates already prove the limits for flow, and the keyring when a key phase may start.
- **Check two endpoints** in a `klaw` model over a transport that loses, repeats and reorders: the handshake ends, and lost data arrives in the end. See it catch a planted lost probe. This is tested within the model's bounds, and not proven. [The keys' own model](/generated/kuic_recovery/tests/keys.rs) already has key updates on both sides at once.
- Compare with `kuic` in its own simulator, in the lockstep way of [`kongest`](/README.md#inside-moq): both get the same events and have to give the same datagrams, timers and errors. Where [`transmit`](/README.md#quic-sending) and [`open`](/README.md#quic-receiving) differ from `kuic` on purpose, as those lists say, give each a case of its own that shows what ours does. That a datagram counts after its packets were read shows whenever a path moves, and not only with broken packets. A run in lockstep allows none of them: one that gets there stops with that cause by name, or changes `kuic` with a patch, as [`kuic_streams`](/parity/kuic_streams) does, and any other difference fails. Its flows fill the send window, so `kuic` has to charge it for [our slabs](/parity/kuic_streams/kuic/slabs.rs), as in the comparison of the streams. Test the translation in debug, release, ASan and Miri.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
