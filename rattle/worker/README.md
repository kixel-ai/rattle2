# Workers

<!-- proven -->
| Claim | How we know |
|---|---|
| [`worker`](#workers), a relay's state with an engine for each thread and no lock, never panics, loses no reference to its bytes, and counts each group that a reader misses | **Proven** by Rattle, about its MIR, [in detail](#workers) |
| [`rattle-worker`](../../worker), the queues between those engines, has no data race, and every reader gets the newest group | **Tested**, [in detail](#workers) |
<!-- /proven -->

[`rattle/worker`](.) asks whether moq needs state that its threads share. Each worker thread owns an [`Engine`](src/engine.rt), native Rattle behind `&mut self`: the newest groups of each track in a [slab](../slab/README.md#slabs), and who reads them. [`rattle-worker`](../../worker) joins them with two bounded queues between any two workers, in Rust. They carry publishes, subscribes, evictions and hand-overs of a track to another worker. No engine has a lock or an atomic.

Another worker is a reader whose transport is a queue. If that queue is full, nothing waits and nothing is stored for it: its place in the track stays where it is, until newer groups overwrite the ones it still needs. So the oldest groups are dropped first, and counted.

**Quiet tracks can't keep the slabs.** A slab is only used again once all of its groups are gone, so a few bytes that stay could keep 256 KiB. If no slab is free, [the table](src/shelf.rt) moves groups to the heap until an eighth of the slabs is, the smallest first, as [`moq_track`](../moq_track/README.md#tracks) does. A group moves once at most, also while many readers send it. If all groups have more than half of the bytes that the slabs may take, none moves, and new ones are lost.

| Claim | How we know |
|---|---|
| No panic, no overflow and no index out of bounds in the engine, and each function ends | **Proven** by Rattle, about its MIR, for a 32-bit and a 64-bit `usize` |
| The engine's [table](src/shelf.rt) has every `SliceRef` that is out, each once, so none leaks or goes back twice | **Proven** ([`AllOut`](specs/Lib.antt)) |
| While all groups, each counted once and with those that readers still send, have at most **half** of the bytes that the slabs may take, a group that fits in a slab is only lost for a lack of memory. That holds for any sizes, in any order | **Proven** for each call of the table (`full`, on [`put`](src/shelf.rt)). Above half it isn't true: 256 groups of just over half a slab take all 256 slabs |
| The groups on the heap have at most half of the bytes that the slabs may take, so both together at most 1.5 times | **Proven** (`few`), without what the allocator adds |
| A new track gets all of its groups after [400 quiet ones](../../worker/tests/quiet.rs) | **Tested** with the sizes of [the report](https://github.com/kixel-ai/rattle2/issues/117), and lost each one before |
| The table gives a reader the bytes that were put there under that number, whatever else changed | **Proven** for each call of the table. That the engine asks for the right cell is **tested** |
| Each group from where a reader [starts](src/cursor.rt) to where it is counts as taken or as lost | **Proven**, as an invariant of the type. That a taken one was sent is **tested** |
| No path through the engine drops a reader that it took out of a list, or a track that another worker has to hear of | **Proven** by [linear types](src/owed.rt): a path that forgets one doesn't compile. That it goes to the right list is **tested** |
| The table does what [a plain list](src/quiet.rt) does, with few and small slabs | **Tested** on 206 inputs, in Rattle's interpreter and in the translation |
| After any hand-overs, evictions and full queues, every reader gets the newest group | **Tested** on 206 inputs, in Rattle's interpreter and in the translation, and on 500,000 random ones without proofs. This is not proven |
| The queues, the sleep and the wake | **Tested**, and the queue has `unsafe`: by [threads](../../worker/tests/threads.rs) in ThreadSanitizer and AddressSanitizer, and by one queue between two threads in Miri. ThreadSanitizer sees a race if either `Release` in the queue is `Relaxed` |

## Against moq

`just rs-bench worker` publishes `chat` messages of 300 bytes, a group each, to readers of one track. The benchmarks have four designs, of which it compares the first two:

- **engines**, one per worker, as above.
- **moq**, moq-net's `track::Producer` and `Subscriber` [at `34c9411`](https://github.com/moq-dev/moq/tree/34c9411dce8ed3830d034a0c8575f1771139c344), which all threads share.
- **ring**, the least that a shared lock-free ring could cost if each reader takes a `Bytes`, as moq's do.
- **lent**, the same if a reader only borrows. Neither ring evicts, expires, subscribes or hands over, so a real one costs more.

| Instructions for each message and reader | 1 worker | 4 | 16 |
|---|---|---|---|
| engines, 512 readers in all | 348 | 356 | 417 |
| moq | 15,698 | 15,698 | 15,699 |
| ring | 82 | 83 | 84 |
| lent | 44 | 44 | 45 |
| engines, 64 readers in all | 353 | 415 | 911 |
| moq | 16,041 | 16,043 | 16,052 |
| ring | 91 | 93 | 102 |
| lent | 50 | 52 | 61 |

`swole sim` counts these on one thread, all workers in turn, so moq's locks are never contended here. It now fetches [a later moq](../../snek.toml), and counted 0.6% less for that one with the probes that the harness of `moq_track` patched into it then. The other three stay the same.

| Time for a message to 2,048 readers | 1 worker | 4 | 16, on 8 cores |
|---|---|---|---|
| engines | 31 µs (31 to 31) | 8.6 µs (8.4 to 58) | 17 µs (16 to 63) |
| moq | 5.5 ms (4.3 to 7.3) | 7.1 ms (6.5 to 9.6) | 7.5 ms (7.3 to 7.7) |
| ring | 20 µs (20 to 21) | 36 µs (29 to 36) | 36 µs (32 to 41) |
| lent | 2.7 µs (2.7 to 2.8) | 1.1 µs (1.0 to 1.1) | 13 µs (8.9 to 66) |

This is throughput, with up to 16 messages on their way. It is the median and range of five runs of `swole bench`, which used the 8 fast cores of a Core Ultra 7 270K Plus. Others used the machine too, with a load of 7 to 27, which is where the slowest runs come from.

| Wait of a reader at 50 messages a second, 2,048 readers | 1 worker | 4 | 16 |
|---|---|---|---|
| engines, median / 99% / worst | 0.05 / 0.25 / 0.38 ms | 0.03 / 0.25 / 0.29 ms | 0.04 / 0.30 / 0.42 ms |
| moq | 2.7 / 5.4 / 9.4 ms | 2.6 / 5.6 / 10 ms | 3.0 / 6.5 / 12 ms |
| ring | 0.03 / 0.24 / 0.31 ms | 0.09 / 0.41 / 0.48 ms | 0.10 / 0.40 / 0.44 ms |
| lent | 0.02 / 0.04 / 0.05 ms | 0.07 / 0.21 / 0.25 ms | 0.10 / 0.23 / 0.26 ms |

Each is the median of five runs of 50 messages, on all 24 cores. They vary with what else the machine does: in an earlier five runs the medians of the engines were 0.2 ms, and the worst of moq 59 ms. The engines and rings differ by less than that.

| Heap with 2,048 readers | 1 worker | 4 | 16 |
|---|---|---|---|
| engines | 0.34 MB | 0.59 MB | 2.3 MB |
| moq | 19 MB | 19 MB | 19 MB |

**What another worker costs.** For each message that crosses, two copies: into the queue, and out of it into the other worker's slab. After that its readers share one. With the reader there, that is:

| Bytes in a message | 64 | 300 | 1,200 | 16,000 |
|---|---|---|---|---|
| Instructions, where a byte copied counts as one | 1,221 | 1,327 | 1,502 | 33,319 |

So 300 bytes cost about 1,000 instructions for each worker, and each of its readers 350. Memory grows with the workers too: each keeps its own copy of a track's newest groups, and 16 workers have 240 queues.

**Is a shared ring needed?** Not for this workload.

- **The engines beat moq's model at every count of workers,** by 18 to 45 times in instructions and more in time. **Most of that isn't the sharding.** One worker shares nothing, and the gap is there already: moq's readers have ranges, expiry, statistics and groups that still grow, and an engine has none of these. Sharding costs instructions, 2% to 20% at 512 readers. What it gives is that time falls with more workers, by 3.6 times on 4, where moq's rises.
- **A ring could be faster still,** but only if readers borrow from it. If each takes a `Bytes`, all threads write to the same count, and 4 workers are slower than one. A ring that lends has to know when the last reader is done, which `lent` leaves out, and which is the hard part to prove.
- **It has little left to win.** Taking a whole relay, moq's [ring spike](https://github.com/moq-dev/moq/pull/13201) counts 110,000 to 125,000 instructions for each frame, on Arm. An engine's 350 are 0.3% of that. [In a real relay](../fanout/README.md#in-a-relay), engines and rings are within 5% of each other.
- **A ring would pay** for groups of many kilobytes on many workers, which it doesn't copy, or for tracks with only a few readers on each worker, as with 64 readers on 16.

**Limits.** This is a model, without sockets, QUIC or tokio, and with one track. A group is one frame, and there is no expiry, no priority and no group that still grows. If a track moves twice within a few messages, a reader can lose groups, which it counts. An engine that takes on the rest of moq's features will cost more than 350 instructions.
