# [S] Fix mir2wasmgc transmute fast path ignoring field order and nested enum tags

## Goal

Fix [`mir2wasmgc/src/body.rs`](/mir2wasmgc/src/body.rs) (lines 2162–2176) so `Intrinsic::Transmute` only takes the no-op identity path when source and destination types have provably identical byte representations (including `repr.orders` field offsets and nested enum tags/discriminants), refusing layout-divergent same-shape transmutes loudly instead of silently returning wrong values.

Non-goals: implementing general byte-serialization transmutes for arbitrary structs/enums in WasmGC, or changing `mir2rs` / `mir2llvm`.

## Plan

### Verified divergence

- [`mir2wasmgc/src/body.rs`](/mir2wasmgc/src/body.rs) (line 2170) short-circuits `Intrinsic::Transmute` whenever `own.shape == form.shape && !(form.is_enum && value.ty != to)` and `from_size == to_size`, returning `value` unchanged with its type relabeled to `to`.
- However, [`mir2wasmgc/src/shape.rs`](/mir2wasmgc/src/shape.rs) (lines 437–505, `Shapes::named`) interns `Shape::Fields { is_enum, variants }` strictly by declaration-order field shapes, omitting `repr.orders` (memory field offsets), `repr.discriminants`, `layout.tags`, and `layout.untagged`.
- Meanwhile [`mir2llvm/src/intrinsic.rs`](/mir2llvm/src/intrinsic.rs) (lines 344–367), [`mir2rs/src/body.rs`](/mir2rs/src/body.rs) (lines 1447–1459) + [`mir2rs-rt/src/rt.rs`](/mir2rs-rt/src/rt.rs) (lines 338–343), and [`mir2llvm-tv/src/source.rs`](/mir2llvm-tv/src/source.rs) (lines 1218–1226) all reinterpret the underlying bytes according to `Layout`.

Two verified silent wrong-code cases:

1. **Struct field-order mismatch (`repr.orders`, zero padding):**

   ```rust
   #[repr(C)]
   struct COrder { a: u8, b: u8, c: u16, d: u32 } // offsets [0, 1, 2, 4], size 8
   struct DefaultOrder { a: u8, b: u8, c: u16, d: u32 } // reordered d,c,a,b: offsets [6, 7, 4, 0], size 8

   pub fn transmute_order() -> u32 {
       let x = COrder { a: 1, b: 2, c: 0x0403, d: 0x08070605 };
       let y: DefaultOrder = transmute(x);
       y.d
   }
   // mir2rs / mir2llvm / mir2llvm-tv / interpreter: 0x0403_0201
   // mir2wasmgc:                                    0x0807_0605
   ```

2. **Nested data-carrying enum discriminant mismatch (`form.is_enum == false` on the wrapper):**

   ```rust
   #[repr(u8)] enum E1 { X = 0, Y(u8) = 1 }
   #[repr(u8)] enum E2 { P = 1, Q(u8) = 0 }
   #[repr(C)] struct S1(E1);
   #[repr(C)] struct S2(E2);

   pub fn transmute_nested_enum() -> u8 {
       let s: S2 = transmute(S1(E1::Y(42)));
       match s.0 { E2::P => 0, E2::Q(v) => v }
   }
   // mir2rs / mir2llvm / mir2llvm-tv / interpreter: 0  (tag byte 1 == E2::P)
   // mir2wasmgc:                                    42 (relabels variant 1 as E2::Q(42))
   ```

### Implementation

- In [`mir2wasmgc/src/body.rs`](/mir2wasmgc/src/body.rs) (`Body::transmute`, lines 2162–2176), replace `own.shape == form.shape && !(form.is_enum && value.ty != to)` with `own.shape == form.shape && self.same_representation(value.ty, to)?`:
  - `same_representation(from, to)` returns `true` when `from == to`, or when both have equal `layout.size` and:
    - Unwrap `MaybeUninit<T>` and single-nonzero-field transparent structs (where the sole sized field sits at byte offset `0`) recursively on either side.
    - Match identical leaves or representation-identical scalar pairs (`Float(f) <-> MaybeNan(f)`, `Usize <-> U64`, `Isize <-> I64`, `RawPointer <-> NonNull`, `Int(U128) <-> Int(I128)` — only where the signedness/Wasm representation is identical; note `u8`/`i8` and `u16`/`i16` differ in sign extension in Wasm locals so keep `Leaf` equality strict for sub-word ints).
    - For `Array(a, n)` vs `Array(b, m)`: `n == m` and `same_representation(a, b)`.
    - For `Simd(a, n)` vs `Simd(b, m)`: `n == m` and `same_representation(a, b)`.
    - For two structs (`!form_a.is_enum && !form_b.is_enum`): identical `layout.offsets[0]` for every sized field (verifying memory order matches declaration order pairwise!) and pairwise `same_representation` for each sized field.
    - For enums (`form_a.is_enum || form_b.is_enum`): require `from == to` (after unwrapping `MaybeUninit`/transparent wrappers), or identical `layout.tag`, `layout.tags`, `layout.untagged`, `layout.offsets`, and pairwise `same_representation` for every variant's fields.
  - Any other same-shape transmute falls through to the explicit refusal error (`"no translation for a `transmute` from ... to ..."`).
- Add refusal tests in [`mir2wasmgc/tests/refuse.rs`](/mir2wasmgc/tests/refuse.rs) covering both `COrder -> DefaultOrder` and `S1(E1) -> S2(E2)` (as well as multi-field `struct W1 { e: E1, x: u8 } -> struct W2 { e: E2, x: u8 }`), and confirm existing valid transmutes (`MaybeUninit<T> <-> T`, `Float <-> MaybeNan`, `RawPointer <-> NonNull`, `#[repr(C)]` identical-layout newtypes/structs, `[u8; N] <-> int`, tag enum `-> int`) still pass in [`mir2wasmgc/tests/programs.rs`](/mir2wasmgc/tests/programs.rs) and [`mir2wasmgc/tests/crates.rs`](/mir2wasmgc/tests/crates.rs).
- **Proven vs tested:** Rattle proves 64-bit MIR; `mir2wasmgc`, `mir2rs`, and JS/Wasm engines are tested only. Run `just ci` on `linux` or `macos`.

## Related

- [Wrap and verify MoQ's proven cores for the web](/quest/m14/web-cores.md) - shares the `mir2wasmgc` web backend

## Hosts

- linux - runs from MIR unit/parity fixtures without Rattle, so `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
