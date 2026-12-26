# [M] Adapt native QUIC streams to MoQ sessions

## Goal

Provide the native relay with an owned QUIC connection and a stock MoQ stream/session adapter, so `moq-lite` control, request, group, and datagram traffic runs on real QUIC streams. Remove the assumption that `native_relay/shard`'s private length/kind TCP framing is a wire-compatible transport.

## Plan

- Define a sans-IO boundary between the native UDP/event loop, `kuic_endpoint`/`kuic_connection`, and the existing `moq_session`/`moq_lite` cores. The boundary owns each native QUIC connection, its stream IDs and flow-control state, and all packet bytes until the connection explicitly releases them. It must let `kuic_connection` authenticate and classify packets. Drop unauthenticated or malformed datagrams without ending a live connection, and close only for a fault in a packet the connection opened or for a MoQ protocol error. Refuse unsupported input rather than guessing a stream or falling back to the private relay wire format.
- Map bidirectional and unidirectional QUIC streams, FIN, reset, STOP_SENDING, datagrams, and backpressure into the existing MoQ session actions. Preserve bounded buffers and make copies or conversions explicit at the binding points. Keep `native_relay/shard`'s current length/kind framing as an internal test harness only, or delete the path once the adapter has equivalent coverage.
- Negotiate the stock MoQ protocol versions and setup path used by `moq-net`/`moq-lite`, including the versioned ALPN and the no-ALPN MoQ Lite negotiation. Refuse versions and stream types the adapter does not implement, naming the construct in the error or close reason.
- Differentially test the adapter against `kuic_connection`, `moq_session`, and the stock `moq` client. Cover fragmented headers and messages, concurrent streams, datagrams, FIN/reset races, flow-control exhaustion, malformed varints, and connection teardown. Check every translated Rattle function against its interpreter and separate MIR proof claims from foreign networking and stock-client tests.

## Related

- [`native_kuic_provider`](/rattle/native_kuic_provider) - adapt the QUIC cores to its checked outcomes when linking them natively. The deterministic interpreter contracts cannot describe the foreign keys.
- [/rattle/native_relay](/rattle/native_relay) - current private length/kind framing and shard logic
- [/rattle/kuic_endpoint](/rattle/kuic_endpoint) - endpoint admission and datagram ownership
- [/rattle/kuic_connection](/rattle/kuic_connection) - sans-IO QUIC connection state machine
- [/rattle/moq_session](/rattle/moq_session) - MoQ session core to drive at the transport boundary
- [/native](/native) - native TLS and UDP support

## Hosts

- linux - native Rattle and the QUIC socket/event loop run on x86-64 Linux
- x86_64
