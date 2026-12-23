# [M] Export owned Drop types, borrows, and Send/Sync in mir2rs

## Goal

`mir2rs` safely exports non-`Copy` `Drop` crate types (calling their translated MIR destructors in Rust `Drop`), functions and inherent methods taking them by value or `&`/`&mut` borrow, and `Send`/`Sync` only where Rattle proved them—while still refusing `!Drop` linear types, generics, `requires`, and callback-escaping signatures—verified end-to-end with Miri, ASan, planted bugs, and differential interpreter checks on `rattle/boundary` + `generated/boundary` (non-goals: exporting Rattle trait objects like `Box<dyn Trait>`, exposing mutable public fields, adding Rust-side `Clone`/serde derives beyond what Rattle proves, or modifying `rattle/wait` / `rattle/kongest` to add concrete export facades).

## Plan

- **Minimal sound boundary:** export opaque `Drop` wrapper structs (`ManuallyDrop<mir::T>` whose Rust `Drop::drop` calls the translated MIR `drop` function), inherent `impl` methods (`self`/`&self`/`&mut self`), `&T`/`&mut T` borrows of crate types (and borrowed slice/reference returns tied to `&self`/`&mut self`), and `Send`/`Sync`. Do not add built-in stdlib crossings for `Vec<u8>`, `NonZero<T>`, `Duration`, or `fn` pointers in `mir2rs` (avoids fragile `Vec` layout assumptions; owned crates expose `&[u8]` views via `&self` methods and small `Copy`/newtype adapters).
- **Rattle-checked `Send`/`Sync`:** extend `rattle/mirtext` so `interface.txt` emits `Send` and `Sync` strictly from Rattle's own compiler/MIR proof (never guessed syntactically in `mir2rs`), and emit `unsafe impl Send` / `unsafe impl Sync` only where Rattle proved them (defaulting to `!Send + !Sync`).
- **Inherent methods & borrows:** extend `rattle/mirtext/src/interface.rt` to emit inherent `impl` `pub fn` methods with exact receiver mutability (`self`, `&self`, `&mut self`), lifetimes, and clauses; emit safe Rust `impl Type` methods in `mir2rs/src/boundary.rs` preserving Rust borrow checking while still refusing `requires`, generics, exposed invariant fields, `!Drop` linear types, and callback-escaping signatures.
- **Verification (`AGENTS.md`):** keep Rattle's proof boundary explicit (Rattle proves MIR; `mirtext`/`mir2rs` and safe wrappers are tested). Extend `rattle/boundary` + `generated/boundary` with owned `Drop` types (heap-backed `Vec`/lock state), `&self`/`&mut self`/`&T`/`&mut T` methods, borrowed returns, `Send`/`Sync` and `!Send`/`!Sync` types, and `!Drop` refusal tests; verify with `just ci` (debug `ub_checks`, release, ASan leak check, wasm32), `just miri` (strict provenance + leak + stacked-borrows + multi-threaded `Send`/`Sync`), and planted bugs (dropped MIR `drop` leak, double-drop, false `Send`/`Sync`, accepting `!Drop`). Concrete `pub` inherent-method export facades for `rattle/kongest` and `rattle/wait` (adapting away `Box<dyn Controller>`, `Duration`, `NonZero<usize>`, stored `fn` callbacks, and generic `Poll<T, W>`) stay in [`kongest-ship`](/quest/m1/kongest-ship.md) and [`wait-ship`](/quest/m2/wait-ship.md).

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64

## Closes

- https://github.com/kixel-ai/rattle2/issues/14
