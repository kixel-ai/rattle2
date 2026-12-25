# Priority queue

<!-- proven -->
| Claim | How we know |
|---|---|
| [`moq_priority`](#priority-queue), what ranks a session's streams, never panics, always ends, and gives one ticket for each waiter whose rank changed, and no other | **Proven** by Rattle, about its MIR, [in detail](#priority-queue) |
| `moq_priority` ranks and wakes as moq's own | **Tested**, [in detail](#priority-queue) |
<!-- /proven -->

[`moq_priority`](src/priority.rt) is moq-net's [`priority.rs`](https://github.com/moq-dev/moq/blob/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-net/src/priority.rs), which ranks a session's group streams: the first 255 in a sorted list, and the others in a set. It started as [a port in Rattle's dialect of Rust](../GUIDE.md#port-in-the-dialect-of-rust-first).

**It runs no code of an executor.** Whoever waits is a number, and a change gives a [`WokenTicket`](../wait/src/ticket.rt) for each that has to wake. The queue has one owner and no lock. [`rattle-priority`](../../priority/src/lib.rs) is safe Rust around it, with moq's API: handles that end when dropped, one `Waker` for each entry, and the lock, which is open whenever a waker runs or goes.

| Claim | How we know |
|---|---|
| Every function of the queue ends and none panics, whatever the calls. So each `expect`, `assert!`, index and `remove` that moq's file has too can't fail | **Proven** by Rattle, for `usize` of 32 and 64 bits. The standard library below it is only proven for x86-64 Linux |
| `insert`, `remove` and each half of `steer` give one ticket for each entry with a waiter whose rank changed, and no other. Whoever waits on one that kept its rank still does | **Proven** ([`Woke`](specs/Wakes.antt)). A proof fails if the queue loses a ticket, gives one twice, wakes someone whose rank stayed, or leaves the waiter there beside its ticket: we planted each |
| No ticket is lost in the queue, or by who calls it from Rattle | **Proven.** They are linear, so losing one doesn't compile. A Rust caller gets numbers from `pop_woken`, which it can ignore |
| The rank that a handle or `watch` gives is where its entry is | **Proven** ([`Ranks`, `Parked`](specs/Wakes.antt)) |
| The list and the set are in order, nothing in the set ranks above the list, and each entry says where its item is | **Proven**, as [one invariant](specs/Queue.antt) |
| [A handle in Rattle](src/queue.rt) has its entry until its `end` | **Proven**, by [claims](src/claims.rt) that exist only in the proof. For the handles of `rattle-priority`, which threads share, it is only **tested** |
| The set is empty unless the list is full | **Tested** only |
| `rattle-priority` wakes the right task once, with the lock open, and a change allocates nothing once its buffers have grown | **Tested** by [its tests](../../priority/tests), on x86-64 also with AddressSanitizer. A waker that panics leaves no stream behind. They saw all three mistakes that we planted in it |
| It ranks and wakes as moq's own file | **Tested** by [`just parity moq_priority`](../../parity/priority/src/lib.rs), wrapper included, on 2,000 random scripts of 293,095 steps |
| The Rust does the same as Rattle's interpreter | **Tested** on [recorded scripts](mir/cases.txt) in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7) |

**A change takes 13 to 43% fewer instructions than in moq's file, and one that wakes many takes 10 to 14% more,** wrapper included. `just rs-bench moq_priority` opens some streams, and then 1,000 more, each of which closes the oldest. In `churn` they wait once, and in `parked` each that is woken waits again:

| Instructions | 16 streams | 200 | 1,000 |
|---|---|---|---|
| `churn`, moq's file | 2,220,457 | 13,027,950 | 15,932,380 |
| ours | 1,922,623 | 7,369,293 | 10,945,234 |
| the port before, with moq's wakers in it | 1,948,989 | 9,222,113 | 12,262,819 |
| `parked`, moq's file | 3,269,225 | 26,947,697 | 44,600,376 |
| ours | 3,593,175 | 30,578,892 | 49,276,877 |

- moq's file has `#[inline(always)]` on `update_location` here, as the port has. Without it, it takes more.
- The loop that renumbers what is behind a change got cheaper, since it moves no waker. Each wake costs about 40 instructions more, since its `Waker` has to be found by its number.
- This is Cargo's default release profile, where rustc splits the code in ways that a small edit moves: `parked` was also 3 to 10% more once. With one codegen unit, moq's file gains more: `churn` then takes 7 to 37% fewer than it, and `parked` 15 to 20% more.

**What differs from moq's file:**

- A drop and `watch` drop the old waker once the lock is open, since that may run code too.
- A search of our own stands in for `binary_search`, whose contract in the dialect says too little.
- `Priority` has no `Ord`, `PartialEq` or `Debug` in Rust, as `mir2rs` writes no such `impl` for a type with private fields.

As in moq, `steer` takes a stream out and puts it back, so it also wakes streams in between whose rank ends the same.
