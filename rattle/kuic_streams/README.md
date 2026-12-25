# QUIC streams

<!-- proven -->
| Claim | How we know |
|---|---|
| [QUIC's streams](#quic-streams) over a network that loses, repeats and reorders packets never panic, never send or take more than was granted, and give a stream's reader each byte once and in order | **Proven** by Rattle, about their MIR, [in detail](#quic-streams) |
| They do the same as moq's own `kuic`, and two endpoints get every byte across | **Tested**, [in detail](#quic-streams) |
<!-- /proven -->

[`rattle/kuic_streams`](.) is the streams and datagrams of a QUIC connection, over a network that loses, repeats and reorders packets. It is a port of `kuic`'s [`streams`](https://github.com/moq-dev/moq/tree/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/kuic/src/connection/streams) and [`datagram`](https://github.com/moq-dev/moq/blob/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/kuic/src/connection/datagram.rs). It does no IO, has one owner and takes the time as an argument. [The connection around it](../kuic_conn/README.md#quic-connection) has crates of its own.

| Crate | Holds |
|---|---|
| [`kuic_receive`](../kuic_receive) | What the peer sends: each stream's bytes on [`kuic_buffer`](../kuic_buffer/README.md#quic-buffers)'s `Assembler`, the window, and a limit on the peer's rate |
| [`kuic_send`](../kuic_send) | What we send: each stream's bytes until the peer has them, resets, and what ACKs tell |
| [`kuic_stream_state`](../kuic_stream_state) | All streams with their control frames and datagrams, and the end of a session |
| [`kuic_streams`](.) | What Rust calls, and the scripts |

It shares the order, the line of writers and the credit with [QMux](../qmux/README.md#qmux), in `qmux_order`, `qmux_half` and `qmux_streams`. Those are generic over what a transport keeps of a stream, so QMux has no `Assembler`.

| | |
|---|---|
| **No panic, overflow or read out of bounds,** whatever a peer or a caller does (`#![never_panics]`), and each call ends (`#![total]`), for a 32-bit and a 64-bit `usize`. The two scripts end too | **Proven** |
| **A stream's reader gets each byte once and in order,** whatever the order of the frames, and however often one comes. It gets what came for that offset first, and stops only at a gap ([`Arriving`](../kuic_receive/src/arriving.rt)) | **Proven**, for the bytes of one stream |
| **We never take more than we granted, nor send more than the peer did,** on a stream or on all of them | **Proven**, by [QMux's contracts](../qmux/README.md#qmux) |
| **A limit on the rate holds:** each time that all streams get credit, it ends at most as far ahead of what came as the peer earned by then ([`Flow`](../kuic_receive/src/flow.rt)) | **Proven** |
| **No byte is forgotten:** one that was written, or lost, stays due until a frame has it, the peer acknowledges it or a reset cuts it off. Nothing new is skipped ([`Outgoing`](../qmux_half/src/outgoing.rt)) | **Proven**, for the bytes of one stream |
| **A STREAM frame fits** in the space that it gets, if that is 16 bytes and its type and ID ([`Outbox`](../qmux_half/src/outbox.rt)) | **Proven** |
| **The bytes that wait for an acknowledgement take at most the send window** and a slab on the heap. The window counts the slabs of all streams and about what their lists of ranges take, and nothing else | Only **tested**: the comparison has `kuic` count by [a model of our slabs](../../parity/kuic_streams/kuic/slabs.rs), and stops at any difference |
| That a frame reaches its stream, and that a stream with bytes due gets its turn. Who goes first, whom a call wakes, how many streams may be open, which one is evicted, which error a peer's mistake gives, when a lost control frame is sent again, what a session's end keeps, and all about datagrams, packets that fit included | Only **tested**, as in the rows below |
| The Rust that we translate it to answers as Rattle's interpreter and as `kuic` itself | **Tested** on [462 recorded scripts](moq.txt) in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7), on some of them in Miri, and by `just parity kuic_streams` on 1 million random scripts of each kind: two endpoints over a bad network, and one whose peer sends any frames and acknowledges any packets |
| **Two endpoints go on together.** Every byte arrives, once and in order, each writer learns of it, and nobody sleeps for good | **Tested** on [random pairs](../../generated/kuic_streams/tests/endpoints.rs) that lose or repeat up to half of all packets, with windows from 40 bytes and limits on the rate. `kuic` passes the same test |

**It differs from `kuic`:**

- **In what it takes and answers**, as [QMux](../qmux/README.md#qmux) does: groups are numbers, a second lease hands the first one back, streams that tie are evicted by their IDs, and the send window counts our slabs, where `kuic` counts the buffers that its caller handed over. The comparison has `kuic` do the last two our way.
- **Bytes.** `kuic` keeps each datagram's `Bytes`. Ours copies what is in order into one `Vec` for each stream. Only what comes after a gap waits in an `Assembler`, so a stream without loss has none.
- **What a peer sent twice.** The first byte that came for an offset stays, which matters only for a peer that breaks QUIC. The scripts send what `kuic` treats alike.
- **ACKs that an application watches** give an event with the offset and the last count for each stream, in place of a callback. None is woken for it.
- **`discard_unread`** also gives back the credit of what it forgets, of which nobody hears, as the connection ended.
- What a packet carried is counted by whoever reads its frames, and not by the streams.

`just rs-bench kuic_streams` runs each flow with 4,096 packets and with twice as many, beside `kuic`'s own streams. The difference is what a packet costs both endpoints together, once the flow is steady. This is measured, and not proven.

| Instructions for each packet | `kuic` | Ours | |
|---|---|---|---|
| 1 stream, 10 in flight | 10,337 | 7,584 | −27% |
| 1 stream, 1,000 in flight | 10,110 | 7,857 | −22% |
| The same, 1 in 10 lost | 13,376 | 12,464 | −7% |
| 1,000 streams, 10 in flight | 10,234 | 10,873 | +6% |
| 1,000 streams, 1,000 in flight, 1 in 10 lost | 11,514 | 12,757 | +11% |
| A stream for each packet, 10 in flight | 12,435 | 10,314 | −17% |
| A stream for each packet, 1,000 in flight | 12,614 | 11,337 | −10% |
| The same, 1 in 10 lost | 14,183 | 14,350 | +1% |
| Datagrams, 10 in flight | 6,998 | 4,421 | −37% |
| Datagrams, 1,000 in flight, 1 in 10 lost | 7,310 | 4,431 | −39% |

`kuic` hands each waiting task a waker. The comparison's table of those tasks takes 348 to 3,931 instructions, which are left out here. Ours has its own table of who waits, and the numbers have what that costs. A tenth means little: glibc's allocator takes other ways from build to build, which moved single flows by up to that much on either side.

**An ACK walks no lost packet that it isn't about.** On a single stream, to lose one packet in ten adds 3,300 instructions to each packet in `kuic` and 4,600 in ours, with 1,000 in flight. In ours, what waits for a lost packet is [in pages](../kuic_buffer/README.md#what-the-buffers-cost).

**With many streams open, ours costs a little more,** as we look a stream up in trees, where `kuic` has hash maps.

**Sharing its crates costs QMux nothing.** A record takes 3 to 32 instructions more than before, of 5,793 to 11,687, and 27% fewer if each is a stream of its own, as small streams no longer zero a slab of 4 KiB.
