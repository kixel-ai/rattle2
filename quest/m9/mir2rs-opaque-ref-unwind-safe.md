# [S] Emit RefUnwindSafe on opaque handles without transitive interior mutability

## Goal

Teach [`rattle-lower`](/rattle-lower) and [`mir2rs`](/mir2rs) to verify structural absence of transitive interior mutability over the monomorphized MIR type graph (`Package.program`, requiring **no** `rpkg` schema bump and no dependency on `rpkg-v2` or `#682`)—failing closed on `UnsafeCell`, `Rc`, `Arc`, `dyn` objects, `has_owns`, and unallowlisted raw/`NonNull` pointers while recursing through every generic argument of allowlisted interior-immutable stdlib containers—and emit `impl core::panic::RefUnwindSafe for <Handle> {}` while keeping `core::cell::UnsafeCell<mir::T>` intact, plus update [`snek-semver`](/snek-semver) so adding a private `Cell`/`Mutex`/`Rc` field that drops `RefUnwindSafe` is flagged as breaking.

Non-goals: waiting for `rpkg` v2 to unwrap `UnsafeCell<mir::T>` (keeping `UnsafeCell<mir::T>` avoids aliasing/Miri risk), emitting a blanket `impl RefUnwindSafe` for all opaque handles, deciding `RefUnwindSafe` solely by scanning `&self` method bodies, or bumping `rpkg` `SCHEMA_VERSION`.

## Plan

Decided 2026-12-29 (maintainer, `/quest-import` for [`#699`](https://github.com/kixel-ai/snek/issues/699)):
- ✅ Plan this standalone `[S]` quest (no `rpkg` schema bump, no dependency on `rpkg-v2` or `#682`) emitting `impl core::panic::RefUnwindSafe for <Handle> {}` via a fail-closed transitive MIR type-graph check while keeping `UnsafeCell<mir::T>`, plus `snek-semver` tracking so adding a private `Cell`/`Mutex`/`Rc` field is flagged as breaking (rejected: waiting for `rpkg-v2` to unwrap `UnsafeCell<mir::T>`; blanket `impl RefUnwindSafe`; checking only `&self` method bodies; `WontFix`).

Verified baseline and soundness contract:
- [`mir2rs/src/boundary.rs:325-343`](/mir2rs/src/boundary.rs#L325-L343) and [`mir2rs/src/surface.rs:440-453`](/mir2rs/src/surface.rs#L440-L453) wrap `Drop` opaque handles in `core::cell::UnsafeCell<mir::T>`, which preserves auto-`UnwindSafe` and strips only `RefUnwindSafe` (`Copy` handles wrap `mir::T` directly and are already `UnwindSafe + RefUnwindSafe`).
- Although [`mir2rs-rt/src/rt.rs:1013-1030`](/mir2rs-rt/src/rt.rs#L1013-L1030) (`rt::abort()` / `rt::no_unwind()`) aborts on panic inside Rattle or callbacks, Rust callers inside `std::panic::catch_unwind` can still panic between `&self` calls, leaving broken invariants observable if `&self` mutates through interior mutability—so interior-mutable handles MUST stay `!RefUnwindSafe`.
- [`rattle-ir/src/types.rs:536-553`](/rattle-ir/src/types.rs#L536-L553) (`Types::variants`) and [`rattle-lower/src/safe.rs:772-808`](/rattle-lower/src/safe.rs#L772-L808) already walk every monomorphized private field and container generic argument in `Package.program` with zero `rpkg` schema changes.
- Rattle's compiler-side `Contents::may_have_cell` (`compiler/resolve/src/inferred/contents.rt:15-60`) tracks inline bytes only and skips heap-indirected interior mutability (`Rc<Cell<u32>>`, `Box<Cell<u32>>`, `Vec<Cell<u32>>`, `Arc<Mutex<T>>`), so a transitive MIR graph walk is required.
- [`rattle/boundary/src/owned.rt:10-195`](/rattle/boundary/src/owned.rt#L10-L195) already provides positive (`Journal`, `Reader<'a>`, `Loan`) and negative (`Vault` with `Mutex`, `Counter` with `Cell`, `Shared` with `Rc<Cell>`) fixtures; downstream incidents include [`moq-dev/kodecs#809`](https://github.com/moq-dev/kodecs/pull/809), [`#822`](https://github.com/moq-dev/kodecs/pull/822), [`#831`](https://github.com/moq-dev/kodecs/issues/831), and [`moq-dev/moq#14937`](https://github.com/moq-dev/moq/issues/14937).

Implementation steps:

1. **Add a shared fail-closed transitive MIR interior-mutability check (in [`rattle-ir`](/rattle-ir) or [`rattle-lower`](/rattle-lower), reusable by both `mir2rs` and `snek-semver`):**
   - Walk monomorphized field types via `Types::variants` with cycle detection and memoization (failing closed to `false` / `!RefUnwindSafe` on cycles, unknown definitions, or recursion-depth limits).
   - Accept plain scalars (`Unit`, `Bool`, `Int`, `Usize`, `Isize`, `Float`, `MaybeNan`, `Simd`), `Array`, `MaybeUninit`, and `Named` structs/enums whose fields recursively pass.
   - **Reject (`false`):**
     - `core::cell::UnsafeCell` (which covers `Cell`, `RefCell`, `KeyedCell`, `OnceCell`, `LazyCell`, `Atomic*`, `SetOnce`, `KeyedOnce`, `Mutex`, `KeyedMutex`, `RwLock`, `Once`, `OnceLock`, `Barrier`),
     - `std::rc::Rc` and `std::sync::Arc`,
     - `core::object::{RefDyn, MutDyn, BoxDyn, PinDyn, PinBoxDyn}` (`dyn` trait objects),
     - Any unallowlisted `Type::RawPointer` or `Type::NonNull` (catches erased `&'a Cell<u32>` reference fields and raw-pointer interior mutability),
     - Any unallowlisted `Named` type whose interface `Shape` has `has_owns == true`.
   - **Allowlisted interior-immutable stdlib containers** (verified zero `UnsafeCell`/`Atomic`/`Cell` in pinned Rattle stdlib; confirm exact MIR paths in the pinned stdlib and **recurse on EVERY generic type parameter**—elements, keys, values, custom `Allocator` such as `arena::local::Arena`, and custom hashers—rather than traversing their internal `NonNull` buffer pointers): `alloc::vec::Vec`, `std::string::String`, `alloc::boxed::Box`, `VecDeque`, `BTreeMap`, `BTreeSet`, `HashMap`, `HashSet`, `Slots`, `RefSlice`, `MutSlice`, `RefStr`, `PhantomData`, and `alloc::alloc::Global`.
   - Store `pub is_ref_unwind_safe: bool` on `rattle_lower::safe::Named`.

2. **Emit `impl core::panic::RefUnwindSafe` in [`mir2rs/src/boundary.rs:325-355`](/mir2rs/src/boundary.rs#L325-L355):**
   - For `Drop` opaque handles (`core::cell::UnsafeCell<mir::T>`) with `named.is_ref_unwind_safe == true`, emit `impl{generics} core::panic::RefUnwindSafe for {name}{generics} {}` with a concise rationale comment.
   - Keep `core::cell::UnsafeCell<mir::T>` unchanged (zero aliasing/Miri risk) and leave `Copy` handles unchanged.

3. **Track `RefUnwindSafe` in [`snek-semver/src/lib.rs:156-161,340-435`](/snek-semver/src/lib.rs#L156-L161):**
   - Reuse the shared transitive MIR analyzer in `Comparator::shape()` (which already holds full `self.old: &Package` and `self.new: &Package`) for `Drop` opaque types:
     - Losing `RefUnwindSafe` (e.g., adding a private `Cell`, `Mutex`, `Rc`, `Arc`, or raw-pointer field) is **breaking** (`lost RefUnwindSafe`).
     - Gaining `RefUnwindSafe` is **additive** (`gained RefUnwindSafe`).

4. **Verification (proven vs tested):**
   - **Proven:** Rattle's 64-bit MIR proofs are unchanged.
   - **Tested only:**
     - Positive compile tests asserting `core::panic::RefUnwindSafe` on [`rattle/boundary`](/rattle/boundary) (`Journal`, `Reader<'a>`, `Loan`) and handles holding allowlisted stdlib containers (`Vec`, `String`, `Box`, `VecDeque`, `BTreeMap`, `HashMap`, `Slots`, `&'a [u8]`, `&'a str`).
     - Negative compile-fail tests confirming `!RefUnwindSafe` on `Counter`, `Vault`, `Shared`, `Box<Cell<u32>>`, `Vec<Cell<u32>>`, `Arc<u32>`, `AtomicU64`, `SetOnce`, `BoxDyn`, custom `NonNull`, `&'a Cell<u32>`, `has_owns` handles, and containers with a cell-backed custom `Allocator`.
     - Runtime `std::panic::catch_unwind` tests exercising `&self` calls on `RefUnwindSafe` opaque handles.
     - `snek-semver` unit tests verifying breaking `lost RefUnwindSafe` and additive `gained RefUnwindSafe` detection.
     - Document the rule in [`docs/mir2rs.md`](/docs/mir2rs.md) and run `just ci`.

## Closes

- [mir2rs: emit RefUnwindSafe on opaque handles whose shared methods do not mutate](https://github.com/kixel-ai/snek/issues/699)

## Related

- [`moq-dev/kodecs#809`](https://github.com/moq-dev/kodecs/pull/809) - `kodecs-h264` `RowBins` `RefUnwindSafe` regression
- [`moq-dev/kodecs#822`](https://github.com/moq-dev/kodecs/pull/822) - `kodecs-opus` `Streams` `RefUnwindSafe` regression
- [`moq-dev/kodecs#831`](https://github.com/moq-dev/kodecs/issues/831) - Nightly `just semver` breakage from lost `RefUnwindSafe`
- [`moq-dev/moq#14937`](https://github.com/moq-dev/moq/issues/14937) - `moq-audio` `RefUnwindSafe` consumer issue

## Hosts

- linux - runs `rattle-lower`, `mir2rs`, `snek-semver`, compile-fail/`catch_unwind` tests, and `just ci`
