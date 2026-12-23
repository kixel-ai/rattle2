# [M] Generate the kongest crate via mir2rs and test it inside moq

## Goal

The Rust crate generated from our native Rattle `kongest` via `mir2rs` passes `moq`'s own `kongest`, `kuic`, and simulation tests in place of the original, with its instruction counts compared, and the maintainer can decide whether `moq` switches.

## Plan

- `moq` depends on `rs/kongest` by path, which a cargo patch doesn't replace. Copy the generated crate into that directory of a throwaway `moq` checkout (never committed) and keep `moq`'s `lab` controllers building against it.
- `mir2rs` can't yet give safe Rust a type that owns something, so extend it first: [kixel-ai/rattle2#14](https://github.com/kixel-ai/rattle2/issues/14).
- Run tests in debug (`ub_checks` active), release, and under ASan or Miri (to catch raw-pointer offset bugs); seeded simulations must match the original bit-for-bit.
- Compare with `swole sim` on `kuic`'s benches and explain each difference (expect ~0–1.3% fewer instructions in median cases).
- Build and test for `aarch64` and `wasm32-wasip1` too.
- List each public API change (newtypes / abort-on-panic) for `moq`'s next breaking release.
- End with a `Maintainer:` decision on moving the crate to `moq`.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64

## Required

- [Port kongest to native Rattle](/quest/m1/kongest-port.md) - the source to generate from
