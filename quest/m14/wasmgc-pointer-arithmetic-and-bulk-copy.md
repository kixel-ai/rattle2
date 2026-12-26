# [M] Fix mir2wasmgc pointer offset sums, object bulk-copy sizing, and pointer distance checks

## Goal

Fix three silent wrong-code pointer and bulk-memory divergences in `mir2wasmgc` — per-term division in `Emitter::count_of`, mismatched `is_one` sizing on `Lead::Object` bulk copies, and unchecked `Intrinsic::Distance` across distinct GC arrays, struct field cells, and dangling `WithAddr` pointers — so every translated operation either matches `mir2rs`, `mir2llvm`, `mir2llvm-tv`, and Rattle's MIR interpreter or fails closed.

Non-goals: introducing a flat linear-memory representation for GC structs or changing `mir2rs` / `mir2llvm`.

## Plan

### Verified divergences

1. **`Emitter::count_of` divides each byte-sum term independently by element size `own`:**
   - [`mir2wasmgc/src/emit.rs`](/mir2wasmgc/src/emit.rs) (lines 1385–1428) loops over `bytes.terms` (built by [`rattle-typed/src/facts.rs`](/rattle-typed/src/facts.rs), lines 38–55 and 146–163) and whenever `times % own != 0`, emits `low(I64DivS(I64Mul(it, times), own))` per term and sums the truncated quotients. Callers include `Intrinsic::Offset` ([`mir2wasmgc/src/body.rs`](/mir2wasmgc/src/body.rs), lines 1931–1934 and 2082), `Intrinsic::WithAddr` (lines 1971–1978), and `Bulk::Copy` / `Bulk::CopyNonoverlapping` (lines 1026–1040 and 1116).
   - [`mir2llvm/src/intrinsic.rs`](/mir2llvm/src/intrinsic.rs) (lines 125–128), [`mir2llvm/src/body.rs`](/mir2llvm/src/body.rs) (lines 722–727), [`mir2rs/src/body.rs`](/mir2rs/src/body.rs) (lines 562–567 and 1463–1465), and [`mir2llvm-tv/src/source.rs`](/mir2llvm-tv/src/source.rs) (lines 1300–1304) all operate on exact byte counts.
   - Minimal reproducer (`*mut u64`, `own = 8`): with `a = 4isize`, `b = 4isize`, `offset(p, a + b)` (or `copy_bytes(dst, src, a + b)`) advances by 1 `u64` / copies 1 `u64` in `mir2rs` / `mir2llvm` / `mir2llvm-tv` / interpreter, while `mir2wasmgc` computes `4/8 + 4/8 = 0`, silently reading `p[0]` or copying `0` elements. Similarly, a single mid-element step `offset(p, 4)` silently truncates `4/8 -> 0` instead of trapping or refusing (so two `offset(p, 4)` steps yield `p + 0` instead of `p + 8`).

2. **`Body::bulk` `is_one` compares against `sum.of` instead of the pointer's cell size, causing `Lead::Object` copies to overwrite full structs on 0-byte or partial copies:**
   - [`mir2wasmgc/src/body.rs`](/mir2wasmgc/src/body.rs) (lines 1026–1041) sets `is_one = true` whenever `sum.terms.is_empty()` and `sum.more == layout(sum.of).size`, skipping `vars.count` so `dst` and `src` stay `Lead::Object`. Then `Body::copy` ([`mir2wasmgc/src/body.rs`](/mir2wasmgc/src/body.rs), lines 1112–1115) copies the entire pointed-to object without checking `sum.more` against `cell(var)`'s byte size.
   - Because `Body::size_of` ([`mir2wasmgc/src/body.rs`](/mir2wasmgc/src/body.rs), lines 1578–1590) records `Sum { of: Some(ty), more: layout(ty).size, .. }`:
     - Copying `size_of::<()>()` (`0` bytes) between two `Lead::Object(Pair)` pointers (`size = 8`) sets `is_one = (0 == 0) = true` and **overwrites all 8 bytes of `dst`**.
     - Copying `size_of::<u32>()` (`4` bytes) between two `Lead::Object(Pair)` pointers sets `is_one = (4 == 4) = true` and **overwrites all 8 bytes** instead of copying 4 bytes (or refusing a partial-element copy).
     - Copying `size_of::<Quad>()` (`16` bytes, where `struct Quad { a: u32, b: u32, c: u32, d: u32 }`) between two `Lead::Object(Pair)` pointers (`size = 8`, a multi-field struct that actually receives `Lead::Object` per [`mir2wasmgc/src/memory.rs`](/mir2wasmgc/src/memory.rs) line 338) sets `is_one = (16 == 16) = true` and copies only **8 bytes** instead of 16.
   - [`mir2llvm/src/body.rs`](/mir2llvm/src/body.rs) (lines 722–727) and [`mir2rs/src/body.rs`](/mir2rs/src/body.rs) (lines 562–567) copy the exact byte count `size` (`0` bytes leaves `dst` unchanged).

   ```rust
   struct Pair { a: u32, b: u32 }
   pub fn zero_copy_object() -> (u32, u32) {
       let mut dst = Pair { a: 1, b: 2 };
       let src = Pair { a: 9, b: 9 };
       copy_nonoverlapping(&mut dst as *mut Pair as *mut u8, &src as *const Pair as *const u8, size_of::<()>());
       (dst.a, dst.b)
   }
   // mir2rs / mir2llvm / interpreter: (1, 2)
   // mir2wasmgc:                      (9, 9)
   ```

3. **`Intrinsic::Distance` drops GC array references, never refuses field-pointer cells, and scales dangling `WithAddr` byte addresses by element size:**
   - [`mir2wasmgc/src/body.rs`](/mir2wasmgc/src/body.rs) (lines 1935–1959) discards each pointer's GC array reference (`codes.into_iter().next_back()`) and returns `(idx_a - idx_b) * bytes` with neither an `I::RefEq` check nor an `alone` / `compared` refusal (compare `is_same` at [`mir2wasmgc/src/body.rs`](/mir2wasmgc/src/body.rs) lines 1647–1654 and [`mir2wasmgc/src/emit.rs`](/mir2wasmgc/src/emit.rs) lines 557–562).
   - Because `taken` struct fields are stored in separate 1-element GC arrays or struct cells ([`mir2wasmgc/src/memory.rs`](/mir2wasmgc/src/memory.rs), lines 446–455; [`mir2wasmgc/src/body.rs`](/mir2wasmgc/src/body.rs), lines 835–844), both `&p.a` and `&p.b` have index `0` in distinct GC arrays. Meanwhile `Intrinsic::WithAddr` ([`mir2wasmgc/src/body.rs`](/mir2wasmgc/src/body.rs), lines 1971–1993) stores raw byte alignment addresses in the `index` slot of `[null, address]`.
   - [`mir2llvm/src/intrinsic.rs`](/mir2llvm/src/intrinsic.rs) (lines 129–132), [`mir2rs/src/body.rs`](/mir2rs/src/body.rs) (lines 1466–1469), and [`mir2llvm-tv/src/source.rs`](/mir2llvm-tv/src/source.rs) (lines 1304–1307) compute exact byte differences `(to.addr() - from.addr()) as isize`.

   ```rust
   struct Pair { a: u32, b: u32 }
   pub fn field_distance() -> isize {
       let p = Pair { a: 1, b: 2 };
       byte_offset_from(&p.b as *const u32, &p.a as *const u32)
   }
   // mir2rs / mir2llvm / mir2llvm-tv / interpreter: 4
   // mir2wasmgc:                                    0
   ```

   And for dangling pointers `p = WithAddr(null, 8)` on `*const u32`: `Distance(WithAddr(null, 8), WithAddr(null, 4))` returns `4` in `mir2rs` / `mir2llvm` / `mir2llvm-tv`, while `mir2wasmgc` returns `(8 - 4) * 4 = 16`. Furthermore, `q = Offset(p, 4)` goes through `Body::go_on` ([`mir2wasmgc/src/body.rs`](/mir2wasmgc/src/body.rs), line 2089), which adds element count `1` to raw byte address `8` (`[null, 9]`), mixing byte addresses and element indices on dangling pointers.

### Implementation

- **Fix `Emitter::count_of` ([`mir2wasmgc/src/emit.rs`](/mir2wasmgc/src/emit.rs), lines 1385–1428):**
  - Partition `bytes.terms` into exact-multiple terms (`times % own == 0`, keeping the fast `i32` multiply/add path) and remainder terms (`times % own != 0`).
  - If there are no remainder terms, keep the static refusal when `bytes.more % own != 0`.
  - If there are remainder terms, accumulate `sum(it * times)` in `i64` plus `bytes.more % own` (while adding `(bytes.more / own) as i32` to the exact part), hold the remainder byte sum in an `i64` local, emit a runtime divisibility check `if (rem_sum % own) != 0 { unreachable }` (so misaligned mid-element byte steps never silently truncate), and emit a single `I64DivS(rem_sum, own)` wrapped to `i32` and added to `all`. (If `count_of` needs to emit an `If` statement, pass `&mut Code` into `count_of`.)
- **Keep dangling-pointer offsets in bytes throughout `Body::go_on` ([`mir2wasmgc/src/body.rs`](/mir2wasmgc/src/body.rs), lines 2070–2097):**
  - For `Lead::Elements` with element byte size `own > 1`, hold `[block, index]` in locals and branch on `RefIsNull(block)`:
    - When `block` is null (a dangling `WithAddr(null, addr)` pointer whose `index` stores a raw byte address), add the exact `i32` byte sum of `sum` directly to `index` (without dividing by `own` or requiring `sum % own == 0`), so `Offset(WithAddr(null, 8), 4)` yields `[null, 12]` rather than `[null, 9]`.
    - When `block` is non-null, run `count_of` (with the divisibility check above) and add the element count to `index`.
  - When `own == 1`, element indices and byte offsets coincide so no runtime branch is needed.
- **Fix `Body::bulk` and `Body::copy` ([`mir2wasmgc/src/body.rs`](/mir2wasmgc/src/body.rs), lines 1026–1041 and 1112–1115):**
  - In `Body::bulk`, short-circuit constant-zero copies (`sum.terms.is_empty() && sum.more == 0`) directly without forcing `vars.count` or emitting a copy.
  - Compute `is_one` against `self.emitter.cell(var)`'s actual byte size (`bytes > 0 && sum.terms.is_empty() && sum.more == bytes as i64`) rather than `layout(sum.of).size`.
  - In `Body::copy`'s `Lead::Object` branch, short-circuit `sum.terms.is_empty() && sum.more == 0` and assert `sum.terms.is_empty() && sum.more == cell_bytes as i64`, returning `Err("no translation for a part of a value in memory")` otherwise so a `Lead::Object` copy can never silently under-copy or over-copy.
- **Fix `Intrinsic::Distance` ([`mir2wasmgc/src/body.rs`](/mir2wasmgc/src/body.rs), lines 1935–1959; [`mir2wasmgc/src/emit.rs`](/mir2wasmgc/src/emit.rs), lines 557–562):**
  - Insert the pointed-to `ShapeId` into `self.emitter.compared` (or an equivalent set checked against `alone` in `Emitter::finish`) so `Distance` on `alone` object-field pointers is refused statically like `is_same`.
  - For `Lead::Elements`, hold `[block_a, idx_a]` and `[block_b, idx_b]` in locals:
    - Trap with `To::Unreachable` when `!RefEq(block_a, block_b)` (catches distinct primitive struct-field arrays `&p.b` vs `&p.a` and unrelated allocations instead of silently returning `0` or bogus differences). Decided: ✅ runtime `RefEq` trap + static `alone` refusal (rejected: refusing all `Distance` where static same-allocation cannot be proven, which breaks valid `Vec`/`slice` pointer differences; rejected: carrying flat allocation metadata across GC structs, which conflicts with WasmGC's managed struct layout).
    - Compute `diff = I64ExtendI32S(I32Sub(idx_a, idx_b))`. When `bytes > 1`, select `diff` if `RefIsNull(block_a)` (both pointers are null dangling pointers whose `idx` is kept in bytes by both `WithAddr` and `go_on`) and `I64Mul(diff, bytes)` otherwise.
- **Tests:**
  - Add differential parity tests in [`mir2wasmgc/tests/programs.rs`](/mir2wasmgc/tests/programs.rs) for multi-term `Offset`/`WithAddr`/`Bulk::Copy` sums (`a + b = 8`, `12 + 4 = 16`, `-4 + -4 = -8` on `*mut u64`), zero-byte `size_of::<()>()` copy on a `Lead::Object` struct, `Distance` on same-array slices, dangling `WithAddr(null, 8)` vs `WithAddr(null, 4)`, and the combined `p = WithAddr(null, 8); q = Offset(p, 4); Distance(q, p) == 4` case on `*const u32`.
  - Add refusal/trap tests in [`mir2wasmgc/tests/refuse.rs`](/mir2wasmgc/tests/refuse.rs) and [`mir2wasmgc/tests/programs.rs`](/mir2wasmgc/tests/programs.rs) for partial `size_of::<u32>()` copy and oversized `size_of::<Quad>()` copy on `Lead::Object(Pair)`, misaligned runtime `Offset(p, 4)` on non-null `*mut u64`, and `Distance(&p.b, &p.a)` on struct fields and distinct allocations.
- **Proven vs tested:** Rattle proves 64-bit MIR; `mir2wasmgc`, `mir2rs`, and JS/Wasm engines are tested only. Run `just ci` on `linux` or `macos`.

## Related

- [Wrap and verify MoQ's proven cores for the web](/quest/m14/web-cores.md) - shares the `mir2wasmgc` web backend and differential parity harness

## Hosts

- linux - runs from MIR unit/parity fixtures without Rattle, so `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
