# [S] Export &self methods on owned Value structs holding Vecs in mir2rs

## Goal

Let [`mir2rs`](/mir2rs) export `&self` methods directly on owned `Value` structs that hold `Vec` fields (such as `Sps`, `SpsMetadata`, and `Pps` in [`moq-dev/kodecs#997`](https://github.com/moq-dev/kodecs/issues/997)) without forcing callers to obtain a `FooRef<'_>` view, clone the `Vec`, or maintain hand-written Rust wrapper shells in published `crates.io` crates.

Non-goals: changing Rattle's MIR proof semantics, adding hidden element-by-element `Vec` conversions on every call, or weakening `mir2rs` layout/lifetime soundness checks.

## Plan

Decided 2027-01-01 (orchestrator, `/quest-plan` org-wide Rust exit audit):
- ✅ Add a focused `m23` quest closing [`#931`](https://github.com/kixel-ai/snek/issues/931) so graduated Rattle crates publishing to `crates.io` (`moq-dev/kodecs#997` and future pure-Rattle crates) can eliminate remaining hand-written Rust `&self` wrapper shells (rejected: keeping hand-written Rust shells in `kodecs-h265/src/parser.rs` indefinitely; cloning `Vec`s on by-value calls).

Verified baseline on `main`:
- Today (`kixel-ai/snek#639`), `mir2rs` exports `&self` methods of a `Value` struct containing `Vec` only on its borrowed view (`FooRef<'_>`), which callers owning a `Foo` or `Arc<Foo>` cannot construct, and refuses structs like `SpsMetadata` outright when an element-wise `Vec` conversion would be required.

Implementation steps:

1. **Borrow-view bridge or direct `&self` lowering in [`mir2rs`](/mir2rs/src) and [`rattle-lower`](/rattle-lower/src):**
   - For exported `Value` structs whose fields are layout-compatible without per-element conversion (or via a safe zero-copy `as_ref(&self) -> FooRef<'_>` / direct MIR borrow lowering when every `Vec` element has identical Rust and Rattle representation), generate `&self` methods on the owned Rust struct alongside `FooRef<'_>` without allocating or cloning `Vec` buffers.
   - Where a `Vec` element genuinely requires conversion and cannot be borrowed zero-copy, keep failing closed with an actionable diagnostic naming the exact field and type (avoiding silent O(N) hidden copies on `&self` calls).
   - Keep `rattle-lower` surface/ABI classification as the single source of truth shared with `mir2rs`.
2. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged.
   - **Tested only:**
     - Add fixture tests in `rattle/boundary` (or `mir2rs` tests) covering owned `Value` structs with `Vec<u8>` / `Vec<T>` fields calling `&self` methods on owned values and `Arc<T>`, verified against Rattle's interpreter (`mir/cases.txt`) and under Miri + ASan + 32-bit (`wasm32`/`armv7`) targets.
     - Add a negative control confirming structs requiring non-zero-copy per-element `Vec` conversion still fail closed by name.
     - Run `just fix` and `nix develop --command quest gate just ci`.

## Closes

- [mir2rs: allow exporting &self methods on owned Value structs containing Vecs](https://github.com/kixel-ai/snek/issues/931)

## Related

- [`moq-dev/kodecs#997`](https://github.com/moq-dev/kodecs/issues/997) - downstream `kodecs-h265` consumer blocked on deleting hand-written `&self` Rust shells
- [Port mir2rs to proven native Rattle](/quest/m24/rattle-mir2rs.md) - self-hosted Rattle `mir2rs` must match this export behavior

## Hosts

- linux - runs `mir2rs` tests, Miri, ASan, `wasm32`/`armv7`, and `just ci`
