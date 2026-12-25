# Purge redundant tests, mutant runners, and bloated fixtures

## Goal

Cut roughly half of `rattle2`'s test and fixture LoC (468.6k LoC across 1,379 files) and CI wall/CPU time (274.3 task-wall hours / 461.3 CPU-hours per 4 days across the fleet) while keeping or improving translator and proof soundness signal: Rattle MIR proofs, `just parity`, dual `*.rt` drivers, boundary/refusal tests (`refuse.rs`), ASan/TSan/Miri, and `klaw` multi-endpoint liveness.

Non-goals: weakening Rattle's 64-bit MIR proofs, deleting `parity/` harnesses before crate graduation, or duplicating work already tracked in [`quest/m9/velocity/`](/quest/m9/velocity/README.md), [`delete-wasm2lean`](/quest/m12/delete-wasm2lean.md), [`delete-rust2`](/quest/m14/delete-rust2.md), or open PRs ([`#294`](https://github.com/kixel-ai/rattle2/pull/294), [`#296`](https://github.com/kixel-ai/rattle2/pull/296), [`#297`](https://github.com/kixel-ai/rattle2/pull/297)).

## Plan

Five independently landable quests execute in parallel with zero cross-quest blockers:

- **Delete mutant/planted runners and fault hooks:** remove every `planted` / `bugs.py` CI gate, `plant!`/`Mistake` hook, and mutant runner across `mir2rs`, `mir2js`, `mir2llvm`, `rattle-ir`, `snek`, `snek-ffi`, `ffi`, `cpython_bytes`, and `mir2wasm`, and drop the mutant-runner clause from [`AGENTS.md`](/AGENTS.md).
- **Single target-tagged minimal fixtures:** replace Cartesian `mir/cases.txt` + `mir/*_cases.txt` + verbatim `moq.txt`/`kodecs.txt` copies + duplicate `generated/*/tests/{moq,kodecs}.rs` replays with one compact target-tagged fixture per crate (`<fn> <hex> [<oracle_answer>]`) verified against Rattle's interpreter during `just mir`.
- **Narrow cross-target and heavy-loop execution:** execute `wasm32` (`wasmtime`) and `armv7` (`qemu-arm`) on ~11 representative translator-coverage and 32-bit-shipping crates while compile-checking all remaining crates, run heavy random/`klaw` simulation loops at compact smoke counts on unoptimized `debug`/emulators via an explicit `snek` env var while keeping full counts on `release`, ASan, and all SIMD targets, drop duplicate `release` doctests, and fix `verdict.rs::has_example` for non-Rust fences.
- **CI compile & FFI matrix cleanup:** slim `mir2rs/src/test/simd.rs` in place (cutting its ~6,700 `-O3` monomorphizations while keeping cross-target runtime execution intact), pin and cache legacy `[tests.ffi]` until `m14` deletes `rust2`, narrow `snek-ffi/python/test.sh` and `snek-ffi/libraries.sh` overlap, and delete orphaned `rattle/wasm/tests/random_modules.py`.
- **Trim repetitive generated-crate unit tests:** delete trivial Rattle-redundant `safe.rs` wrappers and table-drive copy-pasted protocol unit tests across `qmux`, `moq_session`, `moq_ietf_session`, `moq_origin`, and `moq_reconnect` while preserving every bug-catching regression test, `klaw` model, and `parity/` harness.

**Explicit trust base:** Rattle proves the MIR (64-bit `core`/`alloc`) for all proven crates. `mir2rs`, `mir2js`, `mir2llvm`, `snek-ffi`, `just parity`, differential replay tests, sanitizers, and `klaw` models are **tested** only, never claimed proved.
