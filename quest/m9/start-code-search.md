# [S] Find start codes 32 places at a time in both readers

## Goal

`rbsp` and `moq_mux_core` find the start codes of Annex B by one proven search with `Simd`, in place of a loop over bytes in each. Their contracts, and what they answer, stay the same.

## Plan

- Move `find` with its specs, proofs and cases from [`rattle/kernels`](/rattle/kernels/src/start_code.rt) to [`rattle/rbsp`](/rattle/rbsp), which `kodecs_h264` and `kodecs_h265` use already. `moq_mux_core` doesn't yet, so add it to its `deps`.
- Call it from `start_code` in [`annex_b.rt`](/rattle/rbsp/src/annex_b.rt), on no more bytes than its limit allows, and from `find_start_code` in [`annexb.rt`](/rattle/moq_mux_core/src/annexb.rt), which still looks for the zero ahead of a code of 4 bytes.
- Then delete `rattle/kernels` and `generated/kernels`. `rbsp` has no Rust of its own yet, so give it an `[rs]` that exports the search. The tests against `memchr` and on each set of vector registers move with the search, and so does the benchmark that `just rs-bench kernels` runs.
- Don't search for each 1 by `find_byte`: a peer that sends only ones makes that 6 times as slow as the loop.
- **Measure** `split` and `next_unit` on whole frames and on units of a few bytes, before and after, on x86-64 with SSE2 and AVX2, on ARM64 and on `wasm32`, and the size of the `.wasm` that `just ffi-measure` reports. Where the loop wins, keep it there and say so.

## Required

- [Finish the H.265, AV1 and archive ports](/quest/m9/codec-and-archive-dropins.md) - changes both codecs and `moq_mux_core`

## Closes

- [Find start codes 32 places at a time in rbsp and moq_mux_core](https://github.com/kixel-ai/rattle2/issues/176)

## Related

- [Vector kernels as fast as by hand](/quest/m9/simd-kernels-and-regressions.md) - fixes what `mir2rs` makes of `Simd`, which this search gains from too

## Hosts

- linux - Rattle only runs on x86-64 Linux, and the times on ARM64 come from `azure-arm`
- x86_64
