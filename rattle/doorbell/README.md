# Threads and debts

<!-- proven -->
| Claim | How we know |
|---|---|
| [`doorbell`](#is-a-sleeper-woken), by which a thread waits for news, notifies all who were marked asleep when it is rung or closed | **Proven** by Rattle, about its MIR, [in detail](#is-a-sleeper-woken) |
| A notified thread then runs | **Tested**, [in detail](#is-a-sleeper-woken) |
<!-- /proven -->

Rattle has more ways to wait and to share than our crates use. For each we asked which of our waits it would serve, tried it, and counted. **Only `Condvar::listen` earned a place, and only with a helper of ours.**

**Most waits go away with what they wait for.** [One owner for each thread](../hls/README.md#levels-or-one-owner) needs no lock, so it has nothing to wait for but its sockets. These stay:

| Who waits | For what | With what |
|---|---|---|
| A worker with sockets, as in [`native_relay`](../native_relay/README.md#native-relay) | A packet or a note | `epoll` and an `eventfd`. No `Condvar` can wait for a socket too |
| A thread without any, such as the one in moq-crypto that [reads changed certificates](https://github.com/moq-dev/moq/blob/8bce98dec2529298120e8700f9133eac0344a11a/rs/moq-crypto/src/tls/watch.rs) | To be told something | [`rattle/doorbell`](.), by `Condvar::listen` |
| The same with a time limit, such as moq-audio's driver or our [`rattle-worker`](../worker/README.md#workers) | The same, or the time | Neither: a `Listener` and a `Waiter` have no time limit |
| Whoever wants one answer from another thread, as when moq-ffi closes a broadcast | That answer | [`rattle/reply`](../reply), by `Promise::spawn` |

## Is a sleeper woken?

**`Condvar::listen` doesn't say so.** We took the `notify_all` out of Rattle's own example of it, and that was still proven, though it then sleeps for ever. `Listener::wait` isn't total, and its contract says nothing about wakes.

So [`sleepers.rt`](src/sleepers.rt) makes the wake a debt. The only way to a `Listener` is to set a mark under the lock. Whoever clears that mark gets a linear `Duty`, which only waking everyone uses up. Nothing ties that to the right `Condvar`, so a type may have only one. And [an invariant](src/bell.rt) lets nobody be marked asleep while there is something to hear.

| Claim | How we know |
|---|---|
| **Whoever rings or closes the doorbell notifies all who were marked asleep**, and nobody unlocks it with a sleeper marked and something to hear | **Proven** of the MIR. Four broken versions are refused: one that doesn't notify, one that loses the mark, one that sleeps on news, and one that sleeps without a mark. That the notice goes to the `Condvar` they sleep on is only by reading: a `Doorbell` has one |
| `raise`, `close` and `try_next` end, and nothing panics or deadlocks | **Proven**, if the caller holds no other lock with a level |
| A notified thread runs | Rattle's contract for `Condvar` doesn't say it, so `next` isn't total. **Tested** on the translation by [threads that take turns](../../generated/doorbell/tests/threads.rs), natively and in ThreadSanitizer, AddressSanitizer and Miri. A lost wake would hang them |
| The translation does what Rattle's interpreter does | **Tested** on 203 inputs. |
| In `reply`, both who wait for an answer are woken, find that there is one, and end | **Proven**, as its `main` is total. Four broken versions are refused, one of which loses the promise |
| It is the right answer | **Tested** only |

`reply` is a native program and isn't translated.

## What is worth using

`just thread-costs` counts these. Each is the median of 5 runs on two cores of a Ryzen 9 9950X, less what it costs to start. The Rattle programs here are compiled at `-O3` and not proven.

| For each time | Instructions | in the kernel | Locked ones |
|---|---:|---:|---:|
| Ring, and hear it at once: `doorbell` | 76 | 0 | 4 |
| moq-crypto's own `Mutex` and `Condvar` | 91 | 580 | 5 |
| `std::sync::mpsc` | 215 | 0 | 7 |
| Ring back and forth, asleep between: `doorbell` | 311 | 18,266 | 14 |
| moq-crypto's | 334 | 17,617 | 14 |
| `std::sync::mpsc` | 1,251 | 16,876 | 40 |
| One answer: `Promise::spawn` | 2,661 | 44,919 | 9 |
| `thread::join(f, g)` | 2,459 | 44,964 | 3 |
| `thread::spawn(f).join()` | 2,597 | 45,275 | 7 |
| Send a worker a number, whose table it borrows for good | 97 | 737 | 5 |
| Send it an `Arc` of the table too | 117 | 589 | 7 |
| Send it a `Deferred` that borrows the table | 276 | 632 | 8 |
| Add to a field of the thread's owner | 10 | 0 | 0 |
| to a raw `#[thread_local] static` | 11 | 0 | 0 |
| to a `std::thread_local!` | 14 | 0 | 0 |

Each has the loop around it. How often the kernel is asked depends on timing, and its column moved by up to a tenth between runs.

| | Use it? | Why | `mir2rs` |
|---|---|---|---|
| `Condvar::listen` | **Yes**, through `sleepers.rt`, for a wait with no time limit | It is the only wait that a lock with a level allows without a promise. As it knows whether anyone sleeps, ringing costs no system call if nobody does. A round trip asleep costs about what moq's does. moq-crypto rings so rarely that this is no reason to change it | Translates |
| `Promise::spawn` | **No**, but for a proof that a program ends | It starts a thread for each answer, and leaks a `Condvar` and the answer's place each time, as it wants both for `'static`. A promise can't be queued for a thread that lives on, and a function that holds one can't call its own type parameters. Where the caller can wait, `thread::join` does the same, costs as much and leaks nothing | Refused: `intrinsic spawn` |
| `releasing` | **Seldom** | A helper can take a guard and unlock it, and `auto` proves that. In `doorbell` it joined the ends of `raise` and `close`. But a crate with `#![never_panics]` can't have any `spec`, so each function then needs its own mark. In `hls` and `wait`, helpers on `&mut` what the guard holds do as well | Translates |
| `acquiring`, `OnAccount` | **No** | A helper that returns a guard under a plain contract, or calls a closure that is `OnAccount`, needs a proof by hand. That costs more than the two lines of `lock()` and `unlock()` | No crate has any |
| `Scope::defer` | **No** | It isn't free of counts: each `Deferred` is a block on the heap, and counts itself in and out of its scope. That is more than an `Arc`. And `native_relay` has nothing to save: it clones its `Arc` once for each worker, and runs 0.002 locked instructions of its own for each frame with one worker, and 0.018 with four | Translates, but what it is for needs `spawn` |
| `spawn_detached`, `spawn_endless` | **No** | Each costs a thread, as above. Our threads are started once, by a scope that joins them | Refused |
| `thread::join(f, g)` | **Yes**, for two halves of a proof or a test | It costs no more than the others that start a thread, leaks nothing, and is total | Refused |
| Raw `#[thread_local] static` | **No** | No faster than a field of the thread's owner, and each use needs a proof by hand | Translates |
| `std::thread_local!` and `ThreadLocal<T>` | **No** | Slower than a field, and what each worker keeps already has an owner. No crate of ours has a use for an order of drops | Only if the value has no drop, or in a whole program |

**The translator had a gap here.** If a thread of Rust's calls a crate that keeps a value with a drop in a `std::thread_local!`, that drop never runs, as only a whole program or a thread of Rattle's runs them. `mir2rs` now [refuses such a crate](../../mir2rs/tests/refuse.rs). We have none.
