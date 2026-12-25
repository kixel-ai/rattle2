# Fanout

<!-- proven -->
| Claim | How we know |
|---|---|
| [`fanout`](#fanout), a log that many threads read without a lock, tells each reader exactly how many messages it missed, and never gives it one that isn't what the log has there | **Proven** by Rattle, about its MIR, [in detail](#fanout) |
| `fanout` loses no wake, and calls a message missed only if it was evicted | **Tested**, [in detail](#fanout) |
<!-- /proven -->

[`rattle/fanout`](.) is a log with one writer and any number of readers, for a track that many workers serve. It is what [moq's own experiment](https://github.com/moq-dev/moq/pull/13172) left out: it evicts, messages expire, and a track can move to another route while readers read on.

- **A slot is written once.** Each segment has 32, and until a close, only the writer's queue owns the messages. So eviction is one drop, and a reader that never comes back holds on to one segment and to no message.
- **Reading takes no lock**, nor does publishing inside a segment. The writer takes a short one every 32 messages, and so does a reader that joins, or that fell behind by whole segments.
- **A worker is woken once**, however many readers it has and messages it missed.
- **A switch** hands out a new route number. What the old route still sends is refused, and readers go on from its last message to the new one's first. The new one's groups may start over.
- **A close** leaves what is still kept to the readers, also once the publisher is gone. It is freed with the last reader and `Log`, and no longer expires before. A publisher that is dropped without one takes it along, and wakes nobody.
- **A message is whole.** A group of many frames is out of scope.

| Claim | How we know |
|---|---|
| **Exact lag.** Between two messages that a reader gets, each position was either missed or expired, and is counted as such, also over segments that are gone | **Proven** ([`counted`](src/reader.rt)) |
| **The right message.** What a reader gets is what this log has at that position, and isn't older than `max_age` | **Proven.** Each message has a proof of the log up to itself, from a [ghost history](../history) that only grows. A contract can't see through a `Weak`, so the reader compares the position and the log's address at run time |
| **Order.** Positions have no gaps, groups go up within a route, and neither the route nor the time goes back | **Proven** ([`Ordered`](specs/Log.antt)) |
| **Eviction.** Publishing removes what is too old, and then the oldest one if the log is full, and nothing else | **Proven** of what the [writer](src/writer.rt) keeps |
| **No deadlock and no panic**, but for a panic in the caller's `wake`. No position wraps around | **Proven** |
| A message counts as missed only if it was evicted, and a close evicts none | **Tested** against [a log that keeps everything](../../generated/fanout/tests/model.rs), on 400 random runs |
| No wake is lost | **Tested.** [`loom`](../../generated/fanout/tests/wakes.rs) tries every order with up to three preemptions, and each old value that an atomic may still show. It has the log's steps, and not its code, and finds all five planted bugs |
| [The translation](snek.toml) does what Rattle's interpreter does | **Tested** on 203 inputs, also [from safe Rust](../../generated/fanout/tests/interpreter.rs), in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7), and on those of up to 24 bytes in Miri |
| [Threads](../../generated/fanout/tests/threads.rs) that read, join and leave while another publishes | **Tested**, also in ThreadSanitizer, AddressSanitizer and Miri. ThreadSanitizer sees a translator with weaker atomics |

**No contract speaks of** skipping a slot that has yet to be filled, or of losing what is left at a close. That neither happens is **tested**, by [two threads](fanout_race/src/main.rt). That a reader looks again after a close is only tested by `loom`.

**Is it faster?** Than `moq-net`, by far. Than moq's ring, in what it does for each reader, though not in what a wake costs. `just rs-bench fanout` publishes a 64-byte message to 64 readers on some workers. These are instructions for each message, in Valgrind, with one thread playing all workers:

| Workers | [`moq-net`](https://github.com/moq-dev/moq/tree/b6c15ed3c4b1babf95f5a48d34f3e0635a934ff5/rs/moq-net) | [moq's ring](https://github.com/moq-dev/moq/blob/8796a78f1ad94fdacd1817bf2b73fed601f8d205/rs/moq-net/src/model/track/ring.rs) | `fanout` | `fanout`, one reader for each worker |
|---|---|---|---|---|
| 1 | 1,064,368 | 27,397 | 10,483 | 1,789 |
| 4 | 1,064,607 | 30,322 | 10,969 | 2,689 |
| 16 | 1,065,659 | 33,350 | 12,913 | 6,289 |

And with a thread for each worker, in bursts of 16, on the 8 fast cores of a Core Ultra 7 270K Plus: instructions in our code and in the kernel, and the time for each message over four runs, which the scheduler moves a lot from 4 workers on.

| Workers | `moq-net` | moq's ring | `fanout` | `fanout`, one reader for each worker |
|---|---|---|---|---|
| 1 | 884k + 5k, 82–84 µs | 5.9k + 1.5k, 1.0–1.1 µs | 7.7k + 1.3k, 0.9–1.0 µs | 1.8k + 6k, 0.4 µs |
| 4 | 883k + 17k, 84–101 µs | 7.1k + 7.6k, 1.4–2.2 µs | 7.9k + 4.3k, 1.1–1.6 µs | 2.2k + 16k, 1.7–4.4 µs |
| 16 | 913k + 275k, 103–112 µs | 33k + 221k, 9–28 µs | 14k + 199k, 8–17 µs | 6.7k + 212k, 8–24 µs |

- **With 16 workers that sleep, the kernel is what costs.** Each message wakes about 15 threads, in any of these designs. A worker that is busy, or that spins, isn't woken.
- **In a burst, moq's ring is as good.** It registers a waker for each reader and wait, which a burst spreads over 16 messages. Upgrading a `Weak` for each reader costs ours a compare-and-swap.
- **One reader for each worker is cheapest**, with its messages passed on inside the worker. [In a relay](#in-a-relay) that no longer shows.
- **This isn't a relay.** `moq-net`'s track also does what no ring here does, such as groups of many frames, priorities, ranges and fetches. What is left of the win in a relay is [below](#in-a-relay).

## In a relay

moq put its own ring in [a whole relay](https://github.com/moq-dev/moq/pull/13201), where 159k instructions for each frame became 110k at 4 workers, and 232k became 125k at 16. We put our designs behind [the same seam](https://github.com/moq-dev/moq/pull/13172), in which a viewer that has caught up takes the next group from a log, and not from the track. The benchmark is moq's `chat`: a group of one 300-byte frame every 100 ms.

`just relay-process` runs moq's own harness on a real `moq-relay`, with a thread for each worker, QUIC and the kernel. These are the instructions of the whole process for each frame that it delivers, by hardware counters, as the median and range of three runs of 5 seconds each:

| A real relay, 2,000 viewers | 1 worker | 4 |
|---|---|---|
| `moq-net` as it is | 146,896, 147k to 149k | 157,629, 155k to 161k |
| moq's ring | 105,202 (−28.4%), 105k to 106k | 107,141 (−32.0%), 106k to 108k |
| `fanout`, a reader for each viewer | 107,215 (−27.0%), 105k to 111k | 108,826 (−31.0%), 108k to 109k |
| `fanout`, one reader for each worker | 106,015 (−27.8%), 106k to 109k | 111,926 (−29.0%), 109k to 112k |
| an engine for each worker | 106,092 (−27.8%), 106k to 111k | 108,715 (−31.0%), 108k to 110k |

`just rs-bench worker fanout` counts in Valgrind only what moq's session code runs, with one thread playing all workers, which repeats to about 0.5%:

| 512 viewers in all | 1 worker | 4 | 16 |
|---|---|---|---|
| `moq-net` as it is | 116,486 | 124,426 | 125,992 |
| moq's ring | 46,626 (−60.0%) | 42,935 (−65.5%) | 42,066 (−66.6%) |
| `fanout`, a reader for each viewer | 47,000 (−59.7%) | 43,213 (−65.3%) | 42,432 (−66.3%) |
| `fanout`, one reader for each worker | 47,569 (−59.2%) | 43,626 (−64.9%) | 42,815 (−66.0%) |
| an engine for each worker | 47,844 (−58.9%) | 44,029 (−64.6%) | 43,347 (−65.6%) |

| 64 viewers in all | 1 worker | 4 | 16 |
|---|---|---|---|
| `moq-net` as it is | 108,371 | 115,849 | 115,071 |
| moq's ring | 47,211 (−56.4%) | 43,677 (−62.3%) | 42,924 (−62.7%) |
| `fanout`, a reader for each viewer | 47,860 (−55.8%) | 44,360 (−61.7%) | 44,691 (−61.2%) |
| `fanout`, one reader for each worker | 48,443 (−55.3%) | 44,796 (−61.3%) | 45,208 (−60.7%) |
| an engine for each worker | 48,681 (−55.1%) | 45,294 (−60.9%) | 46,265 (−59.8%) |

- **The win stays, with any log.** In a real relay all four take 27% to 32% off, about 50k for each frame at 4 workers, as moq's own ring did. That comes from skipping the track's lock, walk and records for each group, and not from which log it is.
- **The log hardly matters.** In the real relay moq's ring is the cheapest, by 1% to 2% at 1 worker, where the ranges overlap, and by 1% to 5% at 4, where they don't. Ours can't be told apart from each other. In Valgrind, with 512 viewers, `fanout` is within 1% of it and an engine for each worker within 3%. With 4 viewers on each of 16 workers these become 4% and 8%, as fewer share the copies and wakes of a worker.
- **One reader for each worker doesn't pay here.** It was six times cheaper [alone](#fanout) with one worker, but in a relay it saves nothing.
- **What is left is moq's.** Taking a group from moq's ring is 351 of the 47,211 instructions with 64 viewers on one worker. Nearly all others serve one viewer: its stream, its group and its tasks. No log can take those away.

**Which to pursue: [an engine for each worker](../worker/README.md#workers),** and no ring of our own. This is a judgment, as the counts don't separate our designs. A ring only hands groups over, and that is nearly free by now, so it has nothing left to win. An engine already owns its readers' state, without a lock or atomic, so it can take over more of what serves a viewer. That is where the other instructions are. Whether it makes them fewer is still to be shown. `fanout` stays as a reference, for where an engine's copies hurt: large groups, or few viewers on each of many workers. If moq wants the win before that, its seam is what to land, and its own ring does.

**What a group of many frames becomes.** A message of ours is a whole group, sent when that is finished. If a second frame comes first, or another group, the log closes, and its readers go back to `moq-net`'s own path until they have caught up again. So video gains nothing, and a group that finishes late is late. moq's ring takes groups that have only begun, and has neither limit. Readers also never join if a publisher declares where its groups end, which is a limit of the seam.

| Claim | How we know |
|---|---|
| What `fanout` and `worker` promise [above](#fanout) and [there](../worker/README.md#workers) | **Proven** by Rattle, about their MIR only |
| Their translation, [`rattle-worker`](../../worker)'s queues, and [the wrapper](../../parity/relay/moq-net/designs.rs) that turns groups into messages and wakes viewers | **Tested** only. On one thread, each viewer gets each frame in order, also [with groups of many frames](../../parity/relay/tests/groups.rs), at 4 workers. That noticed all six bugs that we planted in the wrapper by hand, which no recipe repeats. With threads, only the real relay ran it, and lost no group in these runs |
| The counts | **Measured.** In Valgrind the benchmark fails unless every group came through the log. In the real relay 94% did, and the rest came while viewers were still joining |

**Limits.** We ran no real relay with 16 workers, where moq's gain was largest: moq's harness wants a fast core for each, and this Core Ultra 7 270K Plus has 8. In Valgrind no lock is contended and no thread wakes, so its 16 can't stand in for that. It also overstates the win: the logs save 70k to 84k for each frame there with 512 viewers, and 40k to 50k in the real relay. Other work on the machine moves the real counts: an earlier three runs, under a load of up to 78, spread from 104k to 142k for the logs, and lost groups in some. The track's messages never expire: with a `max_age`, `fanout` reads the clock at each poll, about 2,000 instructions for each frame in Valgrind. The wrapper locks each engine, which a relay built for them wouldn't.
