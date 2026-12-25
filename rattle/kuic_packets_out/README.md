# QUIC sending

<!-- proven -->
| Claim | How we know |
|---|---|
| [What a QUIC path sends](#quic-sending) fits the MTU, goes in flight beyond the congestion window only by a name that says why, and is at most 3 times what came from an address that isn't validated | **Proven** by Rattle, about its MIR, for each call. [A script](#quic-sending) reads the datagrams, but nothing compares them with `kuic` yet |
<!-- /proven -->

Two crates make the datagrams of one path, at [`db25a88`](https://github.com/moq-dev/moq/tree/db25a8857684861cefd2bdd681d4ec310fd9c46d/rs/kuic):

| Crate | Holds | Ports |
|---|---|---|
| [`kuic_frames_out`](../kuic_frames_out) | What goes in a packet, and what to send again if it's lost | `populate_packet` and the close, in `connection/mod.rs` |
| [`kuic_packets_out`](.) | Packets from header to seal, how they share datagrams, and what holds them back | `transmit_on` and `packet_builder.rs` |

[`transmit`](src/transmit.rt) fills a buffer for one address, and says which, how much went beyond the window, and whether the connection has to end:

```rust
let sent = transmit(&mut path, &mut ring, &ask, &mut sender, &mut out);
if let Some(it) = sent.transmit {
    socket.send(it.remote, &out, it.segment);
}
```

| | |
|---|---|
| **No panic, overflow or index out of bounds** (`#![never_panics]`), and each call ends (`#![total]`), for a 32-bit and a 64-bit `usize`, and any congestion controller, cipher and source of tokens that do so | **Proven** |
| **A datagram fits** ([`Goes`](specs/Target.antt)): the path's MTU, or what the peer takes if it probes for a larger MTU. One to another address has 1,200 bytes at most | **Proven** |
| **An address that isn't validated gets at most 3 times what came from it** ([`Pays`](specs/Address.antt)). That goes for the path's address, the one that it left, and any other that gets a PATH_RESPONSE, for which the datagram with the PATH_CHALLENGE counts | **Proven** |
| **Nothing goes in flight beyond the congestion window but by name.** After a call, no more bytes are in flight than before, or than the largest window that the controller gave, but for what [`Beyond`](src/gate.rt) lists: loss probes, only where a space owes one, a keep-alive probe, only if one is owed, and ACKs that had to be padded | **Proven** |
| **A packet with frames counts as in flight,** under its number and with all its bytes ([`Held::send`](src/open.rt)). Only a close and the probe of the address before aren't tracked, which you can read, but no contract says | **Proven** |
| **No key seals a number twice, and numbers only grow** ([`Moves`](specs/Step.antt)), so a call adds to the history by which [each packet leaves flight once](../kuic_recovery/README.md#quic-recovery). The timer of loss detection stays right | **Proven** for each call, and for all that [a connection](../kuic_conn/README.md#quic-connection) does between them |
| A packet has room for its tag and for the sample that hides its header, and a frame stays inside its packet | **Proven** |
| The peer can read each packet. An Initial and a PATH_CHALLENGE are padded, and each packet that asks for an ACK repeats the challenge until its answer, if it has room. A close goes at each level that the peer may read. What is due goes in the end, and nothing goes on for good | **Tested** by [`just kuic-packets`](../kuic_packets.sh): [64 calls](../kuic_packets_script/expected.txt) that we read one by one, in an unproved build and in Rattle's interpreter, and 240,000 calls on random connections, with toy keys |
| Which frame goes first, that the controller's `window()` is what it means by that, pacing, how many datagrams a call has, and which space goes when | No contract says so. The same script **tests** some of it |
| It sends what `kuic` sends, and so does the Rust that we translate it to | **Tested**, as part of [the connection](../kuic_connection/README.md#a-connection-for-rust) |

**It differs from `kuic`,** and [a test for each](../../generated/kuic_connection/tests/endpoints/differences.rs) shows how:

- **An answer to another address goes alone,** before all that the path has to send. In `kuic` it follows what waits in the Initial and Handshake spaces, so the two can only differ until the handshake is confirmed, which ends both. An answer that has no room under that address's limit is dropped.
- **A fault keeps the datagrams that are ready.** `kuic` ends the call without them, as the connection ends too. A key with one seal left builds no packet, so that seal is there for the close.
- What went to the address before counts, and its PATH_CHALLENGE waits until the limit has room for it.
- An Initial or Handshake packet with nothing else to ask gets a PING too, so a probe always asks for an ACK. One with handshake data that waits to go again gets none.
- **A close needs a seal too.** `kuic` seals the closes of a 1-RTT key past the limit of its cipher.
- `qlog`, several paths and the counters that nothing reads yet aren't ported.
