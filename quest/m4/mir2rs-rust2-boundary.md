# [M] Export plain value structs, slice stand-ins, and richer boundary types in mir2rs

## Goal

Extend `rattle/mirtext` and `mir2rs` to emit plain `pub`-field Rust value structs (so `rust2-ffi` maps DTOs to zero-alloc records across TypeScript and FFI languages instead of opaque heap handles), slice-capable `[stand-ins]` (`&[u8]`, `&mut [u8]`, status/result scalars) so Rattle can call Rust crypto/deflate/RNG directly, and `[u8; N]`, tuples, `String`/`&str`, `Vec<T>`, crate-enum `TryFrom::Error`, and callbacks carrying crate types or `Vec<u8>`.

## Plan

- For public Rattle structs whose fields are all `pub`, carry no ghost invariant, have no custom `Drop`, and recursively map to boundary types, generate plain Rust structs with `pub` fields (`#[derive(Clone, Debug, PartialEq, Eq)]` where lawful) instead of opaque `UnsafeCell` handles, while continuing to keep invariant-bearing or `Drop` structs opaque.
- Extend `[stand-ins]` in `mir2rs/src/boundary.rs` beyond scalar primitives to allow `&[u8]`, `&mut [u8]`, and scalar/error returns across the MIR↔Rust stand-in boundary (refusing unsupported pointer/borrowing patterns by name), unblocking direct calls to Rust AEAD/HMAC/`rustls`, `zlib-rs`/`flate2`, `fastbloom`, and OS RNG.
- Add safe boundary conversions for `[u8; N]`, tuples, `String` / `&str`, `Vec<T>` (for supported element types), crate error enums in `TryFrom::Error`, and callbacks (`&mut dyn FnMut` / `&dyn Fn`) taking crate value types or `Vec<u8>` (still refusing retained callbacks or linear types because safe Rust has `core::mem::forget`).
- Exercise every new boundary form and refusal case in `rattle/boundary`, `mir2rs/tests/refuse.rs`, and `mir2rs/tests/planted.sh`, verifying debug (`ub_checks`), release, ASan (leak check), Miri (strict provenance & stacked borrows), `wasm32-wasip1`, and `armv7`.

## Related

- [Generate mir2rs Rust output at build time instead of committing mir.rs](/quest/m4/build-time-codegen.md)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
