# WebAssembly runtime steps

<!-- proven -->
| Claim | How we know |
|---|---|
| [`mir2llvm_wasm_rt`](.) terminates without panic or heap allocation, compares byte slices lexicographically, rounds blocks into ordered classes and updates the bump pointer, list heads, live count and arena snapshot as specified | **Proven** by Rattle for the 64-bit MIR. Sizes, addresses and page counts are `u32`. The driver and linear-memory accesses are tested |
<!-- /proven -->

[The steps](src/main.rt) work on offsets. A zeroed `Heap` starts at the linker's 16-byte-aligned heap base. Each allocation takes the current page count. A failed allocation leaves the heap unchanged. A growth request gives the minimum page count to add and a preferred count of at least one eighth of memory. The [driver](../../mir2llvm/src/wasm32.c) tries the larger amount first, then the minimum if necessary, and calls the step once more after growth. The frontier stays representable even at 4 GiB.

A block belongs to the smallest [size class](specs/Lib.antt) covering its padded size. The last block can resize or rewind in place. Other free blocks store the old head in their first word. When reusing a block, the driver reads that word and calls `pop` before handing the block out. For alignments above 16 it stores the original block address in the word just before the payload. The caller must give the same size and power-of-two alignment back.

Starting an arena saves the whole heap in a second static bank, clears the lists and leaves the frontier in place. Another start fails until the saved heap is restored. Nothing inside an arena may free or resize a block from outside, and no pointer into it may escape.

[The proofs](proofs/Lib.antt) cover the individual transitions. They assume the driver supplies the right inputs. Ownership of the bytes, list links in linear memory, copies, growth and the C layout are checked by [model tests](../../mir2llvm/tests/web/runtime.mjs). [Translation validation](../../docs/mir2llvm.md#what-is-validated-for-wasm32) checks the reachable LLVM IR before optimization, including 32-bit overflow checks. There is no Rattle proof of 32-bit execution.
