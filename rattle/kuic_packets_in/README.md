# QUIC receiving

<!-- proven -->
| Claim | How we know |
|---|---|
| [`kuic_packets_in`](#quic-receiving) parses arbitrary datagrams without panics, overflow or out-of-bounds reads and always ends, given a controller and cipher with those guarantees | **Proven** by Rattle, about its MIR |
<!-- /proven -->

[`kuic_packets_in`](.) takes a datagram of a path apart: into packets, and each into frames. It ports `connection/mod.rs` from `handle_datagram` to where `process_payload` acts on a frame, at [`db25a88`](https://github.com/moq-dev/moq/tree/db25a8857684861cefd2bdd681d4ec310fd9c46d/rs/kuic). It is the first code to read what a stranger sends:

```rust
let (mut datagram, credit) = Datagram::new(&mut bytes);
'packets: while let Some(sealed) = datagram.next(&ids, grease) {
    let reader = Reader { session: &mut session, timers: &mut timers, kept: &mut kept };
    if let Step::Data(mut packet) = open(&mut path, &mut ring, &reading, reader, arrived, sealed) {
        while let Some(frame) = packet.next(&rules, &mut stats) {
            match frame {
                Ok(it) => act(it),
                Err(error) => { packet.give_up(); close(error); break 'packets; }
            }
        }
        let read = packet.finish(&mut path, context, max_ack_delay, None);
    }
}
credit.count(&mut path, &arrived, local, context, &frequency);
```

What comes back can't be ignored by accident. `Step` lists all that a packet may be. A packet that opened and the `Credit` of a datagram are linear, so the program compiles only if each is read to its end or given up by name, and counted. Handshake packets give a `HandshakeFrame`, which has no variant for a frame that isn't allowed there.

| | |
|---|---|
| **No panic, overflow or index out of bounds** (`#![never_panics]`) on any bytes at all, and each call ends (`#![total]`), for a 32-bit and a 64-bit `usize`, and any congestion controller and cipher that do so | **Proven** |
| **What no key opens changes nothing but the count for the integrity limit** ([`Judged`](specs/Open.antt)). What is dropped for its address, its token or its header changes nothing at all. A packet that comes in the handshake before its keys changes only what is kept. A client may keep any such packet, and a server only 0-RTT ([`Stops`](specs/Open.antt)) | **Proven** |
| **No packet number is taken twice** ([`at_most_once`](lemmas/Once.antt)), over any number of packets, whatever happens between them that forgets no number | **Proven** for `open`, and [no call of a connection](../kuic_conn/README.md#quic-connection) forgets one |
| **What is kept is bounded:** 4 packets without keys and 16 of 1-RTT before the handshake ended, each of at most 65,535 bytes ([`Kept`](src/kept.rt)). One that is kept comes back as it was, and in order | **Proven** |
| **Only the frames of [RFC 9000's table 3](https://www.rfc-editor.org/rfc/rfc9000#section-12.4) are read at each level** ([`in_handshake`](specs/Frames.antt), [`may_send`](specs/Frames.antt)), and in 0-RTT and 1-RTT only those that this peer may send by its side and by what we told it. ACK, CRYPTO, HANDSHAKE_DONE, NEW_TOKEN and PATH_RESPONSE are never read from 0-RTT, nor are ACK_FREQUENCY, IMMEDIATE_ACK, OBSERVED_ADDRESS and any frame of [RFC 10069](https://www.rfc-editor.org/rfc/rfc10069), also once the handshake is over and several paths are allowed ([`in_zero_rtt`](specs/Frames.antt)). Both types of CONNECTION_CLOSE are, as the table says. The packet's own header says that it is 0-RTT, so no caller can forget it. Of the types that [`Reads`](../kuic_frame/specs) describes, each that is allowed is read as it was written | **Proven** |
| **A datagram counts once,** and to an address that isn't validated only if it came from there ([`Credit::count`](src/datagram.rt)) | **Proven** |
| **A packet is acknowledged only once all its frames were read,** and then it waits for its ACK. If it asks for one, that is due at once in the handshake or after a CE mark, and else a timer runs. If it doesn't, no ACK is due, so ACKs aren't answered with ACKs ([`Hears`](specs/Numbers.antt)). It can only go unacknowledged if 64 ranges of later packets are | **Proven**, up to the queue of ACKs. That [`transmit`](../kuic_packets_out/README.md#quic-sending) sends them in time is tested |
| During the handshake, and from a peer that may not move, only packets from the path's address are read. No 1-RTT packet is before the handshake ended (RFC 9001, section 5.7). A server's Initials all need the token of the first. Packets without protection go only to a client in its handshake, as `Plain`, and change nothing | **Proven** |
| Two ends finish a handshake and deliver their streams while a stranger sends too, over a network that loses, repeats, reorders and damages datagrams | **Tested** by [`just kuic-packets`](../kuic_packets.sh) on random connections, with toy keys, in an unproved build and, some of them, in Rattle's interpreter. It also reads [made-up packets](../kuic_packets_script/expected.txt), with each frame at each level, that we checked one by one |
| The header is read right, and a key opens only what the peer sealed | [As for the wire](../kuic_wire/README.md#quic-wire), and trusted to the crypto provider |
| It does what `kuic` does with the same packets, and so does the Rust that we translate it to | **Tested**, as part of [the connection](../kuic_connection/README.md#a-connection-for-rust) |

**What a stranger or a peer can make it do** is bounded for each datagram:

| It sends | The bound |
|---|---|
| Many packets in one datagram | Each takes at least a byte, and `next` never sees one twice. **Proven** |
| Garbage that has to be decrypted | One key for each packet, or two while the phase before may still come. It's as much work as the datagram has bytes, and each counts to the integrity limit, which ends the connection. The limit is **proven** |
| Packets whose keys never come | 4 copies, only in the handshake: of any packet at a client, and of 0-RTT alone at a server. **Proven** |
| 1-RTT packets before the handshake ended | 16 copies, only of what the peer's key opened. **Proven** |
| Many tiny frames | Each takes at least a byte, which is **proven**, and a run of PADDING is one |
| ACK ranges without end | At least 2 bytes each, read once as an iterator. Of the peer's packets we keep 64 ranges, and none is kept of its ACK here. **Proven** for the 64 |
| Many PATH_CHALLENGEs in a packet | Only the first counts bytes to its address, so the answers stay under 3 times what came. [`take_size`](src/packet.rt) gives them once |

**It differs from `kuic`,** and [a test for each](../../generated/kuic_connection/tests/endpoints/differences.rs) shows how:

- **A server compares an Initial's token before it decrypts it,** and before the packet's number is taken.
- **A datagram counts to its address after its packets were read,** and not before, so one that moves the path counts there.
- **A packet is noted for its ACK after its frames were read,** and not before. One of the handshake that the connection drops, as its source ID is wrong, isn't acknowledged.
- A frame that isn't allowed is reported by the type that came, also for one of a family, such as `0x1d`.
- **All bytes of a datagram count to its address,** including early-data packets and bytes that no one can read.
- **A client neither keeps nor answers a packet without keys** that comes from another address than its server's.
- A CE mark has a packet acknowledged at once only if that asks for an ACK, or two ends would answer each other's ACKs.
- The number of a server's first packet is taken like all others, so a copy of it isn't read again.
- The pinned `kuic` skips 0-RTT packets. This port also supports [early data](../kuic_conn/README.md#quic-early-data) when enabled. `qlog` stays in Rust.
