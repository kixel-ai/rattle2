# Other languages

<!-- proven -->
| Claim | How we know |
|---|---|
| [TypeScript and Python](#other-languages) get the same as Rust does from the codecs, the frame cache, the auth decisions and the media parsers | **Tested**, [in detail](#other-languages) |
<!-- /proven -->

[`rattle2-moq`](../ffi/src/lib.rs) only re-exports what these crates have, and [rust2](https://github.com/kixel-ai/rust2) writes the TypeScript and the Python. C, C++ and Go get [the same crates from `snek ffi`](snek-ffi.md#a-library-of-several-crates), without that Rust:

- [moq-lite's messages](../rattle/moq_wire/src/messages.rt) of `moq_wire`, as plain values. The tests of each language send `GROUP`, `PROBE`, `AUTH_ERROR` and datagrams, and none of the others yet
- the frame [cache](../rattle/slab/README.md#slabs) of `slab`
- `auth`: [what `moq_auth` decides](../rattle/moq_auth/src/decide.rt) of scopes, claims, grants and leases, from texts, numbers and lists. Signatures, JSON, HTTP and clocks stay in the language that calls it
- `mux`: [`moq_mux_core`'s parsers](../rattle/moq_mux_core/src/whole.rt) for units, fragments and timestamps. A parser gives offsets into the buffer that it got, so no payload is copied out

```ts
const answer = read("Lite07", "Datagram", bytes); // rattle2-moq in a browser or Node, over a .wasm
if (answer.ok && answer.value.message.tag === "Datagram") {
	const { subscribe, timestamp, payload } = answer.value.message._0;
}
```

```python
rattle2_moq.write(Version.LITE07, Message.Group(Group(subscribe=3, key=70_000, frame_start=0)))
```

| Claim | How we know |
|---|---|
| None of it panics, overflows or reads out of bounds, and all of it ends | **Proven** by Rattle, about the MIR of the four crates alone. On wasm32, [that isn't a whole proof](../README.md#what-is-proven-and-what-is-only-tested) |
| These messages are those that `moq_lite` reads and writes | **Tested**, against [Rattle's interpreter](../generated/moq_wire/tests/interpreter.rs) and [moq's own answers](../generated/moq_wire/tests/moq.rs). No contract says so |
| [What a token grants](../rattle/moq_auth/README.md#authorization), and [where samples are](../rattle/moq_mux_core/README.md#media-parsers), are as those sections say | **Proven** by Rattle for `Claims::authorize`, `Scope::allows`, `Scope::authorize`, `fragment_frames` and the lists of units themselves, about their MIR |
| TypeScript in Node and in headless Chromium, and Python, give what Rust does | **Tested** by [`ffi/test.sh`](../ffi/test.sh), on the same 46,624 reads, 640 writes, 4,000 calls to a cache that is mostly full, and 63,500 calls of 68 functions of `auth` and `mux`: the inputs recorded from moq and random ones |
| C, C++ and Go do | **Tested**, [in detail](snek-ffi.md#a-library-of-several-crates), against Rattle's interpreter |
| Other browsers do | Not tested |

That test found a difference that no test of Rust alone had: a declared length above 2^32 is cut off where a pointer has 32 bits, so TypeScript reported another one than Python. `ReadError` no longer has it.

**What it costs.** `just ffi-measure` counts all of this, with fat LTO:

| Bytes of .wasm | `opt-level = 3` | Gzipped | `"z"` | Gzipped |
|---|---|---|---|---|
| All | 643,185 | 208,065 | 454,671 | 164,089 |
| Messages alone | 392,773 | 126,043 | 272,953 | 98,775 |
| Cache alone | 101,167 | 37,828 | 91,895 | 36,460 |
| `auth` alone | 211,853 | 77,914 | 177,353 | 69,139 |
| `mux` alone | 136,506 | 51,906 | 119,017 | 48,119 |
| None: rust2's own code and `std` | 53,707 | 21,040 | 50,868 | 20,386 |

It is built with `simd128`, so it needs Chrome 91, Firefox 89 or Safari 16.4. Each browser that has WebCodecs' `VideoDecoder` has it. To find a unit then takes 164 ns from Node. It took 301 ns with a loop over bytes, and 593 ns by [the search for start codes](../rattle/rbsp/README.md#whole-streams) without the registers.

`read` and `write` take any message, so a page that reads one kind has the code of all. Before, `moq_wire` had only the four kinds that the tests send, and took 98,785 bytes at `opt-level = 3`, 36,588 gzipped.

| With a payload of 1,200 bytes | Calls into the .wasm | Bytes in | Bytes out | Copies of the payload by Rust | Rust | Node | Python |
|---|---|---|---|---|---|---|---|
| Read a `GROUP` | 1 | 18 | 32 | | 9 ns | 0.1 µs | 0.3 µs |
| Write one | 2 | 28 | 18 | | 34 ns | 0.3 µs | 0.3 µs |
| Read a datagram | 2 | 1,217 | 1,233 | 1 | 24 ns | 1.0 µs | 0.5 µs |
| Write one | 2 | 1,245 | 12 | 2 | 56 ns | 0.4 µs | 0.5 µs |
| Put a frame in the cache | 1 | 1,216 | 4 | 1 | 27 ns | 0.1 µs | 0.2 µs |
| Get one | 2 | 16 | 20 | 1 | 3 ns | 0.4 µs | 0.2 µs |
| Find the sample of a fragment | 2 | 1,325 | 38 | 0 | 93 ns | 0.5 µs | 0.5 µs |
| Find an Annex B unit | 2 | 1,216 | 17 | 0 | 28 ns | 0.2 µs | 0.3 µs |
| Rescale a timestamp | 2 | 32 | 42 | | 9 ns | 0.2 µs | 0.2 µs |
| Authorize a path | 5 | 80 | 28 | | 198 ns | 1.2 µs | 0.8 µs |

- **The second call frees** the buffer that Rust returned.
- **Python copies no payload itself**: Rust reads its `bytes` in place, and it gets a `memoryview` of Rust's buffer. `bytes(view)` is one more copy. JavaScript always copies in, and out only for a record or a `slice()`.
- **Rust's copies** were counted in Python's library, and the .wasm has the same Rust. To write a datagram takes two, as rust2 first makes a `Message` that Rust owns. To get a frame takes one that Rust alone doesn't need, as rust2 returns no borrow.
- **The times are rough**, from a shared host, where they varied by up to three times.

**What still stands in the way:**

- A `GroupId`, a `TrackId` and a `Frame` have padding, so rust2 makes each a handle on the heap and not a value.
- The rust2 that we pin returns the `&mut [u8]` of `StreamSlab::tail` as a copy, so what other languages write to it is lost. Newer ones lend it, but only to read. That's why `StreamSlab` isn't exported. [`snek ffi`'s Python](snek-ffi.md#python) can write to it.
- `messages.rt` has its own type for most messages, such as `Datagram` and `Subscribe`. Those of `moq_lite` borrow or keep an invariant, and rust2 has no records that do.

## Beside moq's own TypeScript

`just ffi-js` gives the same calls to [`moq/js`](https://github.com/moq-dev/moq/tree/e54eebe875009541acfb8c8ca45a0dfe40c4c987/js), at the commit that `moq_auth` ports: about 11,400 to the 19 of our `auth` functions that it has too, and about 1,200 to two of `mux`. It needs the network, so `just ci` doesn't run it. This is **tested** only. The errors there are texts without codes, so we compare whether it refuses, not why. It has no parser for Annex B or AV1 units to compare with.

[A rule](../parity/js/compare.ts) explains each difference, and anything else fails. We copy none of them:

| | `moq/js` | Calls |
|---|---|---|
| `GrantSchema` | Doesn't look at the clock, so it takes an expired grant | 92 |
| `GrantSchema`, `ScopeSchema`, `Claims` | Count a list of over 1,024 prefixes as it is written. Ours counts a token's and a scope's in `Fields.read`, and a grant's without what it says twice | 3 |
| `Scope.allows`, `ScopeSchema`, `GrantSchema`, `writtenAccess` | Read the pattern `foo/**` as `foo`, as a parsed key's scope has it. Ours take prefixes alone, as Rust does, and `Fields.read` or `read_pattern` gives those of a document. Unread, a pattern is refused, and `allows` nothing | 15 |
| `Timestamp.as` | Refuses a time or a timescale past 2^53 | 242 |
| | Gives fractions of a tick, where ours is the nearest tick | the rest |
| `decodeDataSegment` | Refuses a time past 2^53 | 38 |
| | Refuses a `trun` that has the first sample's flags only ahead of its table | 44 |
| | Refuses up to 7 bytes behind the last box | 13 |
| | Refuses samples that don't follow each other from the start of the `mdat` | 13 |
| | Gives an empty list for a fragment without samples, where ours is an error | 17 |
| | Says 0 where a sample ahead of another has no duration, where ours is an error | 12 |
| | Takes a fragment without a `tfdt` as one at 0, or one without a `tfhd` | 6 and 1 |
| | Gives a negative time | 2 |
| | Rounds to microseconds, where ours keeps the track's timescale | the rest |
