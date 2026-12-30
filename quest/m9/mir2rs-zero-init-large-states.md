# [S] Support safe in-place zeroed heap construction of large exported states in mir2rs

## Goal

Close [#713](https://github.com/kixel-ai/snek/issues/713) so `mir2rs` provides safe, opt-in in-place zero-initialized heap constructors (`Box<T>` and `Vec<T>`) for large exported `Copy` data-only structs (such as `kodecs-aac`'s 205 KiB `State` and `kodecs-aec`'s 42–100 KiB `Aligner`/`Path`/`Render` objects) whose all-zero bit pattern satisfies Rattle invariants — preventing 256 KiB worker stack overflows at `opt-level=0` and avoiding 180+ KB static templates in `wasm32` binaries.

Non-goals: allowing zero-initialization on types whose all-zero bit pattern can violate Rust or Rattle invariants (`NonZero`, enums without a zero discriminant, references, pointers, opaque handles with `Drop` or `UnsafeCell`), or exposing `unsafe` traits to Rust callers.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h PR audit):
- ✅ Add first-class, fail-closed zeroed heap construction in `mir2rs` for eligible exported `Copy` structs (`#713`) so `kodecs-aac` and `kodecs-aec` can drop fragile build-script `Zeroable` text patching against generated struct names (rejected: leaving downstream crates to patch generated `.rs` files in `build.rs`).

Implementation steps:

1. **Fail-closed eligibility check (all-zero validity + layout safety):**
   - Recursively verify that an opted-in exported type (configured via `[rs]` manifest opt-in or derived for eligible exported `Copy` structs, respecting strict `snek-manifest` validation) is composed solely of all-zero-valid primitives (`u8`..`u128`, `i8`..`i128`, `usize`/`isize`, `f32`/`f64`, `bool`), fixed-size arrays thereof, and nested structs/tuples meeting the same rule, with no `NonZero`, no references/pointers, no `Drop`, no `UnsafeCell`, no non-zero-discriminant enums, and no Rattle type invariants that reject all-zeros (require a proven zero witness / Rattle `Zeroable` marker or explicit zero-value constructor check so Rattle invariants on private fields cannot be bypassed!).
   - Refuse any ineligible type loudly by name at translation time (`snek rs emit` / `mir2rs::build()`).
2. **In-place zeroed heap constructors (`zeroed_box() -> Box<Self>`, `zeroed_vec(len: usize) -> Vec<Self>`):**
   - Emit safe `zeroed_box()` (using `alloc::alloc::alloc_zeroed` with proper layout/OOM handling and ZST guard, returning `Box<Self>` without materializing `Self` on the stack even at `opt-level=0`) and `zeroed_vec(len: usize)` (zero-allocated directly on the heap, returning `Vec<Self>`).
   - Ensure no large static template is emitted into `.rodata` (preserving `wasm32` size).
   - Track generated zero-init constructors in `snek-semver` and document in [`docs/mir2rs.md`](/docs/mir2rs.md).
3. **Verification (proven vs tested):**
   - **Proven:** unchanged 64-bit Rattle MIR proofs (and any zero-validity witness proved in Rattle).
   - **Tested only:** test a large (>512 KiB) exported struct on a 256 KiB worker thread stack in debug mode (`opt-level=0`) confirming zero stack overflow, verify negative refusal tests for `NonZero`, non-zero-tag enums, private-invariant structs, and `Drop` types, and run **Miri** (host, `i686`, `s390x`), `wasm32`, and `just ci`.

## Closes

- [mir2rs: support safe in-place zeroed heap construction of large exported states](https://github.com/kixel-ai/snek/issues/713)

## Related

- [`kixel-ai/rattle#94`](https://github.com/kixel-ai/rattle/issues/94) - Rattle-side `Zeroable` / zeroed allocation support
