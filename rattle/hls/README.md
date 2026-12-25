# Locks

<!-- proven -->
| Claim | How we know |
|---|---|
| [`hls`](#locks), the locks of moq-hls's fanout, can't deadlock, whatever the schedule | **Proven** by Rattle, about its MIR, [in detail](#locks) |
<!-- /proven -->

[`rattle/hls`](.) is a model of the locks in moq-hls's [`rendition.rs`](https://github.com/moq-dev/moq/blob/da8c7e5ecccf5b5c7cdf8bb8b6665657cc061cd1/rs/moq-hls/src/export/rendition.rs) and [`renditions.rs`](https://github.com/moq-dev/moq/blob/da8c7e5ecccf5b5c7cdf8bb8b6665657cc061cd1/rs/moq-hls/src/export/renditions.rs), each a `Mutex<T, Leveled>` or `RwLock<T, Leveled>`. A thread takes them from left to right:

| 6 | 5 | 4 | 3 | 2 | 1 | 0 |
|---|---|---|---|---|---|---|
| Set of renditions | Claim | Feed | Watcher | Lineage | Window | Metadata |

There, a rendition's last owner may let go of it under the feed's lock, and its drop takes that lock again. `main` still has [that bug](https://github.com/moq-dev/moq/blob/main/quest/0.22.0/oss-scan/hls-fanout-locks.md).

**Rattle refuses it.** An `Arc<T>`'s drop ends only if `T`'s does, and each guard lowers the level of what may be locked. So a drop that takes a lock has to say so, and then each place that might drop the last `Arc` has a goal.

| Claim | How we know |
|---|---|
| **No deadlock and no panic**, if a caller holds none of these locks. Safe Rust can't get at one | **Proven**, by Rattle's default tactic. We only gave levels, four loop measures and a `total_if` for whatever locks |
| [Two threads](players/src/main.rt) that replace, list and drop renditions end, whatever the schedule | **Proven** |
| What is listed, numbered or evicted | Nothing is proven. **Tested**: no segment is listed twice |
| [The translation](snek.toml) does what Rattle's interpreter does | **Tested** on 203 inputs, also [from safe Rust](../../generated/hls/tests/interpreter.rs), in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7), and on those of up to 24 bytes in Miri |
| [Four threads](../../generated/hls/tests/threads.rs) work on the translation | **Tested**, also in ThreadSanitizer, AddressSanitizer and Miri. ThreadSanitizer sees a translator with weaker atomics |
| The model locks as moq-hls does | Only by reading. It leaves out wakers, tasks, time, `Media`, and the locks of init builds and fetches |

**Two things differ from moq-hls.** The feed owns the part of a rendition that it reaches, which has no way back to the feed, and prunes it at the next `register`. moq-hls calls `Weak::upgrade` under that lock, which retries in a loop that isn't proven to end. The lineage is a flat list, as contracts can't see through the `Arc` and `Mutex` of windows that link to each other. moq [plans that too](https://github.com/moq-dev/moq/blob/main/quest/0.22.0/oss-scan/hls-lineage.md).

## Levels, or one owner?

**For moq-hls as it is, keep the locks and borrow the order.** The fix that moq plans, one `Arc` around the fanout and a `window` outside the lock, is what this proves in the small: no drop reaches the feed. Rust can't check levels, so nothing there stops the next such drop.

**For a rewrite in Rattle, prefer one owner that takes commands.** We haven't built that, so this is a judgment:

| | Leveled locks | One owner, `&mut self` |
|---|---|---|
| Deadlock | Ruled out by a proof, with a `total_if` on nearly each method | Nothing to lock but the queue |
| Drop | Its level is part of a type's contract. A new lock in one changes that of every owner | A handle's drop sends a command |
| Rust callers | Lose the order, so no lock or callback may cross | Only see the queue |
| Reading a playlist | Locks and reads | Needs a published snapshot, or a round trip |
| Change to moq-hls | Small | Large, though its [driver](https://github.com/moq-dev/moq/blob/da8c7e5ecccf5b5c7cdf8bb8b6665657cc061cd1/rs/moq-hls/src/export/driver.rs) already runs every background task |
