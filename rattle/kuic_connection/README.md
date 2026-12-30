# A connection for Rust

<!-- proven -->
| Claim | How we know |
|---|---|
| [`kuic_connection`](#a-connection-for-rust), a QUIC connection for Rust to call, never panics, overflows or indexes out of bounds, whatever Rust calls and a peer sends, and each call ends | **Proven** by Rattle, about its MIR, [in detail](#a-connection-for-rust). Its Rust is only tested, and `conditional` on [its stand-ins](stand-ins.axioms) |
| It does the same as moq's own `kuic`, byte for byte | **Tested**, [in detail](#a-connection-for-rust) |
<!-- /proven -->

[`kuic_connection`](.) is what Rust calls: [one `Connection`](src/edge.rt) with a type for each parameter, on the types of [a file of its own](src/types.rt). It takes the time in nanoseconds, does no IO, and never calls back:

```rust
let mut it = Connection::new(start, &config, session, random, tokens)?;
it.receive(&mut bytes, arrived);
while let Some(event) = it.next_event() { act(event) }      // Give it IDs, route to them, keep a token.
while let Some(wake) = it.next_wake() { call_again(wake) }  // What "waits" gave nothing before.
while let Some(change) = it.next_change() { note(change) }  // With several paths, which one came or went.
while let Some(sent) = it.transmit(now, 10, &mut out) {
    socket(sent.socket).send(sent.remote, &out, sent.segment);
}
if it.next_timeout().is_some_and(|at| at <= now) { it.handle_timeout(now) }
```

- **Any TLS and cipher:** `session`, `random` and `tokens` are entries of [a table in Rust](../../stand-ins/src/provider.rs), whose traits have what RFC 9001 asks of TLS. Rattle knows them as numbers, through the [stand-in](../../docs/mir2rs.md#stand-ins) [`kuic_provider`](../kuic_provider). What an entry does is trusted, as [these contracts](stand-ins.axioms) say, so the Rust is `conditional` while the MIR is proven. If its code panics, the process ends, and so it does if an entry is asked after its end for what [a contract](../kuic_provider/src/lib.rt) says never changes. The connection ends each entry once it needs it no more.
- **[`kuic_crypto`](../kuic_crypto)** has those as the types that the crates above are generic over, beside [toys](../kuic_crypto/src/toy.rt) that hide nothing. Only `Connection::insecure` takes the toys.
- **The controller** is one of BBR3, KBR and CUBIC, from [`kongest`](../kongest/README.md#kongest), or a fixed window for tests.
- **`max_paths`** allows several paths, if the peer does too. Then each datagram comes with the path that its ID was given for, and leaves by the socket that `open_path` named. A TLS session has to say that its keys take the path into the nonce (`Session::multipath`), or it is refused, as packets of two paths have the same numbers. With None there is only path 0.
- `time_threshold` can't be set, and an endpoint knows by itself when its TLS has the handshake's data.

| | |
|---|---|
| **No panic, overflow or index out of bounds,** whatever Rust calls and a peer sends, and each call ends | **Proven,** as for [the connection](../kuic_conn/README.md#quic-connection), up to `mir2rs` and the table |
| The Rust answers as Rattle's interpreter and as `kuic` itself | **Tested** on [recorded scripts](mir/cases.txt) in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7), and on some of them in Miri |
| **It is in lockstep with `kuic`:** the same datagrams, timers, events, wakes, errors and counters, byte for byte | **Tested** by `just parity kuic_connection` on random scripts of two endpoints. Half of them go over the scripts' own network, and half over [`kuic`'s simulator](../../parity/kuic_connection/kuic/links.rs), with a queue, CE marks, losses, copies, jitter and MTUs. In half of them the ends allow several paths, which open, move, become a backup, fail and are abandoned, each on a link of its own. About 8 in 100 stop early, [as below](#how-the-two-are-compared) |
| **The handshake ends and every byte arrives,** in both directions, and both close | **Tested** by [`klaw`](../../generated/kuic_connection/tests/endpoints/model.rs) on each of 405,058 schedules in which the network loses, repeats or delays up to 3 of the first 20 datagrams, and on each of 214,280 in which one of two paths dies as well, with up to 2 of the first 32 datagrams harmed beside. It finds the planted mistake that what a timeout sends is lost, in both |
| It works with TLS 1.3 by `rustls`: handshakes, 2.2 MB each way over three key phases, 0-RTT resumption, multipath (`open_path`/`abandon_path`), a close, and a certificate that nobody trusts. No key is left in the table | **Tested** [in `tls.rs`](../../generated/kuic_connection/tests/endpoints/tls.rs), on 64-bit hosts |

**The model found [a deadlock of `kuic`](https://github.com/moq-dev/moq/issues/13902),** which the port had too, and which no lockstep can see. If a ServerHello was lost and Handshake packets, which the client can't read without it, fill the window, it was never sent again. In ours a probe of the handshake has room for it.

It has no benchmark yet, so we don't know how fast it is beside `kuic`.

**It differs from `kuic`** beside [what sending](../kuic_packets_out/README.md#quic-sending) and [receiving](../kuic_packets_in/README.md#quic-receiving) do, and by [a test for each](../../generated/kuic_connection/tests/endpoints/differences.rs):

- **What is lost of a ServerHello goes with a probe of the handshake,** as above.
- **A closed connection answers the 1st, 2nd, 4th, 8th packet and so on** that a key opened, and nothing that none did.
- **It closes for three probe timeouts at most,** which the peer's idle timeout doesn't shorten.
- **`handle_unreachable` ends a handshake at once.** `kuic` has a fault for it.
- **A packet of a datagram is dropped if it's to another ID than the first one.**
- **A stateless reset has it drain** (RFC 9000, section 10.3.1), and a close in a Handshake packet is answered even if our side of the handshake ended.
- **A server ignores a Retry,** where `kuic` closed. One that a client drops doesn't put off the handshake's timeout, and one that it takes counts as no ACK of what went before.
- **We start a key phase only as RFC 9001, section 6.1, allows,** also if the application asks.
- **An ACK on any path lets the keys change,** if the packet is of this phase.
- **Nobody is woken for nothing:** not who waits for the end as the connection comes to allow several paths, and nobody by a HANDSHAKE_DONE that comes again.
- **The marks of an ACK count before its path takes the data back,** so we ask for no other ACKs by a window that is about to shrink.
- **The timer of loss detection** runs for what a server sent in 1-RTT as soon as the handshake ends. A datagram from another address doesn't touch it, and what validates an address sets it at once.

## How the two are compared

[`parity/kuic_connection`](../../parity/kuic_connection) compiles [the scripts](src/script.rt) as Rust for both. On `kuic`'s side the same [`edge`](../../parity/kuic_connection/kuic/edge.rs) stands before `kuic`'s own connection, with the same toys for keys and random numbers. Each answer goes in one sum, so a run agrees only if all of it does.

- **[A patch](../../parity/kuic_connection/patch.sh) has `kuic` do most of the lists above our way,** each with its reason. So the comparison says nothing of those, and the tests of the lists do.
- **Three that a patch would have to rebuild stop a run by name:** an unreachable peer in the handshake, and a key with one seal left or none. Up to there both have to agree. Any other difference fails.
- `kuic`'s streams are of a later commit in one condition, and count [our slabs](../../parity/kuic_streams/kuic/slabs.rs), as [for the streams](../kuic_streams/README.md#quic-streams).
- `cargo run -- find COUNT` there lists what differs by where, `reach` how many runs come to each kind of answer, and `explain INPUT` makes one shorter and shows both sides.
