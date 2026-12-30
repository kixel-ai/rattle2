# Wide arithmetic for LLVM

<!-- proven -->
| Claim | How we know |
|---|---|
| [`mir2llvm_wide`](.) terminates without panic and implements 128-bit division and remainder for nonzero divisors, modular multiplication, the signed overflow flag and shifts by 0 to 127 bits | **Proven** by Rattle for the 64-bit MIR. Floating-point results, rounding and the libcall ABI are tested |
<!-- /proven -->

[The integer helpers](src/main.rt) use two 64-bit words. Each partial product uses `wrapping_mul` on two zero-extended 32-bit limbs. A checked 64-bit multiply can itself lower to `__multi3` on wasm32. The overflow flag compares the product of magnitudes against the signed limit, allowing exactly one more unit for a negative answer. Arithmetic right shift is floor division on the two's complement word.

[The contracts](specs/Lib.antt) and [proofs](proofs/Lib.antt) stop at MIR. [Translation validation](../../docs/mir2llvm.md#what-is-validated-for-wasm32) checks the reachable IR before optimization on Linux x64 and wasm32. Tests cover [LLVM's calling conventions](../../mir2llvm/src/libcall.rs), including the writable 32-bit flag, and [the linked runtime](../../mir2llvm/tests/web.rs).
