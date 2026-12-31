# [S] Close high-risk fuzzing blind spots in snek-ffi-fuzz

## Goal

Close the generator, adversarial-input, and TV blind spots in [`snek-ffi-fuzz`](/snek-ffi-fuzz) that hid C++ callback zero-fabrication UB, Python unaligned `memoryview` aborts, and Python `int`-subclass exception corruption during the read-only bug hunt:

1. **Generate missing FFI API shapes ([`snek-ffi-fuzz/src/{generate,model,language}.rs`](/snek-ffi-fuzz/src)):**
   - Add `Type::Closure` callbacks (including throwing/error-returning callbacks), opaque `Copy` `Record`s (`[c.values]`), `[T; N]` arrays, `Result<T, E>` in parameters/structs, and nested `Option<Option<T>>` / `Option<()>`.
2. **Add adversarial boundary inputs:**
   - Exercise unaligned typed `memoryview`, Python `int` subclasses, non-finite floats, edge integer/slice lengths, and detached/resizable JS `ArrayBuffer`s across generated callers.
3. **Validate generated `_py`, `_kt`, and `_node` glue crates with `mir2llvm-tv` ([`snek-ffi-fuzz/src/check.rs`](/snek-ffi-fuzz/src/check.rs#L274)):**
   - Extend TV validation beyond `Caller::C` and `Web` to cover generated `_py`, `_kt`, and `_node` glue crates (gating unmodeled host glue cleanly rather than skipping the entire glue crate), and update `snek-ffi-fuzz/run.sh --test` planted-bug controls for each newly generated construct.

Non-goals: multi-threaded stress harnesses inside the fast `just ci` gate.

## Plan

Decided 2026-12-31 (orchestrator, `/quest-plan` read-only bug hunt):
- ✅ Keep `snek-ffi-fuzz` expansion as a ready `[S]` quest separate from `mir2llvm-fuzz` while landing the concrete C++/Python/Kotlin/Node bug fixes immediately in [`/quest/m13/fix-ffi-cpp-python-kotlin-node-ts-and-pack-bugs.md`](/quest/m13/fix-ffi-cpp-python-kotlin-node-ts-and-pack-bugs.md).

1. Extend `snek-ffi-fuzz/src/{generate,model,language}.rs` with callbacks, opaque `Copy` records, `[T; N]` arrays, `Result<T, E>` params/fields, nested `Option`s, and adversarial boundary inputs.
2. Enable `mir2llvm-tv` validation on generated `_py`, `_kt`, and `_node` glue crates in `snek-ffi-fuzz/src/check.rs`, update `snek-ffi-fuzz/run.sh --test` planted-bug controls, and keep `just ci`'s fixed-seed run fast and deterministic.

## Waiting

- moq-dev/moq: [`#13782`](https://github.com/moq-dev/moq/issues/13782) or [`#15067`](https://github.com/moq-dev/moq/issues/15067) must enter active `snek ffi` integration before this Tier-3 seven-language fuzzing quest starts.

## Related

- [`/quest/m12/expand-mir2llvm-fuzz-coverage.md`](/quest/m12/expand-mir2llvm-fuzz-coverage.md) - unblocked `mir2llvm-fuzz` counterpart
- [`/quest/m13/fix-ffi-cpp-python-kotlin-node-ts-and-pack-bugs.md`](/quest/m13/fix-ffi-cpp-python-kotlin-node-ts-and-pack-bugs.md) - concrete C++/Python/Kotlin/Node bug fixes uncovered during audit
