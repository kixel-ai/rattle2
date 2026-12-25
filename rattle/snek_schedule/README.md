# The schedule in Rattle

<!-- proven: snek_ledger snek_plan snek_standing -->
| Claim | How we know |
|---|---|
| [`snek_schedule`](#the-schedule-in-rattle) starts each step of a plan at most once, and only after all steps below it passed or were found in the cache. It always ends, and then has said of each step above a failed one that it is blocked, and never started it | **Proven** by Rattle, about its MIR, for any plan that it takes and any answers, [in detail](#the-schedule-in-rattle) |
| The ledger gives the same answers as the Rust `snek`, which still decides, and so do `snek_plan` for the plans that `snek` makes, `snek_standing` and `snek_schedule` | **Tested**, [in detail](#the-schedule-in-rattle) |
<!-- /proven -->

[`snek_schedule`](.) says which step to look up in the cache or to run next, takes what came of it, and tells the ledger. It starts nothing itself. **The Rust [`Session`](../../snek/src/session.rs) still decides.**

**What is proven** is about any plan that it takes, and any order in which steps end. [Its theorems](lemmas/Runs.antt) are about [a run](specs/Story.antt): the orders that it gave and the answers that it took. A crate has several steps, and all of this holds of each.

| Theorem | It says |
|---|---|
| `starts_once` | No step is started twice |
| `starts_after_all_below` | Before a step is started, each one below it, however far, passed or was found whole in the cache |
| `never_starts` | A step above one that failed is never started or even looked up |
| `is_reported` | Once the plan is over, such a step is `Blocked` |
| `none_is_forgotten` | Once the plan is over, a step whose files all came was found or ran to its end, unless nothing may run |
| `always_ends` | A run has at most four orders and answers for each step. And if `next` gives nothing while nothing is on its way, then the plan is over |

It says `Passed` only of a step that was told as passed, and `Reused` only of one that was told as whole, and the ledger then has it as done. It takes each answer that it waits for. Each step has a weight, and what runs at once never weighs more than the budget, where a step that weighs more than all of it runs alone. What the ledger proves of its history holds after each call too. An answer that it didn't ask for changes nothing, and it takes no plan in which a step reads from one that isn't before it, or whose budget is 0. The Rust believes such an answer, and would wait forever for such a plan. `snek` makes neither.

| It trusts | For |
|---|---|
| Whoever drives it | That each order is carried out and answered once. If a step never ends, then neither does the plan |
| Whoever ranks and weighs the steps | Only the order in which they start, and how many run at once |

**It looks at a step again only when something came of the last one that it waits for,** or when one of them never will. [What its counts and queues say](specs/Marks.antt) of each step is part of what is proven, as `IsQueued`: none that could run is forgotten, and none that couldn't is among those to start.

**What is only tested** is which step goes first, that as many run at once as can, what may be reused, that a step which lacks an output isn't done, and that the ledger hears of one that is missing. [A test](../../parity/tests/schedule/main.rs) drives the Rust with random answers, tells the Rattle the same, and compares every order, how far each answer brings a step, and what the ledger has. It also gives the Rattle answers that nobody waits for. The Rust `Session` has no weights yet, so with those [a plain schedule](../../parity/tests/schedule/scan.rs) that looks at every step each time takes its place, after the same test compared it with the Rust. Five mistakes planted by hand in the translated Rust, such as a step that weighs nothing, each failed that test.

**How long all of this takes.** For 500 made-up crates, which need 6,532 steps with 162,364 inputs, and 1,000 claims that a crate is proven, `just snek-bench` gives these times, without what it takes to read the plan and the claims. The host was a Core Ultra 7 270K Plus, and each is the least of 15 runs, one with all of it less one with just the reading:

| What is decided | Rust of `mir2rs`, `opt-level = 1` | Rattle's own executable |
|---|---|---|
| [Ledger](../snek_ledger/README.md#the-ledger-in-rattle) and [plan](../snek_plan/README.md#the-plan-in-rattle): every step is told, and every claim checked against its crates | 69 ms | 23 ms |
| Schedule: every step is ordered and told, none from the cache | 5 ms | 4 ms |
| **Both** | **74 ms** | **27 ms** |

Most of the first is the SHA-256 of each key and the comparison of each step with what its crate needs. A library that many crates use is compared once, as [what was seen of it is kept](../snek_plan/src/memo.rt), and the proofs cover that too.
