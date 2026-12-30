# An endpoint for Rust

<!-- proven -->
| Claim | How we know |
|---|---|
| [A QUIC endpoint](#an-endpoint-for-rust) gives a datagram to at most one connection, and none that ended, and strangers can't fill its tables | **Proven** by Rattle, about its MIR, [in detail](#an-endpoint-for-rust). Its Rust is only tested, and `conditional` on [its stand-ins](stand-ins.axioms). That it does what moq's own `kuic` and `kuic-sock` do is **tested** |
<!-- /proven -->

[`kuic_endpoint`](.) says which connection each datagram belongs to, and starts and ends connections. It is a port of `kuic`'s [`endpoint`](https://github.com/moq-dev/moq/blob/db25a8857684861cefd2bdd681d4ec310fd9c46d/rs/kuic/src/endpoint.rs) with its settings and the token cache, and of `kuic-sock`'s [`demux` and `admission`](https://github.com/moq-dev/moq/tree/db25a8857684861cefd2bdd681d4ec310fd9c46d/rs/kuic-sock/src). It does no IO, and the caller keeps each [`Connection`](../kuic_connection/README.md#a-connection-for-rust) by its number:

```rust
match endpoint.handle(&datagram, &arrived, wall, &mut out) {
    Taken::Nothing => {}
    Taken::Answer => socket.send(arrived.remote, &out),
    // The path that the ID was given for, or that the reset token is of.
    Taken::Connection(id, path) => links[id].receive(&mut datagram, Arrived { path, ..arrived }),
    Taken::Attempt(id) => {
        // Or `retry`, `refuse` or `ignore` it. `accept` says what the TLS session has to say, too.
        if let Ok((begun, first)) = endpoint.accept(id, now, &mut out) {
            let config = Config { max_paths: begun.max_paths, ..config };
            // The TLS session tells the peer of the same limits.
            let session = session(parameters(&config, &begun.says).expect("valid settings"));
            let made = Connection::new(begun.start, &config, session, random, tokens);
            // It receives what the client sent so far. If it can't start or fails at once, the attempt is over.
            if let Ok(it) = endpoint.join(id, made, first, &mut out) { links.insert(id, it); }
        }
        // For a client that was refused.
        if !out.is_empty() { socket.send(arrived.remote, &out) }
    }
}
// Then, and after each call to a connection. It gives and forgets the connection's IDs itself.
while let Some(event) = endpoint.next_event(id, &mut links[id], now) { … }
```

**Several paths:** set `max_paths` in the endpoint's `Settings`, and give each connection that of its `Begun`. Every path has IDs and a reset token of its own, so its ID alone says which path a datagram is for. The sockets are the caller's: what `transmit` gives leaves by its `socket`, which is the one that `open_path` named. That is [compared with `kuic`](../kuic_connection/README.md#how-the-two-are-compared), and not proven.

| Crate | |
|---|---|
| [`kuic_tables`](../kuic_tables) | Which owner a name leads to, what waits for attempts that nobody accepted, and the tokens that a client keeps |
| [`kuic_demux`](../kuic_demux) | Whether a datagram of a shared socket is for QUIC, WebRTC or SRT, a queue that no source fills alone, and the end of a listener |
| [`kuic_endpoint`](.) | What Rust calls, and the scripts |

| | |
|---|---|
| **No panic, overflow or index out of bounds** on any datagram or call, and each call ends, for a 32-bit and a 64-bit `usize` | **Proven,** up to `mir2rs` and [the table in Rust](../../stand-ins/src/provider.rs) |
| **A connection ID leads to at most one path of one connection,** and so does each other name: where a client's first packets went, the addresses of a peer without IDs, and a reset token ([`Valid`](../kuic_tables/specs/Routes.antt)). `handle` gives a datagram to a connection with a path only by a name that leads to that path | **Proven** |
| **An ID that was retired leads to nobody,** unless the endpoint gives it out again, and nothing leads to a connection that ended, by any path. Nor does anything lead to a path beside path 0 that is gone. Path 0 has no ID and no reset token left then, but keeps what led there in the handshake until its connection ends. No path outlives its connection in the tables, and no number of a connection is used twice, so what comes late for an old one does nothing | **Proven** for `retire`, `forget_reset_token`, `end_path` and `end` |
| **Strangers can't fill a table:** the attempts, and what each and all of them keep, stay within the settings' limits ([`Bounded`](../kuic_tables/specs/Attempts.antt)). An owner has 32 names at most, the token cache as many servers as it may, and the addresses that got a reset 256 slots. There are exactly as many owners as attempts, connections and their other paths, of which a connection has 255 at most, so only the attempts that the caller accepts and the connections that it dials can add more ([`Split`](../kuic_tables/specs/Members.antt)) | **Proven** |
| **A source has at most an eighth of a queue,** so it takes eight to fill it, and a queue has at most as many items and sources as its capacity, since each item costs something ([`Shared`](../kuic_demux/specs/Queues.antt)) | **Proven** |
| **No peer can pick keys that collide:** each table by a peer's key hashes with SipHash-2-4 and a random key. The keys of the unseeded tables are our own numbers, each below the count of those that we gave out | **Proven,** but for that the endpoint draws the seeds, which only the code says |
| It does what `kuic` and `kuic-sock` do: whom each datagram goes to, each byte that the endpoint sends, what a connection starts with, and what is kept | **Tested** by `just parity kuic_endpoint` on 300,000 random scripts each of the endpoint, the token cache, the demux and the listener's end. They have Retries and tokens that are old, forged, damaged or used twice, resets, IDs that run out, limits that are reached, and connections whose paths get, lose and share IDs and reset tokens |
| The Rust answers as Rattle's interpreter and those two | **Tested** on [146 recorded scripts](mir/cases.txt) in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7), and on 67 of them in Miri |
| Several connections of two endpoints get their streams across, with every kind of ID, a Retry and tokens, over a network with noise in it. A server that restarts resets its old connections. With several paths, each leaves by its own socket, one that dies or is abandoned hands on to another, and one that is gone leaves nothing | **Tested** [with toys](../../generated/kuic_endpoint/tests/endpoints/main.rs), in Miri too, and [with `rustls`](../../generated/kuic_endpoint/tests/endpoints/tls.rs) on 64-bit hosts |

**What stays in Rust** is an entry of the table, a [`Keeper`](../../stand-ins/src/provider.rs): the keys of Initial packets and of tokens, HMAC-SHA-256 for the reset tokens, and the log of the tokens that were used, for which moq has `fastbloom`. Nothing is proven of those, of how long they take, or of the random numbers. The caller derives the keys from its secret.

**It differs from `kuic`:**

- **A connection without IDs that ends leaves the next one of its address alone.** In `kuic`, [the next one is never reached again](https://github.com/moq-dev/moq/issues/13967). [A test](../../generated/kuic_endpoint/tests/endpoints/main.rs) shows ours, and the comparison patches `kuic`.
- **`handle` costs a copy** of each datagram that starts an attempt or waits for one, since the caller's buffer isn't taken. A datagram for a connection isn't copied. A client's first packet is decrypted twice, once in a copy to see whether it is real, and once by its connection.
- **A path has 32 names at most,** and `new_ids` gives fewer at that limit. `kuic` counts on what the peer may ask for.
- **The caller accepts in two steps,** `accept` and `join`, so the endpoint is free while TLS starts.
- **No ID of ours is one that another client's first packets go to.** `kuic` may give out such an ID if its IDs are short, since after a Retry a client's packets go to an ID that it made up, and those would then reach the wrong connection. The comparison patches it.
- **An endpoint refuses `max_paths` without IDs** as it starts. `kuic` does so for a server, and for a client once it dials.
- **A queue refuses an item that costs nothing,** since it could hold any number of them. `kuic-sock` takes it.

There is no `qlog`, and no benchmark yet. The sockets, timers and tasks are the caller's.
