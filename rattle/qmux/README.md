# QMux

<!-- proven -->
| Claim | How we know |
|---|---|
| [`qmux`](#qmux), QUIC's streams over a transport that keeps the order, never panics, never sends or takes more than was granted, and stays closed once it is | **Proven** by Rattle, about its MIR, [in detail](#qmux) |
| `qmux` does the same as moq's own `kuic`, and two of its endpoints come to rest on every small schedule | **Tested**, [in detail](#qmux) |
<!-- /proven -->

[`rattle/qmux`](.) is `kuic`'s `connection::mux`: QUIC's streams and datagrams, with credit, priorities, keep-alives and a close, over a transport that keeps the order, such as TCP or a WebSocket. It is a port of moq's [`mux`](https://github.com/moq-dev/moq/tree/4a2530cbbb32d9fbed86c218e14d5bc8bd34b8a0/rs/kuic/src/connection/mux) and [`streams`](https://github.com/moq-dev/moq/tree/4a2530cbbb32d9fbed86c218e14d5bc8bd34b8a0/rs/kuic/src/connection/streams), on drafts 00, 01 and 02. It does no IO, has one owner and takes the time as an argument:

```rust
let mut client = qmux::Endpoint::new(config, None, now)?;
loop {
    // The first is our parameters. No stream opens before the peer's arrive.
    while let Some(record) = client.transmit(now) {
        send(record);
        client.transmitted();
    }
    client.handle_record(&receive(), now);
    if let Ok(Some(stream)) = client.open(true, None, 0) {
        client.write(stream, b"hello");
    }
}
```

A call that has to wait gives `None` or `false`, and `next_wake` says later whom to call again. Five crates make it: [`qmux_wire`](../qmux_wire) has the frames, parameters and timers, [`qmux_order`](../qmux_order) says who goes next, [`qmux_half`](../qmux_half) has each half of a stream and the credit, [`qmux_streams`](../qmux_streams) all streams, and [`qmux_connection`](../qmux_connection) the connection.

| | |
|---|---|
| **No panic, overflow or read out of bounds,** whatever a peer or a caller does (`#![never_panics]`), and each call ends (`#[total]`) | **Proven** |
| **We never send more than the peer granted,** on a stream or on all of them, and what all sent is exactly what each did, those that closed included ([`Outbox`](../qmux_half/src/outbox.rt), [`Outgoing`](../qmux_half/src/outgoing.rt)) | **Proven** |
| **We never take more than we granted,** on a stream or on all of them. No credit is made up: what the peer may still send and what readers hold fit in the window, with what it is still over after it shrank. Credit counts as granted once we decide on it, before the peer hears ([`Inbox`](../qmux_half/src/inbox.rt), [`Incoming`](../qmux_half/src/incoming.rt)) | **Proven** |
| **A STREAM frame has as many bytes as it says** on drafts 01 and 02, and parameters and pings are read as they were written | **Proven** |
| **The first close wins.** After it a record, a timeout or another close changes nothing, `open`, `write` and `send_datagram` fail and change nothing, and `transmit` takes nothing more from a stream ([`Connection`](../qmux_connection/src/connection.rt)) | **Proven** |
| How many streams may be open, who goes first, whom a call wakes, when it pings or times out, which stream is evicted, which error a peer's mistake gives, that nothing follows the reason of a close, and that draft-00 has each frame in a message of its own | **Tested** |
| The Rust that we translate it to answers as Rattle's interpreter and as `kuic` itself | **Tested** on [462 recorded scripts](moq.txt) in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7), on some of them in Miri, and by `just parity qmux` on 1 million random scripts of each kind: two endpoints joined, and one that gets any bytes |
| It passes [43 of moq's own tests](../../generated/qmux/tests/kuic.rs) of `mux`, golden bytes included | **Tested**, also in Miri |
| **Two endpoints go on together.** A writer without credit gets some, the reason of a close arrives, and both come to rest | **Tested** by [`klaw`](../../generated/qmux/tests/endpoints.rs), on every schedule of one stream of at most 3 bytes, a window of 1 or 2 and a transport with room for 1 or 2 records each way |

No proof about one endpoint says that two go on, so `klaw` also has to find two bugs in what drives them: one doesn't send the credit that a reader gave back, and one ends the transport before the reason of a close is out. Its states are the same if their endpoints answer the same to a list of questions. A test checks that such states go on alike, for one step.

**It found a bug of `kuic`,** [which ours has too](https://github.com/moq-dev/moq/issues/13449). If a full window arrives between two reads, the reader loses its stream, though it keeps up.

**It differs from `kuic`:**

- What a stream received is a plain queue of bytes, as QMux refuses what is out of order. Ours copies each byte into it.
- A send window counts the bytes that weren't acknowledged. `kuic` counts the memory that they keep alive, which our buffers don't share. The comparison has `kuic` count ours.
- A close's reason stays bytes, where `kuic` replaces what isn't UTF-8.
- To lease a stream again while a lease is out hands that one back unread, where `kuic` panics.
- A record that arrives wakes whoever waits to send, as it may ask for an answer or credit. `kuic` counts on one task that receives and then sends. The comparison wakes it too.
- An endpoint is also refused if its `max_record_size` is below what a peer takes. `kuic` only writes that down.
- Groups are numbers, and one that is closed is refused, where `kuic` has handles that closing takes.
- When it evicts, streams that tie go in order of their IDs, where `kuic` has the order of a hash map.
- To take back credit that a writer didn't use, ours builds the map of all such grants again, where `kuic` edits it in place. Both walk all of it. What a stream received is one `Vec`, so its growth now and then moves all that is queued in that stream.
- What only QUIC needs isn't there, as retransmission, limits on the rate, and to quiesce. [QUIC's streams](../kuic_streams/README.md#quic-streams) have it.

We haven't compared speeds, and [nothing gives it to TypeScript yet](../../quest/m14/mir2js-collections-and-moq.md).
