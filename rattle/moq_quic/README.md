# MoQ over QUIC

<!-- proven: moq_quic_checks -->
| Claim | How we know |
|---|---|
| [`moq_quic`](#moq-over-quic) never panics or overflows whatever a peer sends, each step ends, and it knows of at most 256 streams | **Proven** by Rattle, about its MIR |
| [`moq_quic`](#moq-over-quic) moves a `moq-lite` session's bytes over QUIC streams and agrees on a version as `moq-net` does | **Tested** by the scripts and native stock-client test, [in detail](#what-the-scripts-do) |
| `moq_quic_checks`, the scripts that connect two of these, never panics or overflows | **Proven** by Rattle, about its MIR. Its Rust is only tested, and `conditional` on [its stand-ins](../moq_quic_checks/stand-ins.axioms) |
| Groups and datagrams arrive as they were written over a network that loses, repeats and damages packets, and no client's streams can break the server | **Tested** by those scripts, in Rattle's interpreter and through `mir2rs`, [in detail](#what-the-scripts-do) |
<!-- /proven -->

[`native_moq`](../native_moq/README.md#moq-over-native-quic) uses this for real connections. [`moq_session`](../moq_session/README.md#sessions) says what to open, write and end, and [`kuic_conn`](../kuic_conn/README.md#quic-connection) has streams. [`Driver`](src/driver.rt) is between them. It has no IO, clock or lock, and one owner:

```rust
let mut driver = Driver::new(is_client, now);
// On each timer or input event, advance to the current time before polling.
driver.advance(&mut session, now);
// Poll after every call of the session too.
loop {
    match driver.next(&mut conn, &mut session) {
        // What TLS agreed on, if anything.
        Step::Connected => driver.start(alpn),
        // For the application.
        Step::Tell(event) => { … }
        Step::Over(end) => { … }
        Step::Busy => {}
        Step::Idle => break,
    }
}
// Then the connection transmits. Come back at `driver.due(&session)`, or at the connection's own timeout.
```

| QUIC | The session | |
|---|---|---|
| A stream of the peer's | `accept` | Our answers on it go before any group, like the session's own requests. If the session has no room, the first one waits, and the others stay with the connection, whose limits then hold the peer up |
| Bytes | `recv` | **Lent** from the connection's buffers. What the session leaves stays there, and counts against the peer's window |
| FIN | `fin`, after all bytes and all datagrams that came before it | |
| RESET_STREAM, or bytes that the connection dropped | `reset` | A code above 32 bits becomes `u32::MAX`, which means nothing in MoQ |
| STOP_SENDING | `stopped` | |
| `write`, as much as the windows let it | `bytes` and `wrote` | **Copied** once into the connection, which keeps them until they are acknowledged |
| DATAGRAM | `recv_datagram`, and `next_datagram` | Lent on the way in, **copied** once on the way out |
| CONNECTION_CLOSE | `Close`, and `abort_session` | The reason names the code |

**What a connection holds of its peer has two owners,** and the driver isn't one: the connection's windows, and the session's own limits. The driver keeps a number, a priority and some flags for each stream of the session, and the IDs of at most two streams that wait.

## Versions

Only `moq-lite-07` is spoken. As in `moq-net`:

| ALPN | |
|---|---|
| `moq-lite-07` | The session starts at once |
| `moql`, or none | The client's first stream has a SETUP in the framing of `moq-lite-01`, with the versions that it speaks, and the server answers with the one it takes. The session then starts on other streams. Both have 30 seconds for it, like those of `moq-net` |
| Anything else | The connection is closed with `VERSION_NEGOTIATION_FAILED` (0x15) and `unsupported MoQ version: NAME`. So is one whose SETUP has no version of ours, with `none in common` |

A SETUP is read in place and never buffered, however long its list is. If the client says more on that stream before it has the answer, the connection is closed for it. After that the stream is left, and what comes on it is dropped. **There is no fallback**: a client with another version isn't guessed at, and a stream whose type nobody knows is the session's to refuse.

## What the scripts do

[`moq_quic_checks`](../moq_quic_checks) runs both sides of real `kuic` connections, that only keep nothing secret, over [a network](../moq_quic_checks/src/net.rt) that loses, repeats, damages and delays datagrams. The windows go down to 20 bytes for a stream and 200 for a connection, and the streams to 4, so that messages and their varints come in pieces, and streams wait for each other.

| Script | |
|---|---|
| [`pair_cases`](../moq_quic_checks/src/cases.rt) | One side publishes and the other subscribes, under any of the ALPNs above or with one that nobody speaks. Either may close or leave at any time. Each group that comes is as it was written, the subscription completes, and in the end neither side has a stream left |
| [`flow_cases`](../moq_quic_checks/src/flow.rt) | Groups one at a time, each of which has to arrive, groups that are reset, subscriptions that are left and begun again, and datagrams. None of those comes twice or changed, and none is missing if the network loses none |
| [`wire_cases`](../moq_quic_checks/src/cases.rt) | A client without a session puts any bytes on any streams, with FIN, RESET_STREAM and STOP_SENDING between them, and any datagrams. The server closes only with a code of the protocol, stays within its limits, and has no stream left in the end |
| [`rule_cases`](../moq_quic_checks/src/rules.rt) | Rules that random scripts seldom come to: a client that says more after its SETUP is refused, and the answer to a request comes while a large group waits for the network |

Rattle's interpreter and the translation give the same answers to [167 recorded scripts](../moq_quic_checks/mir/cases.txt). The [tests](../../generated/moq_quic_checks/tests/interpreter.rs) run 2,000 random ones of each kind too, and `SCRIPTS=100000` as many as one likes. [The other parts](../moq_session/README.md#sessions) are compared with `moq-net` and `kuic` on their own.

**Not proven:** that a session's bytes go to the right stream, that no wake is lost, that the windows are right for MoQ, and all that the scripts show.
