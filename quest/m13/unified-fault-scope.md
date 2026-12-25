# [M] Unify all planted-bug harnesses onto one in-process FaultScope in rattle-ir

## Goal

Replace the fragmented compiler and FFI planted-bug harnesses (`MIR2RS_PLANTED` env var, `mir2llvm::Mistake`, `mir2rs/tests/planted.py`, `snek/src/tester/mistakes.rs`, `mir2js/tests/planted.py`, `snek-ffi/planted.sh`, `snek-ffi/python/planted.sh`, and `ffi/planted.sh`) with one thread-local `FaultScope` + `fault!()` macro in [`rattle-ir`](/rattle-ir) driven in-process by Rust tests (`cargo nextest`), deleting `snek/src/tester/mistakes.rs` and eliminating cold-CI nested-build timeouts ([#280](https://github.com/kixel-ai/rattle2/issues/280)).

Non-goals: changing Rattle-source proof-refusal mutation scripts that edit `.rt` files to test Rattle's compiler (`rattle/cpython_bytes/bugs.py`, `rattle/mir2wasm/bugs.py`, `snek/planted.py --rattle`).

## Plan

Decided 2026-12-25: ✅ unify all compiler and FFI planted-bug mechanisms onto one thread-local `FaultScope` in `rattle-ir` (zero-cost when `--features faults` is off; safe under parallel `cargo nextest` threads) while keeping thin separate backend crates (rejected: keeping 11 fragmented env-var/enum/Python/shell planted harnesses).

- **Thread-local `FaultScope` in [`rattle-ir/src/planted.rs`](/rattle-ir/src/planted.rs):**
  - Replace `MIR2RS_PLANTED` global `LazyLock<Option<String>>` (and [`mir2llvm/src/lib.rs`](/mir2llvm/src/lib.rs)'s separate `enum Mistake` + `planted!`) with `rattle_ir::faults::with_fault(id, || ...)` backed by a `thread_local! Cell<Option<&'static str>>` guard and a single `fault!(right, "id" => wrong)` macro compiled away when `feature = "faults"` is disabled.
  - Maintain a typed registry of fault descriptors (`FaultSpec { id, crate_name, expected_failure }`) checked for duplicate IDs and stale/no-op faults (refusing any fault whose emitted output is byte-identical to clean emission).
- **In-process Rust mutation runners:**
  - Migrate `mir2rs/tests/planted.txt` + `planted.py`, `mir2js/tests/planted.py`, `mir2llvm`'s planted checks, and `snek-ffi/planted.sh` + `snek-ffi/python/planted.sh` to in-process Rust integration tests (`--features faults`) that emit clean vs faulted artifacts directly via `with_fault` (never spawning nested `cargo build` + `snek test --mistakes` subprocesses under wall-clock timers, fixing [#280](https://github.com/kixel-ai/rattle2/issues/280)).
  - Delete [`snek/src/tester/mistakes.rs`](/snek/src/tester/mistakes.rs), `--mistakes` CLI plumbing in `snek/src/tester.rs`, `mir2rs/tests/planted.py`, `mir2js/tests/planted.py`, `snek-ffi/planted.sh`, and `snek-ffi/python/planted.sh` (updating [`quest.toml`](/quest.toml) and [`justfile`](/justfile) accordingly).
- **Verification (tested, not proven):**
  - Verify every single previously covered planted fault ID in `mir2rs` (all 198 rows of `planted.txt`), `mir2llvm`, `mir2js`, and `snek-ffi` still fails with its expected error/oracle mismatch under the new `FaultScope` runner.
  - Run a cold `just ci` to confirm [#280](https://github.com/kixel-ai/rattle2/issues/280) no longer times out when competing with parallel gate builds.

## Closes

- [snek-ffi-planted fails in a cold just ci: its time limit counts the wait for another check's build](https://github.com/kixel-ai/rattle2/issues/280)

## Related

- [Lift ExportSchema and EffectTable into rattle-ir and sever snek-ffi from mir2rs](/quest/m13/rattle-ir-export-schema.md) - shared `rattle-ir` crate hosting `FaultScope`

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
