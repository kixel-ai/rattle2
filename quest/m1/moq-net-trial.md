# [M] Trial sans-IO moq-net and kixel-net in Rattle

## Goal

`rattle/PORTING.md` maps what stops Rattle from accepting `moq-net`'s sans-IO core (97k non-test LOC, `--no-default-features`) and `kixel-net` (11k LOC), settles the stand-in vs native strategy for `bytes::Bytes` and the remaining 12 sans-IO dependencies, counts functions needing proofs, and recommends the bottom-up port order.

## Plan

- Spike 3 confirmed `moq-net` is pure sans-IO under `--no-default-features` (**97,022 non-test LOC, 63.1%**, with `#![forbid(unsafe_code)]`; `moq-tokio` owns the 15.9k LOC OS/socket runtime, and neither `kuic` nor `moq-auth` is a dependency of `moq-net`).
- Run `kixel-net` and sans-IO `moq-net` (starting from the bottom-up wedge `coding/`, `ietf/`, `lite/`, `path`/`route`/`ledger`) through Rattle's Rust dialect and `tools/native` (`c0af881d`) with stand-ins, as a throwaway.
- For each of `moq-net`'s 13 sans-IO dependencies (`bytes`, `kixel-net`, `kio`, `flate2`, `hashbrown`, `rangemap`, `arrayvec`, `rand`, `serde`, `url`, `tracing`, `thiserror`, `num_enum`), decide between a small native Rattle version, a differentially tested stand-in, or thin Rust around the port.
- Explicitly settle the `bytes::Bytes` boundary for [wire codecs](/quest/m2/moq-wire.md) and later `model/` ports (slice/slab buffer in Rattle vs thin Rust stand-in, noting [moq-dev/moq#13170](https://github.com/moq-dev/moq/issues/13170)).
- Count functions needing proofs per module under `#![never_panics]`, and report any real panic found to `moq` (privately via `SECURITY.md` if remotely triggerable).

## Role

- advice - judging what to port, not building it

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64

## Related

- [Non-Bazel driver and pre-checked stdlib bundle](/quest/m1/toolchain.md) - `tools/native` migrator and fast non-Bazel checking
