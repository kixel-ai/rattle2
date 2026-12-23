# [L] Spike and prove single-owner MoQ Track Engine with linear Owed tokens

## Goal

Replace the lock-heavy Stage 5 `moq-net/model` copy with a single-owner (`&mut self`: commands in, effects out) native-Rattle Track Engine built on `rattle/slab` where every parked read/reply holds a linear `Owed<T>` token (making stranded readers and missed wakes a compile error), covering groups, live readers, fills, expiry, and the remaining `model/cache` track/session policies, benchmarked with `swole sim` against `moq-net` at 1, 64, and 512 readers.

## Plan

- Design a single-owner `&mut self` track engine (commands in, typed wake/deliver/evict effects out; zero internal `Mutex`/`Arc`) over [`rattle/slab`](/rattle/slab) and [`rattle/rangemap`](/rattle/rangemap), with a linear `Owed<T>` obligation type (no `Drop` inside Rattle; settled cleanly by an explicit close/cancel or boundary `Drop` at the Rust edge) so forgetting to wake or resolve a parked reader does not compile.
- Cover the Stage 5 `model/cache` and track/group mechanics deferred from `rattle/slab` (session edge-group budgets, floors, fill holds, reader records, warm heads, sibling pools, arrivals/lost groups, and dropping the front of a growing group) and compare cache eviction decisions directly against `moq-net`'s real `model/cache` (not just a hand-written model).
- Prove `#![never_panics]`, `#[total]`, byte-budget invariants (`used <= max`), and linear `Owed<T>` accounting (plus planted stranded-reader and budget-leak bugs that Rattle refuses).
- Compile via `mir2rs` (64-bit and `wasm32`), verify interpreter parity in debug (`ub_checks`), release, ASan, and Miri, and benchmark instructions/frame with `swole sim` against `moq-net` at **1, 64, and 512 readers** (paying particular attention to the 1-reader case that defeated `moq#13065`).

## Required

- [Port and prove Stage 4c moq-model-data in single-owner native Rattle](/quest/m3/moq-model-data.md)

## Closes

- https://github.com/kixel-ai/rattle2/issues/35

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
