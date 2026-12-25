# [M] Enforce snek-ffi ownership invariants in IR and add cross-language adversarial ASan suite

## Goal

Enforce all `snek-ffi` ownership, borrow-lifetime, and explicit-copy legality rules once in [`snek-ffi/src/ir.rs`](/snek-ffi/src/ir.rs) and verify every language backend (`c`, `cpp`, `go`, `python`, and upcoming targets) against one shared adversarial safety test matrix under AddressSanitizer/UBSan.

Non-goals: adding new target languages (Swift, Kotlin, Node, React Native each adopt the shared matrix in their own quests).

## Plan

- **Single validated FFI IR pass ([`snek-ffi/src/ir.rs`](/snek-ffi/src/ir.rs), [`snek-ffi/src/collect.rs`](/snek-ffi/src/collect.rs)):**
  - Audit every ad-hoc shape/borrow refusal currently duplicated across `c`, `cpp`, `go`, and `python` emitters (escaping borrows, optional borrows of plain values in results/fields, non-`Send`/`Sync` crossings, aliasing `&mut`, opaque `Copy` equality/hashing requirements) and enforce them once during IR construction with clear named refusals and unit tests.
- **Shared cross-language adversarial suite (`snek-ffi/replay/`, `snek-ffi/python/`):**
  - Unify and expand the existing C/C++ planted leak/double-free checks into one documented adversarial checklist executed by every enabled language backend (`c`, `cpp`, `go`, `python`) under ASan/UBSan:
    - use-after-move and use-after-drop of owned handles;
    - checked borrow (`ref<T>` / `ref_mut<T>` / Python/Go borrow views) used after owner drop or move into a consuming call;
    - double-free and aliasing `&mut` borrow rejection;
    - opaque `Copy` value equality (`==`) and hashing consistency;
    - explicit-copy boundary check (zero unintended copies on pass-through handles/buffers).
  - Verify each negative case actually fails when its corresponding guard is broken (matching the repo's planted-mistake standard).

## Related

- [Prove the runtime of snek ffi](/quest/m13/ffi-runtime.md) - proven runtime handle/borrow checks exercised by this suite
- [One library of several crates, with snek ffi](/quest/m13/rattle-ir-and-ffi-core.md) - multi-crate C/C++ library target
- [Kotlin by snek ffi](/quest/m13/ffi-python-and-kotlin.md) - adopts the shared adversarial suite
- [Swift by snek ffi](/quest/m13/ffi-swift-and-go.md) - adopts the shared adversarial suite
- [Node and React Native by snek ffi](/quest/m13/ffi-node-and-react-native.md) - adopts the shared adversarial suite
