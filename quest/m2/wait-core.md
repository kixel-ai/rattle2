# [L] Prove the Wait poll-native concurrency core in native Rattle

## Goal

A pure native Rattle `Wait` crate (`Poll::Pending(Wait { seen_gen, key })`, decidable `#[total]` `WaitKey` predicates, linear `WokenTicket`/`Vec<WokenTicket>`, `Channel`, bounded `Queue`, `select!` `WaitSet`, and `Tasks` scheduler core) is proved target-independently (`#[total]`, zero axioms) for zero lost wakeups (soundness), zero protocol-spurious wakeups (precision), and multi-threaded concurrent safety via a monotone ghost-history PCM and leveled locks (`Mutex<T, Leveled>`), with no compatibility shim for `kio`'s old `&Waiter` or generic `kio::Channel<T>` Rust API.

## Plan

- Promote and extend the verified `.tmp/neon-wait/wait_spike` prototype (168 runtime lines, 241 spec/proof lines, 13.6s verified, 0 axioms, 5/5 planted bugs rejected) into a full `Wait` crate inside `rattle2`.
- Upgrade the single-owner `ghost hist: List ChanState` parameter to a concurrent monotone append-only ghost-history PCM in `std::algebra` (following Rattle's `keyed/in_order` pattern) paired with `Mutex<T, Leveled>` so concurrent threads share `Channel`, `Queue`, and `Tasks` with zero lost wakeups across the unlocked `poll -> register` version check and static deadlock freedom.
- Keep `WokenTicket` linear (no `Drop`), making every returned `Vec<WokenTicket>` linear so callers must drain all wakeups and call `Vec::destroy_empty(self)` (`requires { length self ≡ 0 }`), ruling out dropped or unforwarded wakeups at compile time.
- Keep generic `Channel<T>` internal to Rattle (monomorphized in MIR for Rattle crates); expose a clean monomorphic `Wait` engine + `Queue`/`Tasks` core for the `mir2rs` Rust boundary.
- Omit `#![targets("x86_64-linux")]` so all functions stay proved over both 32-bit and 64-bit `usize`.
- Confirm deliberately planted bugs (`bug_skip_gen`, `bug_lost_wake`, `bug_spurious_wake`, dropped `WokenTicket`, dropped `Vec<WokenTicket>`) all fail verification.
- Complements [moq-dev/moq#13169](https://github.com/moq-dev/moq/issues/13169) and [kixel-ai/klaw#57](https://github.com/kixel-ai/klaw/issues/57) without blocking on either.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
