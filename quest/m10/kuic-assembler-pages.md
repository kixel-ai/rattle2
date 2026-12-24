# [M] Keep a stream's bytes that come early in pages

## Goal

`kuic_buffer`'s assembler keeps what comes out of order in pages of 1 KiB with a bit for each byte, as `kuic` does now. A frame then costs its own bytes, however many gaps a peer leaves and however far ahead it writes. The public contracts stay, and a reader that keeps up pays no more than today.

## Plan

- **Pin:** `moq` has these pages since [moq#13319](https://github.com/moq-dev/moq/pull/13319), and since [moq#13401](https://github.com/moq-dev/moq/pull/13401) it copies every frame out of its packet, as we do. Both came after our pin, so move that for `connection/assembler.rs` alone, to a commit that has both, and record `kuic`'s answers again.
- **Measure first** what one byte at the far end of a window of 4 MiB costs after 2,049 gaps: `pad` in [`assembler.rt`](/rattle/kuic_buffer/src/assembler.rt) adds a cell for each byte that is missing. Add that to the benchmark beside `many_gaps`.
- **In order:** bytes that continue what is there go into `Pieces` as today. A read goes on from the last piece into the pages.
- **Out of order:** a `BTreeMap` from page number to page, `[u8; 1024]` and `[u64; 16]`, which is allocated once a byte lands in it and freed once none of its bytes is left to read. Copy whole runs, set whole words of the bitmap, and find the next gap by `trailing_ones`.
- **Delete** `cells`, `spread`, `pad` and the switch at 2,048 pieces. The send buffer keeps `Pieces`.
- **Prove** what the README promises now (`stored`, `Reads`, and `buffered` as the exact count), and two bounds in place of the one on pieces: each page holds a byte that wasn't read, and all pages together cover at most the window and a page at each end.
- The first byte that came for an offset stays, as today, though `kuic` lets a later one overwrite it. Only a peer that breaks QUIC can tell.
- **Measure** `many_gaps`, `in_order_copy`, `in_order_chunks` and `out_of_order` against today's and `kuic`'s. A window by hand took 31 times fewer instructions than ours for `many_gaps[600]`, [without a proof](https://github.com/kixel-ai/rattle2/issues/177). `in_order_copy` mustn't get slower. Bring the README's tables and its list of differences up to date.

## Required

- [snek bench and parity](/quest/m7/snek-bench-parity.md) - moves this benchmark and the pins to `snek`

## Closes

- [Keep the stream assembler's window as bytes and bits, not one Option<u8> at a time](https://github.com/kixel-ai/rattle2/issues/177)

## Related

- [The connection](/quest/m10/kuic-connection.md) - reads its streams from this assembler, by contracts that stay

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
