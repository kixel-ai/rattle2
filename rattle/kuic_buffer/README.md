# QUIC buffers

<!-- proven -->
| Claim | How we know |
|---|---|
| [`kuic_buffer`](#quic-buffers), what QUIC keeps of a stream on each side, gives back each byte that came, once and in order, and buffers no more than its window | **Proven** by Rattle, about its MIR, [in detail](#quic-buffers) |
| `kuic_buffer` answers as moq's own `kuic` does | **Tested**, [in detail](#quic-buffers) |
<!-- /proven -->

[`rattle/kuic_buffer`](.) is what `kuic` keeps of each stream, for one owner, on [`rattle/slab`](../slab/README.md#slabs). [`assembler.rt`](src/assembler.rt) puts what a peer sends back in order, and [`send_buffer.rt`](src/send_buffer.rt) keeps what the peer doesn't have yet and says what to send next. Neither does IO.

| | |
|---|---|
| **No panic, overflow or read out of bounds,** whatever a peer sends, and every method always ends (`#![never_panics]`, `#[total]`), for a 32-bit and a 64-bit `usize` | **Proven** |
| **`insert` adds exactly the bytes that are new** and in the window, and changes no other. What comes twice counts once. If it is beyond the window, nothing changes | **Proven**, for each offset ([`stored`](specs/State.antt)) |
| **`read` gives the next bytes in order,** moves by as many, and stops only at a gap, the end of a piece or page, or `max`. `read_into` does the same into a reader's own buffer, leaves what is after them as it was, and stops only at a gap or once that is full | **Proven** (`Reads`) |
| **`buffered` is exactly how many bytes came** and weren't read, each once, and at most the window | **Proven** (`counted`) |
| **The send buffer has every byte from `acked` to `offset`,** with no gap, and `ack` frees only what it covers | **Proven** (`Tiles`) |
| **A range is sent again only if it was lost** and the peer lacks it, what is lost stays until it is sent, and a frame's bytes, offset and length fit in the space that its caller gives, if that is 16 bytes at least. The caller leaves room for the type and the stream's ID | **Proven** |
| **What comes after a gap is in pages of 1 KiB,** each of which has a byte that wasn't read, and which together cover at most the window and the rest of a page at each end. Both hold between any two calls | **Proven** ([`Used`](specs/State.antt), and `bounded` of [`Assembler`](src/assembler.rt)) |
| **A frame costs its own bytes** and a look-up for each page of them, whatever gaps a peer left and however far ahead it writes | **Measured** below. Rattle proves nothing about time |
| What an assembler keeps of a peer's bytes takes at most the window, an eighth of it for bits, and a few pages and slabs, not counting its list of pieces and its map of pages. A single byte after a gap takes a page of 1,160 bytes. A send buffer has no window, and keeps what its caller wrote, in slabs that are each as large as the stream so far, from 64 bytes to 4 KiB. Either keeps, once a stream was read or acknowledged to its end, one slab at most, and an assembler none after `clear`. A page is freed with its last byte, and a slab too, but for the one that the next bytes go to | **Tested** on [frames that a peer could pick](../../kuic_buffer/tests/buffers.rs) |
| The Rust that we translate it to answers as Rattle's interpreter and as `kuic`'s own files | **Tested** on [462 recorded inputs](moq.txt) in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7), on a sixteenth of the shorter ones in Miri, and by `just parity kuic_buffer` on 500,000 random inputs of each kind |
| [`rattle-kuic-buffer`](../../kuic_buffer), the same in safe Rust with `Range` and `Bytes` | **Tested** against [plain maps](../../kuic_buffer/tests/buffers.rs), also in Miri, with no leak. It forbids `unsafe` |

**It differs from `kuic` inside.**

- **Pages.** Both have pages of 1 KiB with a bit for each byte in a `BTreeMap`, and pieces for what comes in order. Ours also counts each page's bytes, so it knows when the last is gone. Bytes go behind the pieces only while there is no page.
- **What comes twice.** The first byte that came for an offset stays in ours, and a later one can replace it in `kuic`. That matters only for a peer that breaks QUIC.
- **Limits.** `Assembler::new` takes the window, and `insert` refuses what is beyond it. `kuic` relies on its caller for both. `ack` and `retransmit` also ignore what wasn't sent.
- **Copies.** Both copy each byte that came out of its datagram, and out of the buffer on a read. The send buffer copies what is written into slabs, where `kuic` keeps the writer's `Bytes`. `read` allocates for each piece or page, and `read_into` only now and then for its list of free slabs, which doubles and is kept.

## What the buffers cost

`just rs-bench kuic_buffer` counts instructions, and takes CPU time with `--wall`. Both run the translation beside `kuic`'s own [`assembler.rs`](https://github.com/moq-dev/moq/blob/8c6d16d6522c4128c6835174b9a6ac52c4a9b2f8/rs/kuic/src/connection/assembler.rs) and `send_buffer.rs`. All of this is measured, and none of it proven. "Before" is the port when it kept a cell of `Option<u8>` for each offset once there were 2,048 pieces. Instructions are `swole sim`'s. Times are on a shared Ryzen 9 9950X without LTO, the least of three runs, as some took twice as long.

| 64 frames of 1,200 bytes | `kuic` | Before | Now |
|---|---:|---:|---:|
| In order, each copied to the reader's buffer, window of 64 KiB, 4 MiB or 16 MiB | 56,866, 2.03 µs | 44,909 | **44,461, 1.74 µs** |
| In order, each taken as `Bytes`, 64 KiB or 4 MiB | 44,514, 1.59 µs | 68,194 | 68,386, 2.29 µs |
| The same, 16 MiB | 44,514, 1.58 µs | 71,650 | 71,842, 2.54 µs |
| The first is lost and comes last | 208,878, 5.52 µs | 111,904 | **160,334, 6.83 µs** |
| Shuffled | 209,979, 5.61 µs | 141,342 | **175,868, 7.70 µs** |
| Sent and acknowledged, a tenth of it lost, from writes of 16 KiB | 73,090, 3.08 µs | 197,550 | 197,475, 4.51 µs |
| The same, from writes of 200 bytes | 141,057, 9.85 µs | 235,727 | 235,656, 6.37 µs |

| A window of 4 MiB with gaps | `kuic` | Before | Now |
|---|---:|---:|---:|
| 4,200 frames of 1 byte, every other one first | 770,592, 26.1 µs | 1,107,128 | 856,347, 27.3 µs |
| Of 600 bytes | 8,655,842, 451 µs | 138,320,992 | **6,044,642, 522 µs** |
| 1 byte at the far end after 2,049 gaps, and a `truncate` | 1,000, 33 ns | 67,109,012 | 1,114, 31 ns |

- **A reader that keeps up** costs a fifth less than in `kuic`, whatever the window, if it calls `read_into`. `read` allocates for each packet, which takes 3 instructions more than before.
- **A gap that closes soon** costs up to 43% more instructions than before, as pages zero and count what pieces only list. A [whole stream](../kuic_streams/README.md#quic-streams) with 1 packet in 10 lost takes 15% more for each packet, and still 7% less than `kuic`'s.
- **What waits for an acknowledgement** fills several slabs, and all but one are freed and zeroed again each time. To keep more would cost memory on each idle stream.
