# [L] Translate Rattle typed bodies to idiomatic Rust and rust2

## Goal

Rattle crates translate from `compiler/body` into readable, target-independent Rust (`&[u8]`, `Vec`, structs, enums, generics) that builds on 32-bit and 64-bit targets including `wasm32`, exports to Python/native languages through `rust2-ffi`, and compiles to browser TypeScript through `rust2-ts`.

## Plan

- Supersedes the retired `m1/wasm.md` (`wasm64` via C) and `m1/typescript.md` (standalone `body -> TS`): emitting Rust reaches `wasm32` natively via `rustc` and reuses `rust2-ts` (which already lowers `get_unchecked`, `unchecked_*`, and `Assume`).
- Enforce pointer-width proof soundness: `body2rs` emits code for a pointer width only if the crate's verdict covers that width; crates pinned to `#![targets("x86_64-linux")]` either refuse 32-bit output naming `#![targets]` or emit a `compile_error!` guard (`cfg!(target_pointer_width = "64")`) matching `mir2c`'s `_Static_assert`. Drop `#![targets("x86_64-linux")]` from the spike (re-proving it over both 32-bit and 64-bit `usize`) before running the `wasm32` check.
- Emit **safe Rust by default** so any mismatch between `body2rs` and Rattle's proved `compiler/lower` (`body -> MIR`) or between Rust `std` and Rattle `std` cannot introduce UB; provide an explicit opt-in `--unchecked` flag emitting `get_unchecked`/`unchecked_*`/`assert_unchecked`, tested under `debug_assertions` `ub_checks` and differential interpreter checks. Use `mir2rs` when zero-bounds-check speed on proven MIR is the priority.
- Export `compiler/body` using Rattle's own compiler crates (matching `rattle/mirtext`'s pattern; if a minimal diagnostic dump hook is needed, add it to the `kixel-ai/rattle` fork without changing language semantics).
- Exercise the full pipeline on `route`, `sum`, and `tally`: confirm drop order matches Rattle's interpreter, `wasm32-unknown-unknown` builds and matches native answers, `rust2-ffi` exports to Python, and `rust2-ts` emits readable TypeScript passing the same cases.
- State clearly in README that Rattle proves MIR (`compiler/lower` proves `body -> MIR`), while `body2rs`, Rust `std` parity, and `rust2` are tested.

## Related

- [Rattle fork](/quest/m1/fork.md) - faster rebuilds if a body-dump hook is added
- [mir2rs](/quest/m1/mir2rs.md) - complementary MIR-boundary backend for zero-check native speed
