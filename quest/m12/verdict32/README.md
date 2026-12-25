# Zero-patch 32-bit (wasm32/armv7) overflow proofs

## Goal

Obtain genuine, unpatched-AnTT-kernel-checked 32-bit (`wasm32` and `armv7`) verdicts for every `rattle2` crate that avoids 64-bit-only `core` functions (all translated crates except the five with intentional 64-bit atomics/constants once inclusive range loops are rewritten) without patching Anthropic's `core`, `alloc`, `std`, or compiler, and unlock per-crate unchecked 32-bit arithmetic in [`mir2rs`](/mir2rs) to reclaim ~1/6 of `moq_wire`'s `wasm32` size.

Non-goals: patching Anthropic's pinned Rattle or stdlib, proving 64-bit atomic crates (`fanout`, `lock_free`) on 32-bit without host support, or emitting unchecked 32-bit arithmetic for crates without a verified 32-bit verdict.

## Plan

Unpatched Rattle's pre-checked `stdlib` bundle already stores sliced per-item `ItemProof` theorems universally quantified over `ThisTarget` (`bits32` and `bits64`) for 10,184/10,215 `core` functions and 516/516 `alloc` functions, with `Has64BitPointers` absent from `COMMON_USES`. Only `verdict.rt`, `staged.rt`, and `layouts.rt` hardcode `Target::x86_64` and `heap`.

- Rewrite the remaining `for _ in 0..=n` (`RangeInclusive<usize>`) loops in `moq_wire`, `moq_model`, and `moq_session` so they touch zero 64-bit-only `core` functions.
- Build a standalone zero-patch `verdict32` linker checking `ProgramIsTyped`, `LoadsAlone`, and `staged_is_correct` against `wasm32`/`armv7` host definitions (without `Has64BitPointers`, substituting `heap` with a `KnownForeign` `Allocator` axiom matching `mir2rs`'s `rt::allocate`) inside the unpatched `antt` kernel.
- Gate per-crate unchecked 32-bit arithmetic in `mir2rs` strictly on a verified `verdict32` artifact, keeping the checked `overflow()` fallback everywhere else.
