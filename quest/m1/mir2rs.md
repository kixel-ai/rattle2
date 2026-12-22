# [L] Translate post-quick-specialize MIR to unsafe Rust

## Goal

Rattle programs using `Box`, `Vec`, enums, closures, and `dyn` translate from post-`quick-specialize` MIR into a standalone `unsafe` Rust crate (zero C toolchain, crates.io-compatible) that runs drops in the same order as Rattle's interpreter, leaks nothing under Miri/ASan, and lowers proven strict ops to `unchecked_*`, `assert_unchecked`, and `unreachable_unchecked`.

## Plan

- Replaces the retired `m1/heap.md` (C heap runtime); `mir2c` stays as the completed `m0` spike. Pure Rust eliminates the C compiler dependency, unlocks native `rustc` LTO/inlining, and keeps a tight post-MIR proof boundary with zero Rattle compiler patches (`rattle verdict --mir`).
- Translate MIR after Rattle's specializer (`compiler/backend/passes/quick-specialize`, whose `pack.rt` writes MIR back) so generics are eliminated and only `dyn` tables remain.
- Stay strictly in raw pointers inside translated MIR bodies (`*mut u8`, `ptr::read_unaligned`/`write_unaligned`, Strict Provenance `wrapping_byte_offset`, aligned `MaybeUninit` storage) so Rust's `&mut` `noalias` and Stacked/Tree Borrows cannot trigger UB, while emitting `unchecked_add`/`sub`/`mul`, `core::hint::assert_unchecked`, and `unreachable_unchecked` for MIR's proven strict ops and missing returns (checked automatically by `ub_checks` under `debug_assertions`).
- Provide a minimal Rust runtime for allocation, aborts, and output; keep threads and other system calls refused, naming the unsupported construct.
- Test against Rattle's `tests/first_programs` (documenting which programs are refused and why), cross-check every translated function against Rattle's interpreter, and verify planted translator mistakes fail the test.
- Document plainly in README that Rattle's proof covers generic MIR while `quick-specialize` (unless verified by the verdict), `mir2rs`, and `rustc`/LLVM are tested.
