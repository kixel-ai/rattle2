# [M] Benchmark mir2wasmgc and mir2js across real web APIs

## Goal

Measure MoQ's receive and publish loops through real `ReadableStream`, `WritableStream` and WebCodecs objects with `mir2js` and with each way to give [`mir2wasmgc`](/README.md#straight-to-webassembly-gc) a payload, and turn the result into a go or no-go in the web-backend pick of [Wrap and verify MoQ's proven cores for the web](/quest/m14/mir2js-collections-and-moq.md). JavaScript may win once payloads cross the browser's own APIs, which the first spike didn't measure.

Not in scope: shipping either backend, its caller-facing API, a real WebTransport connection (which would time QUIC), and decoding or encoding video.

## Plan

**Variants**, each behind the same handwritten JavaScript loop, so that only the boundary differs:

- **(a) `mir2js`:** `Uint8Array` views, no copy.
- **(b) Hybrid copy:** `mir2wasmgc` as it is, where `Lender` copies all that a host lends.
- **(c) Payload stays in JavaScript:** lend only the header, and have the module give back the payload's offset and length for the host to `subarray`. This needs no change to the translator. Only where the module must hold a payload across calls, add an `externref` or an index into a table of the host's, whichever is faster. MIR has no type for either, so refuse any program that looks inside one.
- **(d) Payload in linear memory:** `EncodedVideoChunk.copyTo(view)` straight into it to publish, and `new EncodedVideoChunk({ data: view })` straight out of it to receive.

**What the web APIs allow**, checked 2026-12-25 in Node, Bun and headless Chromium:

- A BYOB read into linear memory throws a `TypeError`, as WebAssembly's buffer can't be transferred. So a stream's chunk takes one `set` to get there, and BYOB is only for (a) and (c), into a JavaScript buffer that is used again.
- `new EncodedVideoChunk({ data })` copies, unless `transfer` hands it the whole buffer, which Chromium does. Only (a) and (c) can, and only a buffer that nothing else still views. Time them with and without.
- `memory.grow` detaches every view, and a lent region is used again after `end`. So make each view after the last growth, and hold no region across an `await` unless it has an owner.

**Loops**, all to real API objects at both ends:

- **Receive:** a `ReadableStream` in chunks like WebTransport's, with headers and payloads that straddle them, then the header, then the payload to an `EncodedVideoChunk` or `EncodedAudioChunk`.
- **Publish:** a chunk's `copyTo`, then the header, then a `WritableStream`.
- **Control and datagrams:** small messages both ways, one at a time and several in a chunk.
- **Scan:** `moq_mux_core` looking for Annex B units in a frame. The module has to read every byte, so (c) can't help, and this bounds what keeping payloads in JavaScript is worth.

| Workload | Payload |
|---|---|
| Control messages and varints | 16 and 64 B |
| Audio frames | 200 B |
| QUIC datagrams | 1.2 kB |
| Video P-frames | 8 and 64 kB |
| Keyframes | 256 kB |

**Measurements**

- For each: throughput, median and p99 time of a call (in batches where the browser's clock is too coarse), bytes allocated and time in the garbage collector, and the time of the copies alone.
- Time the same loop with no codec as well, so the report says how much of a frame the backend is, and how much the browser.
- Chromium runs everything. Node and Bun have streams but no WebCodecs, so they run the loops without it, and the report says so.
- Extend `just gc-bench` and its [`browser.mjs`](/mir2wasmgc/tests/browser.mjs) instead of starting another harness. It stops if any two variants give different bytes.

**Prototype:** build (c) and (d) on `moq_wire`'s framing and `moq_mux_core`, enough to run the loops. `mir2wasmgc` hasn't been tried on `moq_mux_core`, so first compare it with what Rattle's interpreter recorded, as [`crates.rs`](/mir2wasmgc/tests/crates.rs) does for the others. If the translator refuses part of it, report that, and use the exports that it takes. Keep every variant's loop in the benchmark, so the numbers can be measured again, but keep only the winner's code and tests in `mir2wasmgc` itself.

**Report**

- Put the tables in the README's section on `mir2wasmgc`, and correct what it says of payloads that stay in JavaScript.
- Rewrite the `Maintainer:` item in the [web-backend quest](/quest/m14/mir2js-collections-and-moq.md)'s `## Waiting` with a go or no-go, and the numbers behind it. Recommend `mir2wasmgc` if its best variant is no slower than `mir2js` on the receive and publish loops, beyond the spread between runs. Where it is slower, say on which workloads and by how much of a whole frame's time, and weigh that against its size and its speed on the cores. The maintainer picks.
- Say that all of this is only tested and measured: Rattle proves the MIR, and nothing of either translator, the glue, the engine or the web APIs.

**Decisions**

- Decided 2026-12-25: ✅ benchmark on actual web APIs before picking the web backend (rejected: picking from the first spike, whose bytes came from plain arrays).

## Related

- [moq_wire: one read and write for all messages can't be tree-shaken](https://github.com/kixel-ai/rattle2/issues/173) - its size is measured on the picked backend, not here

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
