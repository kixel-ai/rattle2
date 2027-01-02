# [M] Port mir2llvm-tv SMT translation validator to native Rattle

## Goal

Port [`mir2llvm-tv`](/mir2llvm-tv/src) (18,911 prod LOC: LLVM IR parser, MIR/LLVM lockstep symbolic evaluator, term/rope/bitvector/memory/provenance model, SMT-LIB2 question generator, parallel `z3`/`bitwuzla` solver racer, C/JNI/web boundary checkers, and fail-closed coverage checker) into native Rattle (`rattle/mir2llvm_tv`), achieving 100% verdict parity and negative-control parity against Rust `mir2llvm-tv` across every covered crate, target, and mutation test.

Non-goals: deleting Rust `mir2llvm-tv` yet (kept until Wave 5 cutover), linking `libz3` or `libbitwuzla` via C++ FFI (keep the clean SMT-LIB2 subprocess racer), or expanding validation past `-O0` LLVM IR (Alive2 remains No-Go per [`quest/m12/README.md`](/quest/m12/README.md)).

## Plan

Verified baseline on `main`:
- [`mir2llvm-tv/src`](/mir2llvm-tv/src) has 25 prod files (18,911 LOC) + 13 test files (4,024 LOC), depending only on `snek-manifest`, `mir2llvm`, `rattle-ir`, `rattle-lower`, and `toml` — and talks to `z3` and `bitwuzla` strictly over stdin/stdout SMT-LIB2 pipes ([`mir2llvm-tv/src/smt.rs`](/mir2llvm-tv/src/smt.rs)).
- Splitting the pure symbolic engine (`rattle/mir2llvm_tv_core`, zero-syscall `specs/Allows.antt`) from the thin parallel `z3`/`bitwuzla` subprocess racer (`rattle/mir2llvm_tv`) keeps the entire checker core formally proved panic-free and memory-safe.

Implementation steps:

1. **Port the pure symbolic validation core (`rattle/mir2llvm_tv_core`, zero-syscall `Allows.antt`):**
   - Port `bits`, `form`, `layout`, `rope`, `term`, `validity`, `llvm` (LLVM IR parser), `source` (MIR symbolic evaluator), `target` (LLVM IR symbolic evaluator), `walk`, `lockstep` (including conditional pointer provenance across joins, selects, and loops from PR [`#915`](https://github.com/kixel-ai/snek/pull/915)), `module`, `subject`, `verdict`, `coverage`, and SMT-LIB2 `Question::script` emission.
   - Preserve independent allowlists, C/JNI/web boundary checks, 32-bit `wasm32` `repr.valid` & trap refinement checks, float operator/NaN checks, and raw-pointer atomic fetch checks.
2. **Port parallel solver racer, CLI, and planted-bug negative controls (`rattle/mir2llvm_tv`):**
   - Port parallel `z3` + `bitwuzla` racing with `Child::wait_timeout` and clean kill-on-winner/timeout teardown using portable `std::process::Command` + `std::thread`, plus `mir2llvm-tv --check-coverage` and `snek tv` library entrypoints.
   - Port the full negative-control and boundary-fault test suites (`mir2llvm-tv/tests/controls.rs`, `mir2llvm-tv/tests/terms.rs`, C/JNI/web boundary faults, conditional provenance faults, and `wasm32` overflow/trap faults) directly into `rattle/mir2llvm_tv` (runnable via `snek test --native` / `snek tv --self-test` / `just tv-controls`) so deleting Rust `mir2llvm-tv/` in Wave 5 keeps every planted-bug rejection test running permanently in CI per `AGENTS.md`.
3. **Differential & negative-control verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** `rattle/mir2llvm_tv_core` proves panic-free, memory-safe, and syscall-free; `rattle/mir2llvm_tv` proves conditional on `calls_with_children` external runtime axioms.
   - **Tested only:**
     - Run all negative controls (`mir2llvm-tv/tests/controls.rs`, `terms.rs`, C/JNI/web boundary faults, provenance faults, `wasm32` overflow/trap faults) and verify `rattle/mir2llvm_tv` refutes every planted bug that Rust `mir2llvm-tv` refutes.
     - Run full `mir2llvm-tv --check-coverage` across all covered permanent crates and representative targets (`x86_64-linux`, `aarch64-linux`, `wasm32`, multi-CGU, feature profiles) comparing verdicts and wall-clock time against Rust `mir2llvm-tv`.
     - Run `just fix`, `just docs`, and `nix develop --command quest gate just ci`.

## Required

- [Port mir2llvm pure MIR-to-LLVM IR emitter to proven native Rattle](/quest/m24/rattle-mir2llvm-core.md) - provides `rattle/mir2llvm_ir`
- [Expand mir2llvm hosted runtime syscall parity and portable Command on Linux and macOS](/quest/m24/hosted-syscall-parity-and-portable-command.md) - provides portable `Command` + `wait_timeout` for racing `z3` and `bitwuzla`

## Related

- [Wire rs, c, js, ffi, tv, release, build, run, and test into native-Rattle snek](/quest/m24/rattle-snek-cli-backends-and-test.md) - exposes `rattle/mir2llvm_tv` via `snek tv`

## Hosts

- linux - proves `rattle/mir2llvm_tv_core` + `rattle/mir2llvm_tv`, runs full coverage + negative controls against `z3`/`bitwuzla`, and runs `just ci`
- x86_64
- aarch64
