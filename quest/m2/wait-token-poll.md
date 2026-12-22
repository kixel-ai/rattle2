# [L] Prove WaitToken poll-native concurrency with exact wakeup soundness

## Goal

A Rattle-native poll-native concurrency core returning `Poll::Pending(WaitToken { target, seen_gen, key })` with decidable `WaitKey` predicates proves both zero lost wakeups (soundness) and zero protocol-spurious wakeups (precision), enforces linear cancel-forwarding, and compiles to value-type Rust poll tasks runnable in `klaw::checker()`.

## Plan

- Design a `Channel` / bounded `Queue` / `select!` core without `std::future::Future` or `&mut Context`: sub-polls return `Poll::Pending(WaitToken)` or a stack `WaitSet<N>`, and the flat executor registers only when all required arms return `Pending` (checking `target.gen == seen_gen` under a flat lock with a sticky `(target, list_tag)` cache).
- Replace opaque closures with decidable `#[total]` `WaitKey` predicates (`AtLeast`, `Closed`, `NonEmpty`, `HasSpace`, etc.). Maintain a ghost snapshot map `hist[gen] == s` and wait-table invariant `∀ (w, k) ∈ waiters. !eval(k, s)` so every state transition must emit `woken` covering every waiter whose key flipped true (soundness) and only those waiters via indexed wait buckets/heaps (precision).
- Make `WokenTicket` a linear type (no `Drop`) so cancelling or dropping a woken single-permit waiter must forward the wake to the next waiter, and leverage `Mutex<T, Leveled>` / `std/src/sync/promise.rt` where blocking occurs at the executor boundary (extending `body2rs` to map `Mutex<T, Leveled>` to `std::sync::Mutex` for the executor shell).
- Verify deliberately injected wakeup bugs (`NoHeadWake`, missing cancel-forward, spurious wake) fail Rattle's proof; compile via `body2rs` and run the resulting `Clone + Eq + Hash` tasks against Rattle's interpreter and `klaw`.
- Complements [moq-dev/moq#13169](https://github.com/moq-dev/moq/issues/13169) and [kixel-ai/klaw#57](https://github.com/kixel-ai/klaw/issues/57) without blocking on either.

## Required

- [body2rs](/quest/m1/body2rs.md) - compiles value-type poll tasks to idiomatic Rust for `klaw`

## Related

- [mir2rs](/quest/m1/mir2rs.md) - MIR-boundary Rust backend
- [kio SendCredit](/quest/m2/kio-send-credit.md) - real protocol state machine benchmark
