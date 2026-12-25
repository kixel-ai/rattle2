# JSON tracks

<!-- proven -->
| Claim | How we know |
|---|---|
| A reader of a [JSON track](#json-tracks) has the writer's value after each frame, from any snapshot on, whatever it lost before | **Proven** by Rattle, about the MIR of [`moq_json`](.) and what it uses, [in detail](#json-tracks). So has a reader of [a stream or a window](#streams-and-windows) the writer's entries, in order. That JSON text says the same as what they take is only **tested** |
| `moq_json` sends and reads the same as `moq-json` | **Tested**, [in detail](#json-tracks), but for [two values](#what-differs-from-moq-json) and [a few frames of windows](#what-differs-for-windows) |
<!-- /proven -->

A JSON track of moq starts each group with a value, and then sends merge patches ([RFC 7396](https://www.rfc-editor.org/rfc/rfc7396)) that bring its readers to each next value. [`moq_json_doc`](../moq_json_doc) says which values there are, [`moq_json_patch`](../moq_json_patch) finds and applies patches, and [`moq_json`](.) is the encoder and the decoder of [`moq-json`](https://github.com/moq-dev/moq/tree/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-json)'s `snapshot`. [`rattle-json`](../../json) is a Rust crate around them, for text and the types of `serde`. [Its streams and windows](#streams-and-windows) are ported too. moq doesn't use it yet.

```rust
let (mut writer, mut reader) = (Encoder::new(Default::default()), Decoder::new(max_block));
if let Some(frame) = writer.update(&value)? {
    if frame.is_snapshot() { reader.snapshot(frame.text())? } else { reader.delta(frame.text())? }
    frame.commit(); // One that is dropped instead counts as lost, so a snapshot follows.
}
```

| Claim | How we know |
|---|---|
| No call panics, overflows or runs forever, whatever a peer sends | **Proven** by Rattle, about the MIR of the three crates |
| **A reader has the writer's value** after each frame, from any snapshot on, whatever it had before and whichever groups it lost | [**Proven**](lemmas/Converges.antt), of frames as [blocks](#a-value-is-one-block) |
| `merge(old, diff(old, new))` is `new`, unless `new` has a null that a patch can't say. Then the encoder sends `new` itself | **Proven**, [as defined here](../moq_json_patch/specs/Patch.antt) after the RFC |
| A reader whose limit holds each of the writer's values takes each frame. No value of a reader exceeds its limit | **Proven** |
| A value is taken exactly if its keys ascend with none twice, its text is UTF-8, its floats are finite, and at most 127 arrays and objects are inside each other. So is what a patch makes | **Proven** |
| A group has at most 256 frames, and at most 32 MiB of text or the limit that a caller sets, given how long the caller says that each text is | **Proven** |
| **Text**: that a block and its JSON are the same value, and that `serde` writes a type as `serde_json` does | **Tested** only, by [these](../../json/tests/serde.rs) and all below |
| It does the same as `moq-json`: a snapshot, a patch or nothing, with the same value and as many bytes, and refusals for the same reason | **Tested** by [`just parity moq_json`](../../parity/json/src), on a million random scripts of values, edits, lost frames and broken texts, but for [the differences below](#what-differs-from-moq-json) |
| Its patches merge as in the `json-patch` crate | **Tested** on the 400,000 patches in those |

**The Rust is tested** on [759 recorded scripts](moq.txt) with moq-json's answers, and on [1,181 inputs](cases.py) that Rattle's interpreter runs, in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7). Miri takes some of them.

**What `moq-json` promises of a value**, and we do too:

- **Integers** from -2^63 to 2^64 - 1 are exact. Any other becomes the nearest `f64`.
- **Floats** are exact. `1` and `1.0` are different values. `1e400` is refused, and `1e-400` is 0.0. NaN and the infinities are written as null.
- **A key** that an object repeats is refused at any depth, also if one of them is escaped.
- **Null** in an object, but not in an array, forces a snapshot once it is new, as a patch would delete the member. A patch of `null` makes the whole value null.
- **Order** of keys isn't kept, and equal values may have different texts.

## What differs from moq-json

- [A change between 0.0 and -0.0](https://github.com/moq-dev/moq/issues/13561) is sent.
- [A value whose type writes a key twice](https://github.com/moq-dev/moq/issues/13559) is refused by the writer, and not only by each reader.
- Our reader always has a limit, `max_block`, of the value as a block: at most 8 bytes for each of its text, and 8 more. `max_size` in `moq-json` is of the text. [A patch may have twice that](https://github.com/moq-dev/moq/issues/13560), as it can be larger than both values.
- `rattle-json` borrows what it reads, and an error doesn't name the field.

Rust and TypeScript already send different frames of some values, so one core for both can't agree with both. We do what the Rust does. `just json-js` compares them on 20,000 random scripts:

| | Rust | TypeScript |
|---|---|---|
| Integers beyond 2^53 | Exact in 64 bits | The nearest double |
| `1` and `1.0` | A change | The same |
| The text of 1.0, -0.0 and 10^20 | `1.0`, `-0.0` and `1e+20` | `1`, `0` and `100000000000000000000` |
| When a group is full | By Rust's text | By TypeScript's, so it can be a frame sooner or later |
| After a value that no group has room for | The group goes on | A new group, even if the value is the old one |

## A value is one block

A value is one slice of bytes: a header of 8 bytes, then text, a number, or what is inside, with the members of each object in the order of their keys. So equal values are equal bytes, a diff skips what is equal without looking inside, and neither side has a tree to allocate. Instructions, by `just rs-bench moq_json`, on the documents of moq-json's own benchmarks:

| | Send a change | Read it | Read it, with a limit in `moq-json` too | A new reader's snapshot |
|---|---|---|---|---|
| 1,024 integers, 1% new | 570K, **0.66x** of `moq-json`'s | 38K, 2.5x | 0.07x | 894K, 0.27x |
| 1,024 integers, all new | 1.1M, 0.40x | 1.0M, 0.57x | 0.43x | 894K, 0.27x |
| 1,000 objects, 1% new | 6.8M, **1.26x** | 583K, **10x** | 0.06x | 17.7M, 0.45x |
| 1,000 objects, all new | 11.7M, 0.62x | 4.7M, 0.80x | 0.30x | 17.7M, 0.45x |
| A vehicle's telemetry | 37K, 0.65x | 25K, 0.78x | 0.41x | 48K, 0.45x |
| 80 routes that stay, 4 counters new | 246K, 1.34x | 18K, 3.3x | 0.05x | 598K, 0.44x |

**What it costs**: our reader copies the whole value for each patch, where `moq-json` changes its tree in place. That is the 10x. But with a limit, `moq-json` writes the whole value again after each patch, to measure it. `moq-json`'s writer compares the text of the root's members, and never looks inside those that are the same. Ours makes a block of the whole value first, which is the 1.26x.

## Streams and windows

A stream is a log: one group, in which each frame is an entry. A window has the last entries of a log: each group starts with a header that says what the window is, and goes on with pushes at the end and pops from the front. [`moq_json_window`](../moq_json_window) is `moq-json`'s `stream` and `window`, and `rattle-json` has them as [`stream`](../../json/src/stream.rs) and [`window`](../../json/src/window.rs).

| Claim | How we know |
|---|---|
| No call panics, overflows or runs forever, whatever a peer sends | **Proven** by Rattle, about the MIR of the crate |
| **A window's reader has the writer's entries**, each once, in order and at its index, and never more than the window. That is so after each frame that it takes, from whichever group it joins, whichever groups or ends of groups it loses, and in whatever order groups come. An entry that it lost is one that it was told to skip | [**Proven**](../moq_json_window/lemmas/Converges.antt), of frames as [blocks](#a-value-is-one-block) |
| If each header has the whole window, the reader has exactly the window, with nothing skipped | **Proven** |
| A reader takes each frame that isn't older than what it has, if its limits hold it | **Proven** |
| **A stream's reader has each entry** of its group once, in order and at the number of its frame, and a frame that it refuses leaves a gap | [**Proven**](../moq_json_window/lemmas/Collected.antt), in the same way |
| Indexes are at most 2^53 - 1. A reader takes no block and no window above the limits that its caller sets. A writer's group has at most 1,024 frames and 32 MiB of text, given how long the caller says that each text is, and its window at most 1 GiB as blocks | **Proven** |
| **Text**: that a frame's JSON reads back as that frame | **Tested** only, by all below |
| It does the same as `moq-json`: the same frames with as many bytes, the same window, and the same changes and refusals for a reader | **Tested** by [`just parity moq_json_window`](../../parity/json/src/window.rs), on a million random scripts of edits, lost frames, lost groups, and 4 million frames of strangers, but for [what differs](#what-differs-for-windows) |

The Rust is tested as above, on [649 recorded scripts](../moq_json_window/moq.txt).

**What the theorem leaves out:** a path that changes a frame or loses one from the middle of a group, which a QUIC stream doesn't do but a hostile relay can, and a writer that starts its indexes anew under the same name. A reader isn't told that it is behind the writer.

### What differs for windows

- After a frame that it refuses, our reader refuses the rest of that group, as each frame goes by those before it. The next header puts it right. What it had stays as it was.
- Our reader always has two limits, of a frame as a block and of the window's length. The length counts what was skipped, so a header can't claim 2^53 entries.
- Our writer refuses a push once the window has 1 GiB of blocks.
- A stream's reader numbers its entries.
- [A value whose type writes a key twice](https://github.com/moq-dev/moq/issues/13559) is refused by the writer here too.

Rust and TypeScript read some headers and pops differently, and we do what the Rust does. `just json-js` finds the same frames and changes for all values and indexes that both languages have, and these differences:

| | Rust | TypeScript |
|---|---|---|
| `"start":null` in a header | As if it weren't there | Refused |
| A header as an array, `[offset, start, records]` | Taken | Refused |
| An index or a count as `1.0` or `-0.0` | Refused | Taken |
| When a group is full | At 32 MiB of text | At about half of that, as it counts what a compressed copy may take |

Both ignore other members of a header, and refuse an op that has any.

Instructions, by `just rs-bench moq_json`, for entries of four fields:

| Entries in the window | A push and a pop to send | A header to send | A new reader's header | 500 pushes and pops to read, after a header |
|---|---|---|---|---|
| 1 | 6.0K, 0.68x of `moq-json`'s | 2.1K, 0.93x | 8.2K, 0.91x | 3.2M, 0.78x |
| 100 | 5.5K, 0.61x | 128K, **1.10x** | 423K, 0.83x | 3.6M, 0.79x |
| 10,000 | 5.5K, 0.61x | 13.5M, **1.10x** | 42.2M, 0.81x | 45.5M, 0.81x |

So a push or a pop costs the same however long the window is, and only a header costs what the window is long.
