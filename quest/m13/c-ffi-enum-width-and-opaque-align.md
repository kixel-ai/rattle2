# [M] Fix C/C++/Go/Swift FFI enum width and align-16 opaque struct ABI

## Goal

Guarantee a fixed 32-bit signed ABI for exported C enums and data-enum tags regardless of compiler flags (`-fshort-enums`, MSVC vs GCC/Clang signedness), eliminate the silent `align.clamp(1, 8)` layout corruption for `Copy` opaque types aligned past 8 bytes across `snek-ffi`, and fix the missing `_MSVC_LANG` check in generated C headers so MSVC C++ callers get `[[nodiscard]]`.

Non-goals: adding `align > 8` pass-by-value aggregates to `mir2llvm`'s C ABI (which intentionally caps C value alignment at 8 in [`mir2llvm/src/abi.rs`](/mir2llvm/src/abi.rs), line 10), changing `snek_u128` wire alignment (already verified 8-byte aligned on both C and Rattle sides), or modifying `Kept` borrow lowering (owned by [`ffi-kept-borrows-c-family.md`](/quest/m13/ffi-kept-borrows-c-family.md)).

## Plan

### Verified defects

1. **Implementation-defined C `enum` width/signedness vs Rattle's `#[repr(i32)]`:**
   - [`snek-ffi/src/rattle/types.rs`](/snek-ffi/src/rattle/types.rs) (lines 556 and 598) lays out bare enums and data-enum tags as `#[repr(i32)]` (strictly 4 bytes, signed).
   - [`snek-ffi/src/header.rs`](/snek-ffi/src/header.rs) (lines 207 and 311) emits plain C `typedef enum NAME { ... } NAME;` and `typedef enum NAME_tag { ... } NAME_tag;` — unlike `snek_status` in [`snek-ffi/include/snek/std.h`](/snek-ffi/include/snek/std.h) (line 34), which uses `typedef int32_t snek_status;`.
   - Under `-fshort-enums` (default on ARM EABI / embedded toolchains and optional in GCC/Clang callers), `sizeof(NAME)` shrinks to 1 or 2 bytes instead of 4, shifting every subsequent field in structs and tagged unions and causing 4-byte stack overwrites when Rattle writes through `NAME *out`. Even without `-fshort-enums`, GCC/Clang choose `unsigned int` for non-negative enumerators while MSVC chooses `int`, diverging on signedness/conversion warnings in C++.
2. **Silent clamping of `Opaque` `Copy` structs with `align > 8`:**
   - [`mir2rs/src/api.rs`](/mir2rs/src/api.rs) reports true `(size, align)` (e.g., `(16, 16)` for an opaque `Copy` struct wrapping `u128`, `Simd`, or `#[repr(align(16))]`).
   - [`snek-ffi/src/collect.rs`](/snek-ffi/src/collect.rs) (lines 252–253) records `Opaque { size, align }` unchecked, while `is_object()` (lines 1252–1257) only promotes `!it.is_copy` opaque types to heap handles.
   - [`snek-ffi/src/ir.rs`](/snek-ffi/src/ir.rs) (line 271, `Opaque::unit`) silently executes `self.align.clamp(1, 8)`:
     - [`snek-ffi/src/header.rs`](/snek-ffi/src/header.rs) (line 276) emits `uint64_t opaque[2]` (alignment 8 instead of 16).
     - [`snek-ffi/src/rattle/types.rs`](/snek-ffi/src/rattle/types.rs) (lines 275 and 303) miscomputes `align()` as 8 and enum tag padding `pad()` as `MaybeUninit<u32>` (4 bytes) instead of 12 bytes, while emitting `[u64; 2]` in `[c.values]` which [`mir2llvm/src/crossing.rs`](/mir2llvm/src/crossing.rs) (line 345, `check_numbers`) rejects as an ABI mismatch (`aligned to 16, and not those of [u64; 2]`).
3. **Missing `_MSVC_LANG` guard for `[[nodiscard]]` in generated C headers:**
   - [`snek-ffi/src/header.rs`](/snek-ffi/src/header.rs) (line 46) guards `[[nodiscard]]` with `(defined(__cplusplus) && __cplusplus >= 201703L)`, omitting `_MSVC_LANG` (unlike [`snek-ffi/include/snek/std.hpp`](/snek-ffi/include/snek/std.hpp), line 7). On MSVC C++ without `/Zc:__cplusplus`, `__cplusplus` stays `199711L`, silently dropping `[[nodiscard]]`.

### Implementation

Do not implement the two ABI/ownership policy changes below until both `## Waiting` choices are resolved by the maintainer; implement the chosen branch for each:

- **Fixed-width 32-bit C enums across C, C++, Go, and Swift ([`snek-ffi/src/header.rs`](/snek-ffi/src/header.rs), [`snek-ffi/src/cpp.rs`](/snek-ffi/src/cpp.rs), [`snek-ffi/src/go.rs`](/snek-ffi/src/go.rs), [`snek-ffi/src/swift.rs`](/snek-ffi/src/swift.rs)):**
  - Conditional on the first `## Waiting` decision:
    - If **typed `enum NAME : int32_t` with C11 fallback** is chosen: emit `typedef enum NAME : int32_t { ... } NAME;` when C++ / C23 / Clang fixed-underlying-type support is available, and `typedef int32_t NAME; enum { ... };` in C11 fallback.
    - If **unconditional `typedef int32_t NAME; enum { ... };`** is chosen: emit that form across all C standards (matching `snek_status` in `std.h`).
  - In either case, emit `_Static_assert(sizeof(NAME) == 4, ...)` (C11+) / `static_assert` (C++), and update C++ (`cpp.rs`), cgo (`go.rs`), and Swift Clang-importer (`swift.rs`) type conversions against the chosen header typedefs (adjusting any `C.enum_foo` vs `C.foo` cgo references if needed).
- **Eliminate silent `align > 8` opaque clamping ([`snek-ffi/src/collect.rs`](/snek-ffi/src/collect.rs), [`snek-ffi/src/ir.rs`](/snek-ffi/src/ir.rs)):**
  - Conditional on the second `## Waiting` decision:
    - If **promote to heap handles** is chosen: update `collect.rs::is_object` so opaque `Copy` types with `align > 8` are treated as heap handles (keeping `mir2llvm/src/abi.rs`'s max-align-8 C ABI invariant intact).
    - If **refuse** is chosen: return a clear diagnostic naming the type and alignment in `collect.rs` when an opaque `Copy` type has `align > 8`.
  - In either case, remove `.clamp(1, 8)` in [`snek-ffi/src/ir.rs`](/snek-ffi/src/ir.rs) (line 271) and fail closed (`Result` / explicit refusal) if any `Opaque` with `align > 8` or non-power-of-two alignment ever reaches `Opaque::unit`.
- **MSVC `[[nodiscard]]` macro ([`snek-ffi/src/header.rs`](/snek-ffi/src/header.rs), line 46):**
  - Update the preprocessor guard to check `(defined(_MSVC_LANG) && _MSVC_LANG >= 201703L)` alongside `__cplusplus >= 201703L` and `__STDC_VERSION__ >= 202311L`.
- **Tests:**
  - Add a C/C++ compile-and-run test compiling generated headers with `-fshort-enums` (and `-std=c11`, `-std=c23`, `-std=c++23`), verifying `sizeof(enum)` == 4 and struct/data-enum round-trip parity against Rattle's interpreter.
  - Add a `snek-ffi` unit test with an opaque `Copy` struct containing `u128` / `#[repr(align(16))]` verifying no silent `.clamp(1, 8)` occurs (either promoted cleanly to handle or refused with a named error, and `mir2llvm` crossing checks pass).
  - Add a header unit test asserting `_MSVC_LANG >= 201703L` appears in the generated nodiscard guard.
- **Proven vs tested:** Rattle proves 64-bit MIR; `snek-ffi` header/wrapper generators, `mir2llvm` crossing checks, and C/C++/Go/Swift compilers are **tested** only.

## Waiting

- Maintainer: How should generated C headers enforce 32-bit width on exported enums and data-enum tags?
  - Typed `enum NAME : int32_t` in C++/C23/Clang with `typedef int32_t NAME; enum { ... };` fallback in C11 (Recommended) - preserves C23/C++/Clang `-Wswitch` diagnostics while keeping strict 4-byte ABI under GCC `-fshort-enums` in C11
  - Unconditional `typedef int32_t NAME; enum { ... };` across all C standards - matches `snek_status` in `std.h` with zero preprocessor branching, but loses C23/Clang enum type checking for C callers
- Maintainer: How should `snek-ffi` handle `Copy` opaque types with alignment > 8 bytes (e.g., wrapping `u128` or `Simd`)?
  - Promote them to heap handles in `snek-ffi/src/collect.rs::is_object` and refuse `align > 8` in `Opaque::unit` (Recommended) - keeps such types exportable without relaxing `mir2llvm`'s max-align-8 C ABI invariant
  - Refuse `Copy` opaque types with `align > 8` in `snek-ffi/src/collect.rs` with a diagnostic - forces crate authors to remove `Copy` or wrap them, making heap allocation explicit at the Rattle API surface

## Related

- [Generalize proven Kept borrows to C, C++, Go, and Swift (and fix C None doc)](/quest/m13/ffi-kept-borrows-c-family.md) - edits the same `snek-ffi` C/C++/Go/Swift generators
- [Zero-copy safe-ABI types (&[T; N], scalar &mut, NonZero/Range)](/quest/m13/safe-abi-ergonomics.md) - extends `snek-ffi/src/collect.rs` and `header.rs` type lowering

## Hosts

- linux - runs `snek-ffi` unit tests, C/C++ `-fshort-enums` compilation, Go/Swift tests, and `just ci`
- macos - `mini`, for Apple Clang and Swift importer verification
