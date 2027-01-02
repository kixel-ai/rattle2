# Slabs

<!-- proven -->
| Claim | How we know |
|---|---|
| [`slab`](#slabs), a store for moq's frames, never uses memory again that someone still reads, and never changes what they read | **Proven** by Rattle, about its MIR, [in detail](#slabs) |
<!-- /proven -->

[`rattle/slab`](.) stores moq's frames in native Rattle, for one owner. [`store.rt`](https://github.com/moq-dev/moq/blob/9dd3241656edb30e1981e8c5eaa56519959e6092/rattle/slab_store/src/store.rt), in a crate of its own that other crates use without the cache, has slabs of one size, unless `set_size` changes it for new ones, whose published front never changes while someone reads it, and whose rest a writer or a socket fills. A `SliceRef` is 12 bytes: which slab, where, and how many. There is no lock and no atomic, and one `unsafe` block, which takes zeroed memory from the allocator and is [proven by hand](https://github.com/moq-dev/moq/blob/9dd3241656edb30e1981e8c5eaa56519959e6092/rattle/slab_store/proofs/Zeroed.antt). [`cache.rt`](src/cache.rt) keeps groups of frames in it, and evicts them by the policy of moq's [`model/cache`](https://github.com/moq-dev/moq/blob/1331ffec0200ceedb86f5d3b18cac7afc527f69e/rs/moq-net/src/model/cache.rs). It has a target for the number of slabs too. A write that would go beyond it first evicts the groups of the slabs that weren't used for the longest, also below the capacity, and goes beyond only if what eviction spares is in every slab. `trim` and `resize` give the memory of unread slabs back.

```rust
let mut store = StreamSlab::new(64 * 1024, 16);
let mut frame = store.append(b"hello")?;
let reader = store.slice(&frame, 0, 5)?; // no copy
store.extend(&mut frame, b" world");     // right behind it, while `reader` still reads
assert_eq!(store.get(&reader), Some(&b"hello"[..]));
```

| Claim | How we know |
|---|---|
| **No slab is used again while someone reads it.** Its count is exactly the `SliceRef`s that are out, plus those that were lost, which only keep it | **Proven** ([`Accounts`](https://github.com/moq-dev/moq/blob/9dd3241656edb30e1981e8c5eaa56519959e6092/rattle/slab_store/specs/Lib.antt)) |
| **Published bytes don't change.** Whatever one call writes, evicts or gives back, every other `SliceRef` has the same bytes as before | **Proven** (`Unmoved`) |
| Each write adds the bytes it was given, and a read returns them | **Proven** for the store, and for a write to a frame |
| The cache loses no `SliceRef`, so a slab that none of its groups is in can be used again | **Proven** (`AllOut`) |
| Eviction and shrinking spare each track's newest group and those with a pin, expiry spares the newest ones, and the sums of what the groups cost are exact | **Proven** (`Spares`, `SparesEdges` and `Tallied`) |
| The store never aborts for a lack of memory. A write then gets `None`, and `is_short` says that it was for that. What is out stays as it is | **Proven**, by [the list of what it may do](https://github.com/moq-dev/moq/blob/9dd3241656edb30e1981e8c5eaa56519959e6092/rattle/slab_store/specs/Allows.antt). [A test](../../slab/tests/refuse.rs) refuses it each of its first 100 allocations. The cache's own lists may still abort |
| A new slab is all zeros, so no reader or socket ever sees what its memory held before | **Proven**, [by hand](https://github.com/moq-dev/moq/blob/9dd3241656edb30e1981e8c5eaa56519959e6092/rattle/slab_store/proofs/Zeroed.antt), given that the allocator's zeroed memory is zeros. For Rust's allocator that is an assumption. That our translation asks for such memory is **tested**, [with an allocator whose other memory is dirty](../../generated/slab/tests/zeros.rs) |
| `append_whole` gets `None` only for more bytes than a slab has, if as many slabs as may be have readers, or for a lack of memory. The count of those slabs is exact | **Proven** |
| No panic, no overflow and no index out of bounds, and each function ends | **Proven**, for a 32-bit and a 64-bit `usize` |
| The translation does what Rattle's interpreter does | **Tested** on [its inputs](mir/cases.txt) in debug, release, AddressSanitizer, wasm32 and armv7, and [some of them](../../docs/testing.md#which-cases-miri-runs) in Miri. [Safe Rust that makes the same calls](../../generated/slab/tests/interpreter.rs) to the store gets the same |
| The cache evicts the same groups as moq's formulas | **Tested** against [a plain model](../../slab/tests/cache.rs) that adds up all groups each time. We wrote that model too, so moq's own cache is not compared |
| [`rattle-slab`](../../slab), the same in safe Rust, copies to `Bytes` for who needs an owner | **Tested**. It forbids `unsafe` |

**What isn't here.** The rest of moq's cache works on the state of tracks and groups, so [the track engine](../moq_track/README.md#tracks) has it: budgets for each session, floors and holds, encoders, and dropping the front of a group that still grows. A pin ends when its group expires or its track closes, as in moq, so it is no way to keep bytes for the kernel: that needs a `SliceRef` of the store, which the cache doesn't lend yet. And moq has no slabs to run out of, so which groups go for one is our choice, and only [tested](../../slab/tests/cache.rs).

`just rs-bench slab` compares the store with moq's two ways to share a growing frame: [`segment.rs`](../../slab/benches/moq/segment.rs), which has `unsafe`, and [`safe.rs`](../../slab/benches/moq/safe.rs), which copies for each reader. Both are moq's code, only formatted. moq also takes a lock around each call, which isn't counted. On a shared Xeon 6973P-C, in 64 KiB slabs, the median of three runs, without LTO:

| 50 chunks of 1,200 bytes | moq, `unsafe` | moq, safe | `StreamSlab` |
|---|---|---|---|
| 1 reader | 4.4 µs, 26k instructions | 2.6 µs, 41k | **1.8 µs**, 16k |
| 8 readers | 12 µs, 66k | 13 µs, 246k | **3.1 µs**, 49k |
| 64 readers | 69 µs, 391k | 173 µs, 1,908k | **15 µs**, 315k |

| 32 whole frames | moq, a copy each | `StreamSlab` |
|---|---|---|
| of 160 bytes | 0.73 µs, 12.5k instructions | **0.40 µs**, 5.5k |
| of 1,200 bytes | 1.7 µs, 18.8k instructions | **1.3 µs**, 9.3k |

| Writing 64 KB to a full cache of 16 MiB | with room in its slabs | with too few slabs |
|---|---|---|
| in frames of 160 bytes | 13 µs | 35 µs |
| in frames of 1,200 bytes | 6.4 µs | 11 µs |

- **Memory.** Each writes the 60 KB of a frame once. `safe.rs` writes them again for each reader, 3.9 MB for 64. `segment.rs` allocates 53 times for a frame, and moq's small frames once each. The slabs never do once they are warm. For 64 readers they also do 0.7 times as many loads as `segment.rs`, and 0.3 times as many stores.
- **Instructions.** What runs for each reader is `slice`, `get` and `release`. They are `#[inline]`, which took two fifths off at 64 readers.
- **Time.** At 64 readers the slabs run 0.8 times as many instructions as `segment.rs` in a quarter of the time. We think that is the locked add with which a `Bytes` counts its readers, where a `SliceRef` has a plain one, but this machine has no performance counters to show it.
- **A full cache.** When its slabs run out it looks at all groups, and then frees a sixteenth of the slabs at once, so that few writes have to. Give it more slabs than `capacity` needs, and it never does.
