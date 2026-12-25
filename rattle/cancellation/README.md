# Cancellation

<!-- proven -->
| Claim | How we know |
|---|---|
| [`cancellation`](#cancellation), one subscriber as an `async fn` and as steps, leaves no piece of a slab behind and stops its stream, wherever its executor drops it | **Proven** by Rattle, about its MIR, [in detail](#cancellation) |
<!-- /proven -->

[`rattle/cancellation`](.) has one small task twice, to decide if our state machines should be futures. A frame comes on a stream into a [slab](../slab/README.md#slabs). Whoever stops early must give the slab its bytes back and tell the peer to stop. It is native Rattle with a stream in memory, and nothing ships it.

- [`steps.rt`](src/steps.rt) is the sans-IO way: a linear `Receiver` that borrows the store for each step, and one `end` for all ways to stop.
- [`task.rt`](src/task.rt) has `receive`, an `async fn` with a `canceled` clause, and `receive_all`, a `#[linear]` one around the steps.

**We decided:**

| | | Why |
|---|---|---|
| Coroutines in `mir2rs`, and in a translator to JavaScript | **No** | A pass of about 1,000 lines that only tests would check, for futures that we don't want to write |
| `async fn` in native Rattle binaries | **No** for a protocol's state. At most a thin shell around steps, which then is `#[linear]` | It proves less, with more lines, and is no faster |
| `canceled` clauses | **Yes** on any `async fn` that can be dropped and holds something. **No** as a reason to write one | They find real mistakes, but neither a hang nor `mem::forget` |

| Claim | How we know |
|---|---|
| Both leave the same behind, wherever their executor stops them: the whole frame, or no piece of the slab and a stream that is told to stop | **Proven** by Rattle, as [one contract](specs/Lib.antt) for both |
| The steps have a result once they waited more often than twice the bytes that the stream has left, plus one | **Proven** for the steps. **No clause can say it of a future** |
| Dropping the future at any `await`, or before its first poll, does the same | **Proven**, by its `canceled` clause |
| They agree on 5 streams, each stopped after 0 to 11 waits | **Tested** by `just cancellation-sim` |
| A waker is called | **Nothing says so,** of either. The stream in memory never needs one |

**What each can say:**

| | Steps | `async fn` | Linear `async fn` around the steps |
|---|---|---|---|
| Stopping early cleans up | `end`, which linearity makes everyone call. It says how to end the stream, and only the driver's contract says that this was done | `canceled`, and a guard whose `Drop` does it | Can't be stopped early |
| `mem::forget` | Doesn't compile | **Passes:** the piece stays out and the stream open | Doesn't compile |
| Progress | A clause of `push`, and one of the driver | Can't | Can't, but `push` still does |
| Two at once on one store | They can borrow it in turn, but [see below](#what-the-cancellation-example-lacks) | No, as each borrows the store until it ends. In a `RefCell`, contracts see nothing of it | No |

**A stuck task passes.** [`hang`](src/task.rt) waits forever and never reads, and is proven `#[total]` with the clauses of `receive`. That is no mistake in Rattle, whose docs say that no contract says that a future is ever ready. A `push` that takes nothing and asks for more fails its `progress` clause.

**What they cost.** Lines leave out blanks, comments and the 150 lines of proof that all share. Instructions are those in user space for each frame at `-O3`:

| | Steps | `async fn` | Linear `async fn` around the steps |
|---|---:|---:|---:|
| Lines of source, with the driver | 88 | 78 | 40, and 65 of the steps |
| Lines of proof | 102 | 175 | 73, and 25 of the steps |
| A frame of 64 B in one read | 194 | 194 | 172 |
| 1200 B in one | 323 | 322 | 300 |
| 4096 B in 8 | 1,184 | 1,204 | 1,182 |
| 4096 B in 64 | 5,423 | 5,612 | 5,590 |

The linear one takes 22 fewer than the `async fn` for every frame, as its driver counts no waits and has no guard to drop. With 64 reads it still takes more than the steps.

The `async fn` needs more proof for its guard, for each `await`, and to carry its clauses through an executor that takes any future. Its body reads better, as one loop with no `Step`.

**What `mir2rs` would need.** In the MIR, `receive` is a struct with a tag and what lives across an `await`, and plain functions that make, poll, finish and drop it. Only `poll` is new: it starts with `entry resume`, which jumps to one of its `label`s by the tag, and here one of them is in a `switch` in a loop. Rust has no such jump.

- With those three lines taken out of a copy, `mir2rs` translated all the rest, the `Waker` included. So the jump is all that is missing inside a crate.
- Rattle has [a pass](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/backend/passes/common/resume) that turns the jump into nested blocks and copies the rest of a loop's turn. It is 1,004 lines of Rattle, and 2,389 of contracts and proofs. Ours would have no proof, and make the 11,200 lines that we only test up to a tenth longer, with the most intricate control flow in them.
- To hand Rust such a future also takes `Pin`, wakers and lifetimes at the [boundary](../../docs/mir2rs.md#what-safe-rust-can-call), which we haven't estimated.

So [`mir2rs` refuses a coroutine by name](../../mir2rs/tests/refuse.rs), as **tested**. If a crate that we ship ever needs one, port that pass first.

## What the cancellation example lacks

- **A frame in several pieces.** A piece only grows while nothing is written behind it. So if two receivers take turns on one store, the first gives up its frame, although the store has room. [`cache.rt`](../slab/src/cache.rt) starts another piece there, and a real receiver has to as well.
- **A promise that a frame arrives.** Any version may give up, and the contract only says what is left then. That a whole frame comes when there is room is **tested**.
- **A real socket or runtime.** The stream is in memory, with one owner.
