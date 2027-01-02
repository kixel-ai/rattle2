# Rust target portability

<!-- proven -->
| Claim | How we know |
|---|---|
| Calls in `mir2rs_portability` end and its MIR has no undefined behavior | **Proven** by Rattle for its 64-bit MIR |
| [`transfer`](src/main.rt) grows a shared arena vector fallibly and writes within a local arena vector's reserved capacity under `limited_to no_effects` | **Proven** by Rattle for the 64-bit MIR. Creating, reserving and resetting the arenas happen outside that limit |
| Both arenas reject an allocation when full and return the byte after reset | **Tested** against Rattle's interpreter through `mir2rs` (including Miri and wasm32) and `mir2llvm`, and against [Rust expectations](../../generated/mir2rs_portability/tests/layout.rs) |
| Native slices, vector allocations, struct strides, enum payloads and integer and SIMD byte order survive translation | **Tested** against Rattle's interpreter and [independent Rust expectations](../../generated/mir2rs_portability/tests/layout.rs), including i686 and s390x in Miri |
| Safe Rust makes a value of over 512 KiB in place on the heap, of zeros, on a thread with a stack of 256 KiB | **Tested** by [the same expectations](../../generated/mir2rs_portability/tests/layout.rs) in debug and in Miri. `mir2rs` [refuses](../../mir2rs/tests/refuse.rs) types that zeros may be no value of |
| What `mir2rs_portability` gets for one call, such as a `&Option<T>` or `&mut Option<T>`, leads to Rust's own blocks, writes back on every return path, and a result beside it borrows only from the caller | **Tested** in the same places, by [the same operations from safe Rust](../../generated/mir2rs_portability/tests/lent.rs) and by [what `mir2rs` refuses](../../mir2rs/tests/refuse.rs) |
| Comparisons of handles owning a string, holding an optional bound or a float, and borrowing bytes agree with [Rattle](src/equality.rt) | **Tested** by [Rust replay](../../generated/mir2rs_portability/tests/equality.rs), including a shared borrow compared with itself |
<!-- /proven -->

This fixture exercises the [Rust translator](../../docs/mir2rs.md). Its interpreter cases call each export. A value of `Bulk` is too large for the stack of a Rust test, which makes the calls of `bulk_cases` on zeros in place and compares with the interpreter's answers. The proof does not cover Rust, 32-bit layouts or big-endian execution.
