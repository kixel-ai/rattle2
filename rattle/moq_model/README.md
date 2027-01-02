# Groups and frames

<!-- proven -->
| Claim | How we know |
|---|---|
| [`moq_model`](#groups-and-frames), what `moq-net` decides about groups and frames, never panics or overflows, always ends, and stays within its byte budgets | **Proven** by Rattle, about its MIR, [in detail](#groups-and-frames) |
| `moq_model` answers as `moq-net` does | **Tested**, [in detail](#groups-and-frames) |
<!-- /proven -->

What `moq-net` decides about groups and frames, apart from its cache, at [`1331ffe`](https://github.com/moq-dev/moq/tree/1331ffec0200ceedb86f5d3b18cac7afc527f69e) (the same commit as [`moq_wire`](../moq_wire/README.md#wire-codecs)). [`moq_data`](../moq_data) has its tables, [`moq_record`](../moq_record) which groups a reader got, skipped or lost, and [`moq_pace`](../moq_pace) how fast a frame is read and when a group expires. All of it has one owner and no lock, clock or I/O. [`moq_model`](.) is what Rust can call. [`rattle-model`](../../model) wraps that in safe Rust, with [our DEFLATE codec](../flate/README.md#deflate), and with random hash keys for maps that a peer fills. The rest is only called by test scripts so far.

| Claim | How we know |
|---|---|
| Every function ends, and none panics, overflows, or reads out of bounds, whatever the calls and their order | **Proven** by Rattle, for `usize` of 32 and 64 bits |
| An account never holds more than its maximum. It takes a charge just when that fits | **Proven** ([`Account`](../moq_record/src/account.rt)) |
| The map and the list behind an ordered map agree: every key has its own node, and that node has the key | **Proven** ([`Ordered`](../moq_data/specs/Ordered.antt)). That the list goes from the newest entry to the oldest is only **tested** |
| A slot's key is never used again, and finds the value that was put there | **Proven** ([`Slots`](../moq_data/src/slots.rt)) |
| A group is handed out once, unless it was given back | **Proven** ([`Delivered`](../moq_record/src/delivered.rt)), over the proven [ranges](https://github.com/moq-dev/moq/tree/9dd3241656edb30e1981e8c5eaa56519959e6092/rattle/rangemap) |
| The segments of a frame that is read never have more bytes than it declared, only a frame of exactly that size is whole, and all of them together have room for at most twice the bytes that they hold | **Proven** of [`Output`](../moq_data/src/flate.rt), which [the codec](../flate/README.md#deflate) writes to |
| A reader ends once its record has more than 4,096 gaps that nothing accounts for. What only counts up to that is whether a record may have so many, so its caller has to ask | **Tested** |
| A peer can't pick keys that collide | **Trusted** to SipHash and the system's random numbers. Rattle's `HashMap` promises nothing of a hasher with keys, so a map hashes [a tag](../moq_data/src/seeds.rt) that SipHash made. That equal keys have equal tags is only **tested** |
| What it reports as skipped or lost, which reads it wakes, and every other answer is `moq-net`'s | **Tested** by `just parity moq_model`: 500,000 random scripts for each of eight parts, and 125,000 groups of frames that each side compressed, some of them broken, [but for one kind](../flate/README.md#where-it-differs-from-zlib-rs) |

What differs from `moq-net`:

- An account has a hard maximum. Once it is full, a new skip takes the room of the lowest older one. `moq-net` has no such maximum, so the scripts compare accounts with room, and check that a full one keeps what is new.
- Of tasks that a driver runs in one pass, `kio` picks the order. The scripts compare which ran.
- Ranges that go away and come back between two calls of `settle` are the same ones here. `moq-net` compares where they are in memory, so it retires what they left behind once more. The scripts give it the old ones.
- Some of `moq-net`'s accessors aren't here, as nothing calls them yet.

**The Rust is tested** on [its recorded scripts](mir/cases.txt), in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7). Rattle's interpreter runs all but three that would take it hours, whose names end in `_long`, and Miri [some](../../docs/testing.md#which-cases-miri-runs).
