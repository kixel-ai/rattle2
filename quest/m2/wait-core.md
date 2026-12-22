# [L] Prove the Wait poll-native concurrency core in native Rattle

## Goal

A pure native Rattle `Wait` crate (`Poll::Pending(Wait { seen_gen, key })`, decidable `#[total]` `WaitKey` predicates, internal linear `WokenTicket`/`Vec<WokenTicket>` draining, `Channel`, bounded `Queue`, `select!` `WaitSet`, and `Tasks` scheduler core) is proved target-independently (`#[total]`, zero axioms) for zero lost wakeups (soundness), zero protocol-spurious wakeups (precision), and multi-threaded concurrent safety via a monotone ghost-history PCM and leveled locks (`Mutex<T, Leveled>`), exposing a droppable Rust-compatible API (no linear types crossing the boundary) with no compatibility shim for `kio`'s old `&Waiter` API.

## Plan

- Implement the `Wait` crate cleanly inside `rattle2` around:
  - `enum Poll<T, W> { Ready(T), Pending(W) }`, `enum WaitKey { VersionGt(u64), Closed, AtLeast(u64), ... }` with `#[total] fn eval(...) -> bool`, and `struct Wait { seen_gen: u64, key: WaitKey }`.
  - Struct invariant `all_unsatisfied` (`∀ (w, k) ∈ waiters. !eval(k, state)`) and 4 inductive list lemmas (`all_unsatisfied_append`, `in_append_right`, `woken_from_sound`, `woken_from_precise`) proving both zero lost wakeups (`sound_zero_lost`) and zero protocol-spurious wakeups (`precise_zero_spurious`) on `publish`/`close`/`push`/`pop`.
- Upgrade the single-owner ghost history list to a concurrent monotone append-only ghost-history PCM in `std::algebra` (following Rattle's `keyed/in_order` pattern) paired with `Mutex<T, Leveled>` so concurrent threads share `Channel`, `Queue`, and `Tasks` with zero lost wakeups across the unlocked `poll -> register` version check and static deadlock freedom.
- **Keep linear `WokenTicket` strictly internal to Rattle:** `publish`/`close`/`push`/`pop` produce a linear `Vec<WokenTicket>` internally, and the exported boundary functions drain every ticket (invoking a registered wake callback/dispatcher and calling `Vec::destroy_empty(self)` with `requires { length self ≡ 0 }`) **before returning to Rust**. No `!Drop` type ever crosses the `mir2rs` boundary, so `mir2rs`'s boundary check accepts it and Rust callers cannot drop a wakeup.
- Keep generic `Channel<T>` internal to Rattle (monomorphized in MIR for Rattle crates); export a monomorphic `Wait` notification engine (`WaitTable`/`Signal` over `u64` state/version) plus bounded `Queue` and `Tasks` scheduler for Rust consumers (first `moq` target: `moq-net`'s track/group notification and bounded queue wakeups, where typed Rust payloads live beside the `Wait` engine under a thin `Mutex<T>` until `moq-net`'s model moves into Rattle).
- Omit `#![targets("x86_64-linux")]` so the crate's own functions stay proved over both 32-bit and 64-bit `usize`.
- Confirm 5 deliberately planted bugs (`bug_skip_gen`, `bug_lost_wake`, `bug_spurious_wake`, dropped `WokenTicket`, dropped `Vec<WokenTicket>`) all fail verification.
- Complements [moq-dev/moq#13169](https://github.com/moq-dev/moq/issues/13169) and [kixel-ai/klaw#57](https://github.com/kixel-ai/klaw/issues/57) without blocking on either.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
