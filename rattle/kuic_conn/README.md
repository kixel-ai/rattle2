# QUIC connection

<!-- proven: kuic_connection -->
| Claim | How we know |
|---|---|
| [A QUIC connection](#quic-connection) on one path, from the handshake to its close, never panics whatever comes, stays closed once it is, sends no packet number twice and takes none twice | **Proven** by Rattle, about its MIR. Two of them finish a handshake and deliver their streams over a bad network in [a script](#quic-connection), but nothing compares them with `kuic` yet |
<!-- /proven -->

Five crates are a connection on one path, from its first datagram to its end. They port the rest of `connection/mod.rs`, but for [several paths](../../quest/m10/kuic-connection.md), and `route.rs`, at [`db25a88`](https://github.com/moq-dev/moq/tree/db25a8857684861cefd2bdd681d4ec310fd9c46d/rs/kuic):

| Crate | Holds |
|---|---|
| [`kuic_life`](../kuic_life) | When a connection ends, why, and how often it says so |
| [`kuic_handshake`](../kuic_handshake) | What it asks of TLS, the peer's transport parameters, and the packets that no key protects |
| [`kuic_route`](../kuic_route) | A path with its connection IDs: how its address is validated, and how it moves |
| [`kuic_core`](../kuic_core) | The path, the keys and the life together, with what always holds of them |
| [`kuic_conn`](.) | The connection, with its streams, settings and events |

It does no IO. Its caller gives it datagrams and the time, and asks what to send and when to call again:

```rust
let mut it = Connection::new(start, config, session, random, tokens, controllers);
it.on_datagram(&mut bytes, arrived);
while let Some(sent) = it.transmit(now, 10, &mut out) {
    socket.send(sent.remote, &out, sent.segment);
}
if is_due(it.next_timeout(), now) {
    it.on_timeout(now);
}
while let Some(event) = it.next_event() { act(event) }
```

| | |
|---|---|
| **No panic, overflow or index out of bounds** (`#![never_panics]`) on any datagram, and each call ends (`#![total]`), for a 32-bit and a 64-bit `usize`, and any TLS session, cipher, congestion controller, and source of tokens and random numbers that do so | **Proven** |
| **A closed connection stays closed,** for the first reason. No call forgets a number of the peer's that came, so with [`at_most_once`](../kuic_packets_in/lemmas/Once.antt) it acts on no packet twice ([`Lasts`](../kuic_core/specs/Calls.antt)) | **Proven** for each call |
| **Between any two calls** ([`Core`](../kuic_core/src/core.rt)), the timer of loss detection is as RFC 9002 has it, no key sealed a number that the path is still to send, and none of those is in flight | **Proven** as invariants |
| **All that the path ever sent has a history** ([`history`](../kuic_core/lemmas/Once.antt)): no number was sent twice, and each packet left flight once or is still in it | **Proven** |
| **Only a packet with a new number, that a key opened, puts off the end of an idle connection,** or makes a closed one answer. The one Retry that a client takes also puts it off ([`Heard`](specs/Steps.antt)) | **Proven** for each datagram |
| **Packets that no key protects** can end the handshake of a client that heard nothing of its server yet, with a Version Negotiation, or start it again, with a Retry. After that they change nothing ([`plain`](src/shake.rt), [`Refuses` and `Retries`](../kuic_handshake/specs/Plain.antt)) | **Proven**, up to who sent them, which nobody can tell |
| **What may end it:** a packet that a key opened ends it only by a fault, or by the peer's own close, and one that is dropped never does ([`Ends`](specs/Steps.antt)) | **Proven** |
| **`next_timeout` is the first of all deadlines,** and `on_timeout` leaves none of the connection's own end due. That the streams name their deadline right isn't stated | **Proven** |
| **A closed connection that owes no close sends nothing.** It answers the 1st, 2nd, 4th, 8th packet and so on ([`Answers`](../kuic_life/src/answers.rt)) | **Proven** |
| Two of them finish a handshake, move, change keys and IDs, deliver every byte of their streams, and close, over a network that loses, repeats, reorders and damages datagrams, while a stranger sends too | **Tested** by [`just kuic-packets`](../kuic_packets.sh) with toy keys and a toy TLS, on 6,000 random pairs in an unproved build, and on fewer in Rattle's interpreter. [Scenes](../kuic_packets_script/src/lives.rt) that we read one by one show the Retry, the Version Negotiation, the timeouts, the close and the reset |
| It gets on: a frame does what it says, an ACK or a handshake message goes out in time, and a lost packet is sent again | No contract says so. The same script **tests** it |
| It works with a real TLS, does what `kuic` does, and gets every byte across whatever is lost | **Tested** on the Rust that we translate it to, [in detail](../kuic_connection/README.md#a-connection-for-rust) |

**Where the RFCs leave little room, it does this:**

- **A Version Negotiation counts only for a client that heard nothing else,** if both IDs are what it sent, and its list is whole, not empty, and lacks the client's version (RFC 9000, sections 6.2 and 17.2.1).
- **A Retry counts once,** only for a client, before any other packet of the server's, with another ID, a token, and the right tag (section 17.2.5). The numbers go on after it, and what went before counts as neither acknowledged nor lost (RFC 9002, section 6.3).
- **Each Initial and Handshake packet has to have the source ID of the first** (section 7.2). Another is dropped, and doesn't put off the end.
- **A packet of a datagram is dropped if it's to another ID than the first one** (section 12.2).
- **Closing** (section 10.2)**:** it answers only packets that a key opened, and starts to drain by the peer's close or its stateless reset. Either way it's over after three probe timeouts at most, and that deadline never moves. The peer's idle timeout doesn't shorten it. If the caller says that nothing reaches the peer, a handshake is over at once, and a connection goes on.
- **At the integrity limit of its keys** it closes with AEAD_LIMIT_REACHED (RFC 9001, section 6.6).

Several paths, 0-RTT and `qlog` aren't ported.
