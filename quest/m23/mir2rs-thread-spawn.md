# [M] Lower Intrinsic::Spawn onto native std::thread in mir2rs

## Goal

Lift the `Intrinsic::Spawn` refusal in [`mir2rs`](/mir2rs) ([`mir2rs/src/body.rs:1758`](/mir2rs/src/body.rs#L1758)) by lowering `Intrinsic::Spawn` onto native `std::thread` in `mir2rs` + [`mir2rs-rt`](/mir2rs-rt) so pure-Rattle parallel encoders (`kodecs-h264/src/encode/rows.rs`) and parallel state-space search (`kixel-ai/klaw`) compile through `mir2rs` without outer-Rust `std::thread::scope` plumbing — aborting on worker panic to preserve Rattle's non-unwinding semantics, failing closed on `wasm32` targets without threads, auditing TLS-drop interaction, and verifying under TSan, Miri (where supported), and deterministic multi-thread interpreter parity.

Non-goals: unwinding Rust panics across translated MIR frames or callbacks (`#949`, contradicted by [`quest/README.md:20`](/quest/README.md) and [`docs/mir2rs.md:262`](/docs/mir2rs.md) — callers that want to catch user-closure panics wrap their callback in `std::panic::catch_unwind` before returning to MIR), or spawning threads on single-threaded `wasm32` targets.

## Plan

Verified baseline on `main`:
- [`mir2rs/src/body.rs:1758`](/mir2rs/src/body.rs#L1758) unconditionally returns `Err("no translation for \`intrinsic spawn\`".into())`, pinned in [`mir2rs/tests/refuse.rs:41-44`](/mir2rs/tests/refuse.rs#L41-L44) and [`docs/mir2rs.md:202`](/docs/mir2rs.md).
- `mir2rs` and [`mir2rs-rt/src/rt.rs:1278-1300`](/mir2rs-rt/src/rt.rs#L1278-L1300) already lower atomics, futexes, and `Send`/`Sync` opaque handles.
- [`mir2rs/src/emit.rs:174`](/mir2rs/src/emit.rs#L174) refuses thread-locals with a `Drop` impl (`"no translation for a thread local with a drop, which a thread of Rust's wouldn't run"`), which must be checked against whatever TLS Rattle's `std::thread` uses.

Implementation steps:

1. **Audit Rattle `std::thread` / `Intrinsic::Spawn` MIR contract and TLS interaction:**
   - Inspect `Intrinsic::Spawn` operand types, return/error contract (fallible OS thread creation vs join handle), closure/context pointer ownership, and whether Rattle's `std::thread` touches any thread-locals with destructors ([`mir2rs/src/emit.rs:174`](/mir2rs/src/emit.rs#L174)) or futex helpers ([`mir2rs-rt/src/rt.rs:1278-1300`](/mir2rs-rt/src/rt.rs#L1278-L1300)).
   - If Rattle's `std::thread` relies on per-thread cleanup hooks, wire them cleanly inside `mir2rs-rt`'s spawned-thread entry point while keeping arbitrary Rust-host-thread TLS destructors fail-closed unless sound.
2. **Implement `rt::spawn` in `mir2rs-rt` and lower `Intrinsic::Spawn` in `mir2rs`:**
   - Add a `mir2rs-rt` helper wrapping `std::thread::Builder::new().spawn(...)` (handling spawn failure via Rattle's exact `Intrinsic::Spawn` return contract and executing the worker thunk inside an `extern "C"` no-unwind guard so any unexpected panic inside a spawned worker aborts the process rather than unwinding past MIR frames or leaving joiners hung).
   - Lower `Intrinsic::Spawn` in [`mir2rs/src/body.rs:1758`](/mir2rs/src/body.rs#L1758), ensuring `EffectFlags::MAY_BLOCK` / `MAY_ALLOC` propagate accurately through `rattle-lower`.
   - On `wasm32` (and any target without OS threads), emit a compile-time `compile_error!` or fail closed at target check rather than panicking at runtime.
3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged (`std::thread` and crate MIR are proved by Rattle on 64-bit).
   - **Tested only:**
     - Add a multi-threaded Rattle fixture exercising `std::thread::spawn` + `join` + atomic/futex synchronization and parallel fan-out/fan-in across 1, 2, 4, and 8 threads, verifying deterministic output parity against Rattle's interpreter.
     - Verify under ThreadSanitizer (TSan) on Linux, Miri (where supported by `std::thread`), and cross-target `cargo check` confirming `wasm32` fails closed cleanly at compile time on crates that use `Intrinsic::Spawn` while non-spawning `wasm32` crates stay unaffected.
     - Update [`mir2rs/tests/refuse.rs`](/mir2rs/tests/refuse.rs) and [`docs/mir2rs.md`](/docs/mir2rs.md) and run `just fix` + `nix develop --command quest gate just ci`.

## Closes

- [mir2rs: support std::thread / scoped worker pools (lift intrinsic spawn refusal)](https://github.com/kixel-ai/snek/issues/933)

## Related

- [mir2rs: support thread spawning (intrinsic spawn) and unwind-safe callbacks for parallel Rust crates (klaw)](https://github.com/kixel-ai/snek/issues/949) - duplicate for `Intrinsic::Spawn` (MIR unwinding remains wontfix)
- [Push mir2rs and mir2rs-rt SIMD lowering, dispatch, and runtime primitives to hardware limits](/quest/m23/mir2rs-simd-dispatch-and-runtime-limits.md) - upgrades non-Linux futexes in `mir2rs-rt` used by spawned threads on macOS/Windows
- [Port mir2rs to proven native Rattle (preserving crates.io publication)](/quest/m24/rattle-mir2rs.md) - native Rattle `mir2rs` carries forward `Intrinsic::Spawn` lowering

## Hosts

- linux - runs multi-thread parity, TSan, Miri, wasm32 compile-fail check, and `just ci`
- macos - verifies spawned threads and futex synchronization on Apple Silicon
- windows - verifies spawned threads on Windows
- x86_64
- aarch64
