# Waiting

<!-- proven -->
| Claim | How we know |
|---|---|
| [`wait`](.) wakes whoever waits for a change, exactly once, and nobody else | **Proven** by Rattle, [in detail](#waiting) |
| [`rattle-wait`](../../wait), the same in safe Rust, loses no wake either | **Tested**, [in detail](#waiting-in-rust) |
<!-- /proven -->

[`rattle/wait`](.) is a poll-based concurrency core in Rattle: a `Signal`, a `Channel`, a bounded `Queue`, `select!` and a task scheduler, for any number of threads. A poll that can't finish returns what it waits for, and registering that is a separate step:

```rust
match queue.poll_pop(&mut tasks) {
    Poll::Ready(item) => use_it(item),
    Poll::Pending(wait) => match queue.register(task, wait) {
        Registered::Waiting => sleep(),
        Registered::AlreadyMet => poll_again(),
    },
}
```

| Claim | How we know |
|---|---|
| **No lost wake.** After a [change](src/table.rt), whoever waited has a ticket, or still waits for what still isn't so. Registering turns away a wait that is met by now | **Proven** ([`sound_zero_lost`](proofs/Theorems.antt)) |
| **No spurious wake.** Each ticket is for one waiter, whose key wasn't met before the change and is met by it. A wait that is registered before anything changed isn't turned away, unless 2^64 changes came before | **Proven** ([`precise_zero_spurious`](proofs/Theorems.antt), and `unchanged` in [`table.rt`](src/table.rt)) |
| **No ticket is dropped.** Every function delivers its own, in order, after it unlocks | **Proven.** Tickets are linear, so losing one doesn't compile |
| **Each ready task is queued once,** a task woken while it runs is run again, and a late wake can't reach a slot's next task | **Proven** of [what the scheduler's lock guards](src/tasks.rt) |
| **No deadlock** between these locks, and no panic | **Proven** if callers take locks in order of level, as [`wait_race`](wait_race/src/main.rt) does. Its two threads are proven to end |
| Two threads that sleep and wake through all of it finish | **Tested** by running `wait_race` |
| [The part for Rust](src/export.rt) calls the caller's callback for each ticket before it returns | **Proven** that no ticket is dropped, and **tested** that the callback runs. Nothing is known of it, so what calls it isn't proven to end |

The proofs use no axioms, and hold for a 32-bit and a 64-bit `usize`.

They don't say that a woken task runs soon, or that a caller who gets `AlreadyMet` polls again.

## Waiting in Rust

[`rattle-wait`](../../wait/src/lib.rs) wraps [what `mir2rs` makes of it](snek.toml), without the generic `Channel` and `select!`. Whoever waits is a number, and so is an item:

```rust
match numbers.poll_pop(|task| { scheduler.wake(task); }) {
    Poll::Ready(number) => use_it(number),
    Poll::Pending(wait) => match numbers.register(task, wait) {
        Registered::Waiting => sleep(),
        Registered::AlreadyMet => poll_again(),
    },
}
```

A `Wait` is a plain value, and `Notifier`, `Numbers` and `Scheduler` have `Clone`, `Eq` and `Hash`, so a model checker's states can hold them. [`Channel<T>`](../../wait/src/channel.rs) is a `Mutex<T>` beside a `Notifier`, with a `Waker` for each reader. [An example](../../wait/examples/track.rs) tells the readers of a MoQ track of its groups and frames.

Nothing here is proven beyond the MIR. All of this is **tested**:

| Claim | How |
|---|---|
| The translation does what Rattle's interpreter does | 203 inputs that run each exported function, in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7), and those of up to 24 bytes in Miri. [Safe Rust that makes the same calls](../../generated/wait/tests/interpreter.rs) gets the same |
| No schedule of [up to four tasks on two threads](../../wait/tests/tasks.rs) loses a wake or a number, and each comes to rest | [`klaw`](https://github.com/kixel-ai/klaw) visits every state, up to 6,686 of them, with the generated engine inside. Each call is one step. It finds all six planted bugs: four that lose a wake or a number, and two that never rest |
| No reader misses a value that [has a lock of its own](../../wait/tests/payload.rs) | `klaw`, for two readers. It finds both planted bugs. The model has `Channel`'s steps, and not its code |
| `Channel` and the engine work on real threads | [Tests](../../wait/tests/channel.rs) on x86-64 and ARM64, also in AddressSanitizer and Miri |

`just rs-bench wait` compares it with `kio` 0.7.3. `engine` is a `Notifier` or `Numbers` alone, where a task is a number. `channel` also has the value and the wakers, as `kio` does.

| | `kio` | `engine` | `channel` |
|---|---|---|---|
| **x86-64**, Core Ultra 7 270K Plus: wake 1 reader, which waits again | 73 ns | 57 ns | 117 ns |
| 128 readers | 6.0 µs | 6.0 µs | 10.1 µs |
| Only 1 of 128 waits for this change | 4.5 µs | 0.11 µs | |
| Push, pop, and wait again | 53 ns | 56 ns | |
| Poll again while waiting | 10 ns | | 36 ns |
| **ARM64**, Azure: wake 1 reader, which waits again | 122 ns | 106 ns | 187 ns |
| 128 readers | 9.6 µs | 9.7 µs | 15.6 µs |
| Only 1 of 128 waits for this change | 7.3 µs | 0.16 µs | |
| Push, pop, and wait again | 74 ns | 102 ns | |
| Poll again while waiting | 17 ns | | 57 ns |

`engine` runs 11% more instructions than `kio` to wake one reader and 1% fewer to wake 128, 61% more for the queue, and a tenth when one of 128 waits. `channel` runs 60% to 103% more to wake all. The times are from before `mir2rs` carried hints and left out zeros, which took 1% to 6% off waking all. `kio` wakes every waiter, and skips its locks for one that still waits.

**What `moq` takes.** `kio` is to adopt the design, a `Wait` with a key, and keep its own locks and wakers ([decision](https://github.com/moq-dev/moq/issues/13169#issuecomment-7976661710)). This crate stays here as a reference to test `kio` against.

**What Rattle's memory model costs.** MIR has no weaker order than acquire and release together. On ARM64 a copy whose lock has only what it needs is 0.5% to 4.2% faster. A lock by itself takes the same time with either, and with `Relaxed`, on both machines.
