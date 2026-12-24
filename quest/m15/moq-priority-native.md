# [S] Make moq_priority panic-free, and as cheap as moq's own

## Goal

`moq_priority`, `moq-net`'s priority queue in Rattle's dialect of Rust, is proven never to panic, and its Rust takes no more instructions than `moq-net`'s own file, or the README says what costs the rest. That shows what a port that starts in the dialect still needs.

## Plan

- **Cost first.** [The issue](https://github.com/kixel-ai/rattle2/issues/168) measured 1.4 to 2.1 times moq's instructions, at 16, 200 and 1,000 streams, and 1.25 to 1.7 times with `#[inline(always)]` on `update_location`. The file on `main` has that attribute, so measure again, and correct the number in [the guide](/rattle/GUIDE.md). The rest seems to be the loop of `update_indices_from`, which reads fields through raw pointers at each step, so copy them to locals and measure.
- Our small stand-ins for `kio` and `slab` are in that comparison too. Measure them apart from the queue, by running moq's file on them.
- If `mir2rs` causes what is left, fix what it writes for such a loop, and measure other crates as well.
- **Then `#![never_panics]`:** the `expect`, the indexing and the `assert!` become goals. They follow from one invariant: each entry says where its item is, in the sorted list or in the overflow, and no item in the overflow ranks above one in the list. Give the lists and maps native Rattle's laws, as [the guide](/rattle/GUIDE.md) says for a port in the dialect.
- Keep what is tested today: the interpreter's cases, and moq's own file beside it on random calls. Add the benchmark against moq's file, which only [the port's PR](https://github.com/kixel-ai/rattle2/pull/144) describes now.

## Closes

- [mir2rs: moq-net's priority queue costs 1.4 to 2.1 times as much as the original](https://github.com/kixel-ai/rattle2/issues/168)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
