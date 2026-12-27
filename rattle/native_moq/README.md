# MoQ over native QUIC

<!-- proven -->
| Claim | How we know |
|---|---|
| [`native_moq`](#how-we-know) runs MoQ sessions over native QUIC with real TLS | **Tested** in the native-ffi integration run |
<!-- /proven -->

[`native_moq`](.) is an endpoint for [programs that Rattle's own compiler makes](../native_ffi/README.md#foreign-calls), whose connections speak MoQ. A [`Host`](src/host.rt) owns all of it: the [router](../kuic_endpoint/README.md#an-endpoint-for-rust) with its connection IDs, the [keys](../native_kuic_provider), and for each connection its TLS, its streams, its buffers, a [`Driver`](../moq_quic/README.md#moq-over-quic) and a [session](../moq_session/README.md#sessions). It has no IO and no clock.

```rust
match host.hear(&mut packet, arrived, wall, &mut out) {
    // Dropped, or for a connection, which drops what it can't authenticate.
    Heard::Nothing | Heard::Peer(_) => {}
    Heard::Answer => send(arrived.remote, &out),
    // Or `retry` or `refuse` it.
    Heard::Asked(id) => match host.accept(id, session, wall, &mut out) {
        Joined::Peer => {}
        Joined::Refused(_) => send(arrived.remote, &out),
    },
}
loop {
    match host.next(&mut out) {
        Did::Send(sent) => send(sent.transmit.remote, &out),
        Did::Tell(id, event) => { … host.session(id) … }
        Did::Over(id, end) => { … host.conn(id) says why … }
        // All that the connection had is released.
        Did::Gone(id) => { … }
        Did::Busy => {}
        Did::Idle => break,
    }
}
// Then wait for a packet until `host.due()`, and call `host.advance(now)`.
```

- **Packets are lent.** One that comes is decrypted where it is, and one that goes is written to the caller's `out`. Only an attempt to connect keeps a copy, within [the router's limits](../kuic_endpoint/README.md#an-endpoint-for-rust).
- **A packet that isn't the peer's ends nothing.** One without a connection, one that is malformed, and one that doesn't authenticate are dropped. A connection ends for a fault in a packet that it could open, for an error of MoQ's, by its idle timeout, or if the provider fails.
- **A `Host` is linear.** [`end`](src/host.rt) retires each connection that is left, and the compiler refuses a program that forgets it. Before that, `Did::Gone` says that one is released: once it drained, or at once if nothing can be encrypted any more.
- **The connections take turns,** after each packet and after 64 steps. There are at most as many as the caller says.
- **ALPN** comes with the [`Identity`](../native_crypto/src/foreign.rt): `offer` gives it a list of protocols. If TLS finds none in common, the client gets `no_application_protocol` (0x178), as [RFC 9001](https://www.rfc-editor.org/rfc/rfc9001#section-8.1) demands. If it offers one that MoQ can't speak, [the driver](../moq_quic/README.md#versions) names it in the close.

[`native_relay`](../native_relay/README.md#native-relay) doesn't use this yet, and has a framing of its own over TCP, which nothing else speaks.

## How we know

Rattle proves that it never panics or overflows, about its MIR, [if the axioms about the foreign code hold](../native_ffi/README.md#foreign-calls). All else is **tested**: that packets reach their connection, that every wake comes, and that each peer is released. It has no translation, so no interpreter checks it either. `just native-ffi` proves the program that uses it, and runs [both ends in memory](../native_ffi/src/moq.rt) with real TLS, after a Retry: by ALPN, by a SETUP, without any ALPN, and with versions that are refused. A client publishes 12 groups and some datagrams, and gets them back. Before each packet comes a damaged copy of it, a half of it, and two that are nothing. In the end both sides have released everything.

## moq's own client

```bash
just native-moq     # prove rattle/native_ffi, and have moq-tokio talk to its image
```

[`parity/native_moq`](../../parity/native_moq/src/main.rs) shares no code with this. It has `moq-tokio`, at the commit that [`moq_session`](../moq_session/README.md#sessions) is compared with, connect by `moqt://` to `native_ffi serve`, which sends a broadcast of the client's back under another name:

| Client | |
|---|---|
| `moq-lite-07`, or all versions that it has | ALPN picks `moq-lite-07`. 30 groups come back as they were, of which the last has a frame of 2 MB, and 50 datagrams, and both tracks end. The client's `close` finds nothing left to wait for |
| `moq-lite-07` with older ones, from a server that only has `moql` | The same, after a SETUP |
| Six at once | Each gets its own back |
| `moq-lite-06` or `moq-transport-18` | Refused by TLS, `no application protocol in common` |
| `moq-lite-01` or `moq-lite-02`, which are `moql` too | Refused after the SETUP, `unsupported MoQ version: none in common` |

**Not tested:** our client with moq's server, as an [`Identity`](../../native/src/tls.rs) trusts only its own certificate, WebTransport, which needs HTTP/3, and a real network. A client of `moq-tokio` never comes without ALPN over QUIC itself, so only our own does here.
