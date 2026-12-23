# [M] Spike one proven Rattle core end-to-end across Rust, Web TypeScript, and Python via rust2-ffi

## Goal

Prove the single-source MoQ pipeline end-to-end by exporting a real proven Rattle crate (`moq_wire` plus `slab` or `kixel_relay` once landed) through `mir2rs` into `rust2-ffi` (`--target wasm32-wasip1 --features web` for browser TypeScript, `--features python` for Python, and the C header), running a shared cross-language round-trip and benchmark suite, and measuring exact `.wasm` size, boundary calls per frame, and buffer copies.

## Plan

- Pin `kixel-ai/rust2`'s `ffi` exporter (from flake or pinned revision) and write a thin Rust facade crate over `mir2rs`'s generated `moq_wire` (and `slab` if available) exposing value structs, enums, and `Vec<u8>` codecs with zero `rust2-ffi` refusals.
- Run `rust2-ffi` to generate C, Python, and Web TypeScript (`web/` ES modules over `wasm32-wasip1` `.wasm`), and run an automated cross-language test verifying identical encode/decode outputs across Rust, browser/Node TypeScript, and Python on the same vector corpus.
- Measure and report: raw and gzipped `.wasm` size, boundary crossings per message/frame, bytes copied at the JS↔WASM and Python↔C boundaries, and any remaining `mir2rs` ↔ `rust2-ffi` friction points.
- Clearly distinguish what is proven (Rattle MIR only) from what is tested (`mir2rs`, `rust2-ffi`, `wasm32`/Python runtime).

## Required

- [Export plain value structs, slice stand-ins, and richer boundary types in mir2rs](/quest/m4/mir2rs-rust2-boundary.md)

## Related

- [Deduplicate generic MIR functions in mir2rs to shrink WASM bundles](/quest/m4/mir2rs-generic-dedup.md)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
