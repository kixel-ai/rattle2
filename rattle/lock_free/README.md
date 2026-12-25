# Without a lock

<!-- proven -->
| Claim | How we know |
|---|---|
| [`lock_free`](#without-a-lock), an audio ring whose ends never wait or allocate, gives out each sample once and in order. A cell keeps what a key determines beside that key | **Proven** by Rattle, about its MIR, [in detail](#without-a-lock) |
| Every sample that goes into that ring arrives | **Tested**, [in detail](#without-a-lock) |
<!-- /proven -->

[`rattle/lock_free`](.) is where one owner doesn't fit. We looked at each lock, cell and queue in [moq](https://github.com/moq-dev/moq/tree/b4a2b70402/rs) and here. moq's hot paths already have one owner or no lock, so no mutex that we found is worth making lock-free. What one owner can't do:

| Place | Why | Now | What we did |
|---|---|---|---|
| [An audio callback's ring](https://github.com/moq-dev/moq/blob/b4a2b70402/rs/moq-audio/src/ring.rs) | The callback may never wait | `ringbuf`, and about 17 atomics around it | Proved one |
| What a key determines, such as [a decoded key](https://github.com/moq-dev/moq/blob/b4a2b70402/rs/moq-auth/src/key.rs) | All workers read it | `OnceLock`, and a comment that nobody may change the key behind it | Proved that they fit |
| [Counters that a scrape reads](https://github.com/moq-dev/moq/blob/b4a2b70402/rs/moq-net/src/stats.rs) | Two threads | An atomic for each session | Measured |
| [The queue between workers](../../worker/src/queue.rs) | Two owners | `unsafe` Rust | Nothing. The ring's blocks would do, but only hold audio |
| [`native_relay`'s mail](../native_relay/src/mail.rt), and moq-auth's map of keys | Two threads | A lock that nobody else wants, beside a system call | Nothing to win |

**[The ring](src/ring.rt)** hands over whole blocks of 128 samples. The writer fills its spare block and swaps it for the empty one at the next place, and the reader swaps an empty one back. So a place is never empty, and there is nothing to allocate, free or wait for. Only [that swap](src/exchange.rt) is proved by hand.

| Claim | How we know |
|---|---|
| **Neither `push` nor `read` ever waits, wakes, allocates, frees, makes a system call or panics**, and each ends | **Proven**, about the MIR, by [`no_more`](specs/Allows.antt). Making a ring allocates, and dropping its last end frees |
| **Each sample is read once and in order.** Whatever a reader has given out is how the stream starts that its writer wrote | **Proven**, by the contracts of `push`, `read` and `covers`, from which [a round trip](src/cases.rt) follows |
| Every sample arrives | **Tested**, and not proven: a ring that stopped for good would keep the contracts. [`loom`](../../generated/lock_free/tests/swaps.rs) tries every order of a model with at most three interruptions, and sees all five planted bugs. The translation does [what a queue does](../../generated/lock_free/tests/ring.rs) |
| [What a secret determines](src/secret.rt), the two blocks that HMAC starts from, is what RFC 2104 says of the key beside it, whichever thread stored it. Asking never waits | **Proven** |
| [The translation](snek.toml) does what Rattle's interpreter does | **Tested** on 203 inputs, also [from safe Rust](../../generated/lock_free/tests/interpreter.rs), in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7), and on those of up to 8 bytes in Miri |
| It allocates nothing in `push` and `read`, and [its threads](../../generated/lock_free/tests/threads.rs) have no data race | **Tested**, the threads also in ThreadSanitizer and Miri. ThreadSanitizer sees a translator with weaker atomics |

`just rs-bench lock_free` counts them beside Rust's, and `swole` in [`parity/lock_free`](../../parity/lock_free/benches) times them all. Here on a Xeon 6973P-C and on Azure's Neoverse V3, where nothing counts instructions. A frame of 480 samples, in and out on one thread:

| | Instructions | x86-64 | ARM64 | Two threads, x86-64 |
|---|---|---|---|---|
| `lock_free` | 1,087 | 110 ns | 116 ns | 0.7 to 0.9 µs |
| `ringbuf`, as in moq | 627 | 61 ns | 58 ns | 0.4 to 0.6 µs |
| `worker`'s queue of such blocks | 998 | 78 ns | 70 ns | 0.5 to 0.7 µs |
| A `Mutex` for each block, and `try_lock` | 1,282 | 178 ns | 155 ns | 0.8 µs |
| `Mutex<VecDeque>` | 8,061 | 555 ns | 188 ns | 4.0 µs |

So it takes about twice as long as `ringbuf`, and 0.001% of the 10 ms that such a frame lasts.

One use of a shared number, with the loop around it:

| | Instructions | x86-64 | ARM64 | 4 threads, x86-64 |
|---|---|---|---|---|
| `Mutex`: Rattle's, Rust's | 19, 28 | 15, 16 ns | 14, 12 ns | 22 ns |
| `KeyedMutex` | 21 | 17 ns | 16 ns | 40 ns |
| `RwLock` on `os::semaphore`, to write: Rattle's, Rust's | 42, 29 | 18, 17 ns | 16, 12 ns | 103 ns |
| The same to read | 40, 24 | 16, 16 ns | 14, 12 ns | |
| `fetch_add`: Rattle's, `Relaxed` | 7, 7 | 6.2, 6.3 ns | **5.9, 4.5 ns** | 53 ns |
| A count that one thread writes: Rattle's, `Relaxed` | 8, 8 | 0.9, 0.8 ns | **5.0, 1.9 ns** | 0.4 ns |
| A load: Rattle's, `Relaxed` | 6, 6 | 0.6, 0.6 ns | 0.5, 0.5 ns | |
| A full `SetOnce`, `OnceLock` | 16, 9 | 1.1, 0.7 ns | 0.7, 0.6 ns | |
| `TakeOnce`, made and taken | 8 | 8.0 ns | 7.6 ns | |
| HMAC's blocks, copied out: `Secret`, `OnceLock`, `Mutex`, made each time | 48, 24, 60, 53 | 4.6, 2.2, 15, 5.3 ns | 4.5, 3.0, 15, 6.8 ns | |

- **What the missing `Relaxed` costs on ARM64 is in the writes**: 3 ns for a count that one thread writes, 1.4 ns for `fetch_add`, and nothing for a load. x86-64 has no cheaper order, so it costs nothing there.
- **The ring loses nothing by that.** Its swap has to acquire and release. So does its count of taken blocks, or the writer could take a full block back.

**Which to use:**

| | | Why |
|---|---|---|
| An `Atomic` that always holds a value, and is only swapped | **Yes** | It gives the ring all that a callback needs. For audio in Rattle, not to replace `ringbuf` in moq, which is faster |
| `KeyedOnce` with `Suits` | **Yes** | Not for speed. It needed no line of proof, and its type keeps a key and what was derived from it together |
| `SetOnce`, `TakeOnce` | **Yes** | They never wait, and need no proof |
| A count for each writer, in an `Atomic` that others load | **Yes** | With 4 threads it is over 100 times cheaper than one `fetch_add` that they share |
| `AtomicInvariant` for your own protocol, `history_row` | **Only if nothing else fits** | 37 lines of swap took 434 of proof and specs. That `stats.rs` never shows more ends than starts would need `history_row`, and nobody has asked for it |
| `os::semaphore` | **No** | A read costs what a write does, so readers gain nothing in short sections |
| `KeyedMutex` | **No**, unless its key has to be in a contract | It has no level, so nothing rules out a deadlock, and it is slower when threads fight for it |
| `os::lock` | **No** | `Mutex` is that, with a level |

**Proof to code.** The swap has 12 lines of proof and specs for each line of code. The ring above it has 179 lines of code and 440 of proof, or 2.5 for each, with [`history`](../history)'s laws reused. `Derived` has none.
