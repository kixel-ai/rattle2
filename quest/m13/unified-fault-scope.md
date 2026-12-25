# [M] Unify compiler and FFI fault injection onto one FaultScope and runner

## Goal

Unify all compiler and FFI fault-injection sites (`MIR2RS_PLANTED` in `rattle-ir`/`mir2rs`/`mir2js`/`snek-ffi`, and `mir2llvm::Mistake`) onto one `rattle_ir::faults` macro (`FaultScope` thread-local for in-process emission/refusal tests, falling back to `RATTLE_FAULT` across subprocess builds), consolidate the separate Python and shell orchestration scripts (`mir2rs/tests/planted.py`, `mir2js/tests/planted.py`, `snek-ffi/planted.sh`, `snek-ffi/python/planted.sh`) into one cached Rust mutation runner preserving every compiled-artifact/sanitizer check, and fix cold-CI timeouts ([#280](https://github.com/kixel-ai/rattle2/issues/280)) by excluding Cargo build-lock waits from per-fault execution limits.

Non-goals: covering legacy `rust2-ffi` (`ffi/planted.sh`, which `sed`-edits `rust2` output and is deleted wholesale by [Remove rust2](/quest/m14/delete-rust2.md)), or changing Rattle-source proof-refusal mutation scripts that edit `.rt` files (`rattle/cpython_bytes/bugs.py`, `rattle/mir2wasm/bugs.py`, `snek/planted.py --rattle`).

## Plan

Decided 2026-12-25: ✅ unify all compiler and FFI planted-bug mechanisms onto one `rattle_ir::faults` facility and one cached Rust mutation runner while keeping thin separate backend crates (rejected: keeping fragmented env-var/enum/Python/shell harnesses).

- **Unified fault activation in [`rattle-ir/src/planted.rs`](/rattle-ir/src/planted.rs):**
  - Replace `MIR2RS_PLANTED` and [`mir2llvm/src/lib.rs`](/mir2llvm/src/lib.rs)'s separate `enum Mistake` + `planted!` macro with a single `fault!(right, "id" => wrong)` macro (compiled out when `feature = "faults"` is disabled) that checks a thread-local `FaultScope` (`with_fault(id, || ...)`) first for fast parallel in-process emission, refusal, and unit tests under `cargo nextest`, and falls back to `RATTLE_FAULT` env lookup when a compiled-artifact runner invokes `mir2rs` or `snek-ffi` across a subprocess boundary.
  - Maintain a typed descriptor table checked for duplicate fault IDs and no-op faults (refusing any fault whose emitted artifact is byte-identical to clean emission).
- **One cached Rust mutation runner (preserving all compiled/sanitizer coverage & fixing [#280](https://github.com/kixel-ai/rattle2/issues/280)):**
  - Keep compiled-artifact execution (debug, ASan, TSan, Wasmtime, QEMU, C/C++/Go/Python under ASan) in **one** Rust runner extending [`snek/src/tester/mistakes.rs`](/snek/src/tester/mistakes.rs)'s pass cache and unchanged-output skipping—covering `mir2rs` (all 198 rows of `planted.txt`), `mir2llvm`, `mir2js`, and `snek-ffi` (C, C++, Go, Python) so zero runtime/sanitizer coverage is lost.
  - Run pure emission/refusal/leaf-analysis faults directly in-process via `with_fault` (zero subprocess overhead), and for compiled-artifact faults separate the build/Cargo-lock phase from the per-fault test-execution timeout so waiting on another gate's build lock never triggers a false timeout (closing [#280](https://github.com/kixel-ai/rattle2/issues/280)).
  - Delete `mir2rs/tests/planted.py`, `mir2js/tests/planted.py`, `snek-ffi/planted.sh`, and `snek-ffi/python/planted.sh`, updating [`quest.toml`](/quest.toml) and [`justfile`](/justfile).
- **Verification (tested, not proven):**
  - Verify every existing planted fault across `mir2rs` (`planted.txt`), `mir2llvm`, `mir2js`, and `snek-ffi` (C, C++, Go, Python, including `LeakSanitizer`, `heap-use-after-free`, `data race`, and `left == right` failures) still fails with its expected diagnostic under the unified runner.
  - Run a cold `just ci` with concurrent gate builds to confirm [#280](https://github.com/kixel-ai/rattle2/issues/280) no longer flakes.

## Closes

- [snek-ffi-planted fails in a cold just ci: its time limit counts the wait for another check's build](https://github.com/kixel-ai/rattle2/issues/280)

## Related

- [Lift ExportSchema and EffectTable into rattle-ir and sever snek-ffi from mir2rs](/quest/m13/rattle-ir-export-schema.md) - shared `rattle-ir` crate hosting `FaultScope`
- [Remove rust2, and say what it still holds](/quest/m14/delete-rust2.md) - deletes legacy `ffi/planted.sh`

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
