# [S] Fix snek test optional Cargo workspace fields (#750) and 32-bit in-place NonZero UB (#719)

## Goal

Close two immediate downstream soundness and usability blockers affecting `moq-dev/kodecs` and 32-bit targets:

1. Allow `snek test` to read Cargo workspaces whose root `Cargo.toml` omits optional `exclude` or `dependencies` keys (`#750`), unblocking `snek test --target wasm32|armv7` in external repositories like `moq-dev/kodecs` (and failing closed by name if a workspace layout cannot be tested by `snek test`).
2. Eliminate 32-bit undefined behavior in `mir2rs` when MIR writes a zero `NonZero<usize>` / `NonZero<isize>` in place through `&mut [NonZero<T>; N]`, `&mut [NonZero<T>]`, returned slices, `Vec<NonZero<T>>`, or `exact` structs (`#719`), while keeping 64-bit generated code zero-cost and unchecked.

Non-goals: proving 32-bit `core`/`alloc` (tracked in [`kixel-ai/rattle#11`](https://github.com/kixel-ai/rattle/issues/11)), or changing 64-bit `mir2rs` codegen.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h PR audit):
- ✅ Prioritize immediate downstream blockers (`#750` unblocking `kodecs`'s 32-bit `snek test` runs and `#719` closing the remaining 32-bit `NonZero` Miri-verified UB hole left after PR `#714`) as a single focused `[S]` quest (rejected: leaving 32-bit in-place `NonZero` UB open until `kixel-ai/rattle#11`).

Implementation steps:

1. **Optional Cargo workspace fields in `snek test` ([#750](https://github.com/kixel-ai/snek/issues/750)):**
   - Update `manifest()` in [`snek/src/tester/passes.rs:333`](/snek/src/tester/passes.rs#L333) to strip `members`, `exclude`, and `dependencies` only when present in `[workspace]` (Cargo makes each optional) instead of erroring when `exclude` or `dependencies` is absent.
   - Check how `snek test` resolves crates in external repositories whose Cargo crates live outside `crates-dir` (as in `moq-dev/kodecs`); either support standard external workspace layouts cleanly or fail closed with an explicit error pointing at the unsupported layout rather than silently skipping `test-32bit = true`.
   - Add unit tests in `snek/src/tester/` covering minimal `[workspace] members = [...]` manifests without `exclude` or `dependencies`.
2. **Guard 32-bit `NonZero` construction in `mir2rs` ([#719](https://github.com/kixel-ai/snek/issues/719)):**
   - Guard where `mir2rs` constructs a `NonZero<T>` on 32-bit targets (checking the inner value is non-zero and aborting via `rt::unreachable()` on zero) rather than only converting at by-value boundaries ([`mir2rs/src/surface.rs:378-383`](/mir2rs/src/surface.rs#L378-L383)), covering every escape path uniformly: by value, `&mut [NonZero<T>; N]`, `&mut [NonZero<T>]`, returned slices, `Vec<NonZero<T>>`, and `exact` structs containing `NonZero`.
   - Keep 64-bit targets completely unchecked (relying on Rattle's 64-bit proof).
   - Add a regression test reproducing the verified `i686` Miri UB case (`x.wrapping_mul(x)` written into `&mut [NonZero<usize>; 1]` with `x = 1 << 16`, plus `Vec<NonZero<usize>>` and plain struct variants) confirming clean abort on 32-bit Miri (`i686`) and unchanged behavior on 64-bit.
3. **Verification (proven vs tested):**
   - **Proven:** unchanged 64-bit Rattle MIR proofs.
   - **Tested only:** `cargo test -p snek`, `cargo test -p mir2rs`, `just miri` (including `miri-i686` for the new in-place `NonZero` abort control), and `just ci`.

## Closes

- [snek test refuses a Cargo workspace without exclude or dependencies](https://github.com/kixel-ai/snek/issues/750)
- [mir2rs: a NonZero that MIR writes in place can be zero on 32-bit targets](https://github.com/kixel-ai/snek/issues/719)

## Related

- [Fail closed on snek test metadata typos, 32-bit target demotion, empty parity cases, and external snek record](/quest/m9/fail-closed-snek-test-and-parity-coverage.md) - sibling `snek/src/tester/` hardening
- [Guard 32-bit mir2rs NonZero, native minsize i128 shifts, and Kotlin pack outputs](https://github.com/kixel-ai/snek/pull/714) - closed by-value `NonZero` on 32-bit targets
