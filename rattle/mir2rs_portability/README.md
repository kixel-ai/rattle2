# Rust target portability

<!-- proven -->
| Claim | How we know |
|---|---|
| Calls in `mir2rs_portability` end and its MIR has no undefined behavior | **Proven** by Rattle for its 64-bit MIR |
| Native slices, vector allocations, struct strides, enum payloads and integer and SIMD byte order survive translation | **Tested** against Rattle's interpreter and [independent Rust expectations](../../generated/mir2rs_portability/tests/layout.rs), including i686 and s390x in Miri |
| What `mir2rs_portability` gets for one call, such as a `&Option<T>`, leads to Rust's own blocks, and a result beside it borrows only from the caller | **Tested** in the same places, by [the same operations from safe Rust](../../generated/mir2rs_portability/tests/lent.rs) and by [what `mir2rs` refuses](../../mir2rs/tests/refuse.rs) |
<!-- /proven -->

This fixture exercises the [Rust translator](../../docs/mir2rs.md). Its interpreter cases call each export. The proof does not cover Rust, 32-bit layouts or big-endian execution.
