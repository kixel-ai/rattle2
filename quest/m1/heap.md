# [L] Translate programs that allocate and drop

## Goal

Rattle programs using `Box`, `Vec`, enums, closures and `dyn` compile to C, run their drops in the same order as Rattle's interpreter, and leak nothing under ASan.

## Plan

- Translate the MIR after Rattle's specializer (`compiler/backend/passes/quick-specialize`, whose `pack.rt` writes MIR back for other backends), so the translator sees no generics. Only `dyn` tables remain.
- A small C runtime supplies page mapping, aborts and output. Threads and other system calls stay refused.
- Use programs from Rattle's `tests/first_programs` as the test set, and list which ones are refused and why.

## Required

- [Spike](/quest/m0/spike.md) - the printer, the translator and the checks it extends
