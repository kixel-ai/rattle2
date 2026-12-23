# [L] Spike proving Rattle's core and alloc for 32-bit targets (wasm32 and armv7)

## Goal

Empirically test proving Rattle's own `core` and `alloc` standard libraries for 32-bit `pointer_size` inside `rattle/sandbox.sh` so `wasm32` and `armv7` can gain genuine end-to-end MIR proofs (and unlock unchecked 32-bit arithmetic in `mir2rs` instead of checked overflow aborts), producing either a working 32-bit stdlib proof bundle or an exact catalog of upstream stdlib blockers.

## Plan

- Inspect how Rattle's pinned stdlib (`core` and `alloc`) currently assumes 64-bit `pointer_size` (e.g. `#![targets]`, `usize` lemmas, `alloc` layout bounds) inside `rattle/sandbox.sh --offline`.
- Attempt a 32-bit (`wasm32` / 32-bit `usize`) stdlib proof run, fixing or cataloging every failing lemma/assumption in `core` and `alloc` without altering Anthropic's trusted AnTT kernel.
- If a 32-bit bundle proves cleanly, measure proof time, wire a gated `32-bit-proved` mode in `mir2rs` (comparing `swole sim` / QEMU instruction counts and `.wasm` size with unchecked vs checked 32-bit ops on `comb`, `rangemap`, `moq_wire`, and `slab`), and verify planted 32-bit overflow bugs are refused by Rattle!
- Document exact proven vs tested boundaries and proof times in a report under `rattle/`.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
