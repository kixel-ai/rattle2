# [S] Keep DEFLATE's fixed tables as constants

## Goal

A new decoder of [`flate`](/rattle/flate) reads a group of one tiny frame in no more CPU time than `flate2` took, 0.6 µs, and no caller has to change. Today it takes 1.5 µs, since each decoder makes the tables of the fixed codes when it first needs them.

## Plan

- [`tables`](/rattle/zlib/inflate/src/lib.rt) calls `Tables::fixed` for each decoder: 29,000 instructions for tables that are always the same. Give it a `static` instead, beside the fixed lengths in [`common`](/rattle/zlib/common/src/tables.rt), and borrow that for a block of kind 1.
- `Tables` owns memory on the heap, and its size follows the input's. So let `Tables` borrow, or give `symbols` a view of one, whichever changes less of the proof. Use one size of the fixed table, the smallest. Then a decoder that only reads fixed codes asks for no memory for tables, so say so in the bound that [`Flow`](/rattle/flate/flate_inflate/src/flow.rt) proves.
- A script writes the constants from what `Tables::fixed` makes. **Prove** `specs.IsFixed` of them, by evaluation and in parts if one goal is too large. Keep `Tables::fixed` only if that proof needs it.
- [`rattle/zlib`](/rattle/zlib) is a changed copy of Rattle's example, so bring [`changes.patch`](/rattle/zlib/changes.patch) up to date.
- **Measure** `parity/flate`'s benchmark of reading before and after: groups of one tiny frame, `group_inflate`, long frames, and frames with codes of their own, which may not get slower. Say how much the constants add to a program.
- **Plant** one wrong entry in the constants, and see the proof fail.

A `Decoder::reset` in [`rattle-model`](/model), which the issue also names, is a new public function and isn't in this.

## Closes

- [Read groups of tiny frames without making the fixed Huffman tables for each](https://github.com/kixel-ai/rattle2/issues/204)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
