# [M] Harden mir2llvm C and JNI boundary validation under Facts::ALL

## Goal

Close verified memory-safety and LLVM-poison UB holes at the C and JNI entry boundaries of [`mir2llvm`](/mir2llvm) (`snek c` compiles with `Facts::ALL`, emitting `!range !1` on `bool` loads and `!nonnull !0` on reference/`NonNull` loads, yet `entering.rs` and `crossing/jni.rs` leave critical caller-supplied bit patterns unchecked):

1. **Unify `crossing/jni.rs` with `crossing.rs` entry validation:** stop `jni_export` ([`mir2llvm/src/crossing/jni.rs`](/mir2llvm/src/crossing/jni.rs)) from silently truncating `jlong` to `bool`, passing null/empty slices without `is_missing` or aligned non-null substitution, skipping `is_borrow_missing`, skipping `check_variants` on referenced targets, and skipping non-null/alignment checks on `%out`, buffer-addressed arguments, and non-optional references (and explicitly refuse `Type::Float(_)` / `Type::MaybeNan(_)` unless Kotlin buffer-framing support is explicitly added).
2. **Validate `bool`, `NonNull`/reference nullability, and slice-element bit validity in `entering.rs`:** extend [`mir2llvm/src/entering.rs`](/mir2llvm/src/entering.rs) so C/JNI values entering proven Rattle code under `Facts::ALL` cannot introduce invalid `bool` (`>= 2`), null non-optional references/`NonNull`/`Box`/`Lent::Pointer`, or slices `&[T]` whose element type `T` has invalid bit-patterns (`bool`, `NonNull`, enums).
3. **Tighten `[c.values]` and `snek c` CLI checks:** require `Copy`, `!Drop`, no `UnsafeCell`, and bit-validity (or full `entering.rs` validation) in `crossing.rs::check_numbers` (`[c.values]`), and fail closed in [`snek/src/c.rs`](/snek/src/c.rs) on multi-program `--python` symbol overwrites or silently ignored `c.sources`/`c.jni` options.

Non-goals: adding runtime alignment checks for every non-null C pointer on hot paths without measuring cost (note [`mir2llvm-tv-crossing-and-web-shims.md`](/quest/m12/mir2llvm-tv-crossing-and-web-shims.md) currently documents non-null pointer alignment as the C caller's contract — check alignment on slices/references where cheap or document explicitly and keep `mir2llvm-tv` synchronized!), changing `ffi_runtime` handle representations (owned by [`ffi-opaque-borrows-and-view-aliasing.md`](/quest/m13/ffi-opaque-borrows-and-view-aliasing.md)), or rewriting `mir2llvm`'s `Options`/`Target` API (owned by [`typed-mir2llvm-options-and-abi-guards.md`](/quest/m21/typed-mir2llvm-options-and-abi-guards.md)).

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan`, PR `#659`):
- ✅ Route `jni_export` through the exact same entry-validation IR builder as `c_export` (checking non-null/alignment on `%out` and buffer-addressed arguments, rejecting `Target::Wasm32`, and explicitly refusing `Type::Float(_)`/`Type::MaybeNan(_)` since Kotlin has no float JNI encoding today) rather than maintaining a parallel, weaker JNI parameter decoder in `crossing/jni.rs` (rejected: keeping JNI validation separate from C crossing validation; bitcasting `jlong` directly to float, which would misread buffer addresses as float bits).
- ✅ Validate `bool < 2` and non-null non-optional references/`NonNull`/`Lent::Pointer` unconditionally in `entering.rs`, AND refuse `&[T]` in `check_c` when `T` has invalid bit-patterns (`bool`, `NonNull`, enums) unless an explicit entry scan loop validates every element — eliminating silent LLVM poison under `Facts::ALL` (rejected: disabling `!range`/`!nonnull` under `Facts::ALL` globally, which penalizes internal proven Rattle loops; leaving C `bool = 2` as prose-only UB).
- ✅ Check alignment `(ptr & (align - 1)) == 0` on entering non-null references and non-empty slices (`align > 1`) in `entering.rs` too (a single bit-test branch per crossing call, updating [`mir2llvm-tv-crossing-and-web-shims.md`](/quest/m12/mir2llvm-tv-crossing-and-web-shims.md) in lockstep if already landed) so misaligned C pointers fail closed instead of causing UB (rejected: leaving non-null C pointer alignment unchecked).

Implementation steps:

1. **Fix `crossing/jni.rs` parameter decoding and unify entry guards ([`mir2llvm/src/crossing/jni.rs`](/mir2llvm/src/crossing/jni.rs), [`mir2llvm/src/crossing.rs`](/mir2llvm/src/crossing.rs)):**
   - Reject `Target::Wasm32` in `jni_export`/`jni_import`, and explicitly refuse `Type::Float(_)` and `Type::MaybeNan(_)` in `jni_export` (Kotlin's `snek-ffi/src/kotlin.rs` does not support floats yet, and non-integer JNI `jlong` arguments carry buffer addresses rather than raw float bits).
   - For `Type::Bool` in `jni_export`, check `icmp ugt i64 %raw, 1` -> `aborts_if` before `trunc` instead of silently truncating `2` to `false`.
   - Run `is_missing` + `aborts_if` AND empty-slice non-null aligned substitution (`inttoptr (i64 align to ptr)` when `raw == 0 && len == 0`) on JNI slice parameters.
   - Run `is_borrow_missing` on JNI borrow parameters (both `&Borrow` and by-value `Borrow`), `check_variants` + `bool`/non-null checks on referenced targets (`&T`/`&mut T`), and non-null + alignment checks on `%out` and non-optional reference arguments.
   - Replace magic `GetDirectBufferAddress` vtable index `230` with a named constant verified by a compile-time C/JNI header assertion in tests.

2. **Expand `entering.rs` and tighten `[c.values]` ([`mir2llvm/src/entering.rs`](/mir2llvm/src/entering.rs), [`mir2llvm/src/crossing.rs`](/mir2llvm/src/crossing.rs)):**
   - Extend `has_variant` / `check_variants` (rename to `needs_entry_check` / `check_entering`) to recursively check:
     - `Type::Bool`: load `i8`, abort if `icmp ugt i8 %b, 1`.
     - `Type::NonNull` / non-optional `&T` / `&mut T` / `Box` / `Lent::Pointer`: abort if `ptr == null` or `(ptrtoint ptr) & (align - 1) != 0` (when `align > 1`).
     - Non-empty slices: abort if `(ptrtoint ptr) & (align - 1) != 0` (when `align > 1`).
     - Slices `&[T]` where `T` itself needs entry checks (`bool`, `NonNull`, enums): refuse in `check_c` (or emit a bounded validation loop over `0..len` if any shipping crate exports `&[bool]` / `&[Enum]`, refusing otherwise).
     - `Lent::Pointer` / `Lent::Maybe` / `Lent::Borrow`: validate pointed-to enums/`bool`s when non-null.
   - Tighten `check_numbers` (`[c.values]`, `mir2llvm/src/crossing.rs:329-347`) to verify `Copy`, no `Drop`, no `UnsafeCell`, and either all-bit-patterns-valid or full `check_entering` on entry (refusing structs with `bool`/`NonNull`/enums/handles in `[c.values]` unless validated).
   - For crates whose exported functions use floats, check or assert default floating-point rounding/FTZ/DAZ mode (MXCSR/FPCR) at C/JNI boundary (or document/opt-in a boundary guard so DSP/audio hosts with FTZ/DAZ enabled cannot silently violate Rattle's float proofs).

3. **Fail closed on conflicting `snek c` CLI options ([`snek/src/c.rs`](/snek/src/c.rs), [`mir2llvm/src/library.rs`](/mir2llvm/src/library.rs)):**
   - In `snek/src/c.rs:133-182`, return an error (instead of `continue` or silent overwrite) if `> 1` program is passed with `--python`, if `c.sources` or extra `c.exports` are present alongside `--python`/`--node`, or if `c.jni` conflicts with `--python`/`--node`.
   - In `mir2llvm/src/library.rs:84`, check `BTreeSet::insert` / symbol map collisions and fail closed on duplicate export symbols.

4. **Verification (proven vs validated vs tested):**
   - **Proven:** Rattle's 64-bit MIR proofs are unchanged.
   - **Validated / Tested only:** Add negative C and JNI boundary tests (running under ASan and, where covered by [`mir2llvm-tv-crossing-and-web-shims.md`](/quest/m12/mir2llvm-tv-crossing-and-web-shims.md), `mir2llvm-tv`) confirming aborts/refusals for: (a) C struct with `bool = 2`, (b) null or misaligned `&T` / `&[u64]` / `%out`, (c) JNI empty slice `(0, 0)` (no UB) vs `(0, 5)` (abort), (d) JNI `jlong(2)` for `bool` (abort) and `Float`/`MaybeNan` refused cleanly at emit time, (e) non-`Copy` or `Drop` type rejected in `[c.values]`, and (f) conflicting `snek c --python` CLI combinations rejected. Run `just ci`.

## Related

- [Validate C Binding (crossing.rs) and web (web.rs) export shims in mir2llvm-tv](/quest/m12/mir2llvm-tv-crossing-and-web-shims.md) - coordinates `mir2llvm-tv` checking of `crossing.rs` entry guards
- [Typed mir2llvm options, ModuleMeta verification, and 128-bit/hosted ABI guards](/quest/m21/typed-mir2llvm-options-and-abi-guards.md) - sibling `mir2llvm` soundness hardening

## Hosts

- linux - runs `mir2llvm` C/JNI tests, ASan, `mir2llvm-tv`, and `just ci`
