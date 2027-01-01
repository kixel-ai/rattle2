# QUIC wire

<!-- proven: kuic_frame -->
| Claim | How we know |
|---|---|
| [QUIC's frames, packet headers and transport parameters](#quic-wire) are read without a panic, an overflow or a read out of bounds, whatever a peer sends, and always to an end | **Proven** by Rattle, about their MIR, given what a crypto provider promises |
| A frame that `kuic_frame` writes reads back | **Proven** for [ACK, STREAM, CRYPTO, both closes and all transport parameters](#quic-wire), and **tested** for the rest |
| They do the same as moq's own `kuic` | **Tested**, [in detail](#quic-wire) |
<!-- /proven -->

Five crates on top of [`kuic_base`](../kuic_base/README.md#quic-base) read and write all that `kuic` puts in a datagram, but for the encryption, at [`08e77e1`](https://github.com/moq-dev/moq/tree/08e77e1a5f8dee13f6a28269257566b5fcecfb88/rs/kuic): [`kuic_fields`](../kuic_fields), [`kuic_ack`](../kuic_ack), [`kuic_frame`](../kuic_frame), [`kuic_packet`](../kuic_packet) and [`kuic_params`](../kuic_params). They port `frame.rs`, `packet.rs`, `transport_parameters.rs` and `transport_error.rs`. [`kuic_wire`](.) is the program that runs them, since Rattle only gives a program a verdict.

| | |
|---|---|
| **No panic, overflow or read out of bounds,** whatever a peer sends (`#![never_panics]`) | **Proven** |
| **The parsers and writers always end** (`#[total]`), and each frame takes at least a byte. The program and its scripts aren't total | **Proven** |
| **What was checked once is never checked again:** to iterate over an ACK's ranges and times can't fail, by an [invariant](../kuic_ack/src/blocks.rt) of its type | **Proven** |
| **ACK, STREAM, CRYPTO, MAX_DATA, MAX_STREAM_DATA and both kinds of CONNECTION_CLOSE are read as their bytes say** ([`Reads`](../kuic_frame/specs), [`Frames::next`](../kuic_frame/src/frame.rt)), and those are the bytes that are written ([`Written`](../kuic_frame/lemmas/Written.antt)). A close whose reason is too long is cut to the space that there is | **Proven**, for ACKs without times |
| **Transport parameters read back as they were written,** in any order and with any reserved one among them, if they are legal, and are refused if they aren't ([`read`](../kuic_params/src/params.rt)). Each getter and setter is for its own parameter | **Proven** |
| A header's parts are within its packet, and a header is [the bytes that its spec has](../kuic_packet/specs). A packet number that is close enough to the expected one is found again | **Proven** |
| A header, and any other frame that has a writer, reads back as it was written. PING, HANDSHAKE_DONE, IMMEDIATE_ACK, PATH_CHALLENGE, PATH_RESPONSE, MAX_STREAMS and the three that say a limit blocks data or streams have none, as `kuic` writes them in its connection. Which error a peer's mistake gives, and how it is shown | **Tested** |
| What a key does. [`HeaderKey` and `PacketKey`](../kuic_packet/src/crypto.rt) say what we ask of one, such as that it keeps a packet's length | Trusted. The tests' keys only mix bytes |
| No key encrypts two packets with one nonce | **Proven**, in [`kuic_seal`](../kuic_seal/README.md#the-key-that-seals), but for what a key does |
| The Rust that we translate it to answers as Rattle's interpreter and as `kuic`'s own files | **Tested** on [its recorded inputs](mir/cases.txt) in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7), on [some of them](../../docs/testing.md#which-cases-miri-runs) in Miri, and by `just parity kuic_wire` on 2 million random inputs of each kind |

**It differs from `kuic` in shape, not in its answers:**

- It parses `&[u8]`, and a frame borrows its bytes. A header says where a packet's parts are, and whoever owns the datagram splits it.
- A close's reason stays bytes, where `kuic` replaces what isn't UTF-8.
- Transport parameters have a [getter and a setter](../kuic_params/src/access.rt) each instead of a field. Inside is a table of 26 slots, so one proof covers reading and writing them all. That takes about 1.8 KB, a few times what `kuic`'s struct does, so it isn't `Copy`.
- `ResetToken` has no `==`. Comparing two in constant time is the crypto provider's job, as Rattle proves nothing about time.
- Two of `kuic`'s own parameters, `0x4ac07` and `0x4ac26`, have numbers that RFC 9000 reserves for ones of no meaning. `kuic` can pick them as its random one, though it practically never does, and then it can't read its own parameters. [`Reserved::new`](../kuic_params/src/params.rt) can't.

Making an endpoint's own parameters from its settings isn't ported, nor are `kuic`'s `Debug`, type (`Frame::ty`) and `SIZE_BOUND`s of a frame, and `Display` of a close. We haven't compared speeds.
