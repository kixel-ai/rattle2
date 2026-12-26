# [M] Generalize proven Kept borrows to C, C++, Go, and Swift (and fix C None doc)

## Goal

`snek ffi` supports handle types that retain a borrow of another handle (such as `boundary`'s `Reader` and `Slip`) across C, C++, Go, and Swift using [PR #427](https://github.com/kixel-ai/rattle2/pull/427)'s proven `Kept` borrow invariants in [`rattle/ffi_runtime`](/rattle/ffi_runtime), and fixes [#407](https://github.com/kixel-ai/rattle2/issues/407) in the generated C headers while regenerating the C glue crates.

Non-goals: supporting borrowed-handle structs inside `Option`/`Result` where C cannot represent them, or changing Rust `mir2rs` exports.

## Plan

Decided 2026-12-26:
- ✅ Generalize the proven `Kept` retained-borrow pattern from [Python's extension in Rattle](/quest/m13/ffi-glue-direct.md) to `snek ffi`'s C-family backends (`c`, `cpp`, `go`, `swift`) so borrowed-handle types are no longer refused outside Python, and fold [#407](https://github.com/kixel-ai/rattle2/issues/407)'s C header contract comment fix into the same glue-crate regeneration.

Implementation:
- **Runtime & generated C glue (`rattle/ffi_runtime`, `snek-ffi/src/{rattle.rs,collect.rs,header.rs,cpp.rs,go.rs,swift.rs}`):**
  - Expose `ffi_runtime`'s proven `Kept` / `Parts` retained-borrow primitives to `snek-ffi/src/rattle.rs` so generated `*_c` glue crates prove that every retained borrow keeps its lender pinned across calls, clones, and drops and drops the borrower before releasing the lender's retained-use count.
  - Lift the C/C++/Go/Swift refusal of borrowed-handle structs (`boundary`'s `Reader` and `Slip`) and update `snek-ffi/src/{header,cpp,go,swift}.rs` + `rattle/boundary/snek.toml`.
  - Fix [`snek-ffi/src/header.rs`](/snek-ffi/src/header.rs) (`#407`) to state explicitly that a `None` borrow has null `ptr`, null `node`, and `len == 0`, then regenerate and re-prove `boundary_c`, `lent_c`, `moq_wire_c`, `slab_c`, `rattle2_moq_c`, and `sessions_c` (`just mir --upload`).
- **Verification (proven vs tested):**
  - **Proven:** 64-bit Rattle MIR of `ffi_runtime` and every generated `*_c` glue crate (`Kept` retained-borrow and lender-ordering invariants). **Tested only:** `mir2llvm`, C/C++/Go/Swift headers/wrappers, and replay suites.
  - Replay `boundary`'s `Reader`/`Slip` calls and multi-threaded lender-free-while-borrowed races across C, C++, Go, and Swift with ASan, verify `snek-ffi/test.sh` and `snek-ffi/libraries.sh`, and run `just ci`.

## Required

- [Write Python's extension in Rattle](/quest/m13/ffi-glue-direct.md) - lands the proven `Kept` / `Parts` retained-borrow runtime pattern in `ffi_runtime`

## Closes

- [snek ffi: the C header says a null ptr is none, but a none also needs len 0](https://github.com/kixel-ai/rattle2/issues/407)

## Related

- [Kotlin by snek ffi](/quest/m13/ffi-python-and-kotlin.md) - reuses the same `ffi_runtime` `Kept` borrow rules for JNI
- [Node and React Native by snek ffi](/quest/m13/ffi-node-and-react-native.md) - reuses the same `ffi_runtime` `Kept` borrow rules for Node-API/JSI

## Hosts

- linux - proving `ffi_runtime` and regenerating/proving `*_c` glue crates requires `x86_64` Linux
- x86_64
- macos - `mini`, to verify Swift bindings
