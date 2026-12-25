# The rest of kuic, sans IO and proven

## Goal

`kuic`'s recovery, connection and endpoint are native Rattle, on the wire formats, buffers and stream core that are already ported or on their way. Together they are a whole QUIC stack that touches no socket, clock or key by itself.

`moq` keeps shipping its own `kuic` until the maintainer approves the move.

## Plan

- Follow the split of [`rattle/KUIC_PORTING.md`](/rattle/KUIC_PORTING.md), and split its crates again, since each should stay near 1,000 lines and far below 3,000 functions.
- Cryptography stays behind `kuic`'s traits, whose contracts are assumptions. Time and randomness are arguments.
- One endpoint's proof says nothing of two that talk. [Two connections](/README.md#a-connection-for-rust) are checked over a network that loses a few datagrams. Check full multi-endpoint/congestion/flow-control/endpoint liveness in [`m12`'s protocol-liveness suite](/quest/m12/protocol-liveness/kuic-connection-endpoint.md), and call both tested within their model bounds.
