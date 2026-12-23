# [M] Port and prove Stage 3 kixel-net-route in native Rattle

## Goal

Port and prove Stage 3 of [`rattle/PORTING.md`](/rattle/PORTING.md) (`kixel-net::{route/{prefix,reader,relay,node}, goaway}` and `moq-net::{route, goaway}`, ~180 functions) in native Rattle, proving `#[total]` convergence, loop-freedom (`NoDup hops`), and specification-twin refinement (indexed `BTreeMap` prefix router matches a linear-scan reference), subsuming 28 Kani harnesses and bridging to Agda `route-algebra`, compiled via `mir2rs` and tested against `kixel-net` vectors and `just drift`.

## Plan

- Build on `kixel-net-core` (from [`quest/m2/moq-wire.md`](/quest/m2/moq-wire.md)) for lawful native `Path`, `Prefix`, `NodeId`, `Identity`, and `kio-clock` types; keep the crate sans-IO, single-owner (`&mut self`) where possible, and target-independent (omitting `#![targets("x86_64-linux")]`).
- Replace unsized `BTreeMap::range::<str, _>` lookups in `route/prefix.rs` with Rattle's `OrdQuery` / `KeyRange` (`&str` queries) and replace `Arc<[Hop; N]>` unsized coercions in `route/relay.rs` with slice/`Vec` construction per `rattle/PORTING.md` §1.3.
- Prove `#![never_panics]`, `#[total]` termination/convergence, loop-freedom (`NoDup hops`), and specification-twin refinement showing the indexed `BTreeMap` prefix router agrees with a simple linear-scan reference, subsuming the 28 Kani harnesses in `kixel-net/src/route/relay/proofs.rs` and bridging directly to `route-algebra`.
- Compile via `mir2rs` for 64-bit and 32-bit (`wasm32`/`armv7`), verify against Rattle's interpreter and `kixel-net` test vectors in debug (`ub_checks`), release, and ASan/Miri, confirm planted router/loop bugs fail proofs and differential checks, and track upstream `moq` files in `rattle/moq.tsv` for `just drift`.

## Required

- [Port and prove moq-net's sans-IO wire codecs via mir2rs](/quest/m2/moq-wire.md)

## Related

- [Export data-carrying enums, CopyWrapper slices, and zero-copy Vec buffers across mir2rs](/quest/m3/mir2rs-enums-buffers.md)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
