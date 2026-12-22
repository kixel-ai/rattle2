# [L] Port and prove moq-net's sans-IO wire codecs via mir2rs

## Goal

`moq-net`'s bottom-up sans-IO wire core (`coding/{varint,encode,decode}`, `ietf/` and `lite/` message codecs, and `path`/`route`/`ledger` — ~13.8k non-test LOC, zero `unsafe`) is ported to native Rattle, proved `#[total]` (zero panics, zero OOB reads, guaranteed termination on hostile peer bytes) with wire round-trip invariants, compiled via `mir2rs`, and tested against `moq-net`'s unit and fuzz vectors.

## Plan

- Use the `tools/native` migrator from [toolchain](/quest/m1/toolchain.md) (if landed) and the stand-in decisions from [the sans-IO trial](/quest/m1/moq-net-trial.md) to port `coding/`, `ietf/`, `lite/`, and `path`/`route`/`ledger` inside `rattle2`, tracking `moq`'s `main` with `just drift` (from [kongest-port](/quest/m1/kongest-port.md) if landed, or adding the manifest check here).
- Keep the port strictly sans-IO (zero `tokio`, `kuic`, or `moq-auth` dependencies) and omit `#![targets("x86_64-linux")]` so the crate's own function proofs hold over 32-bit and 64-bit `usize` (while `mir2rs` keeps `.strict` arithmetic checked on `wasm32`).
- Prove `#[total]` parsing and encoding on arbitrary hostile byte slices plus round-trip `decode(encode(msg)) == Ok(msg)` for core wire messages; confirm planted parser/bounds bugs fail verification and differential interpreter checks.
- Compile via `mir2rs` for 64-bit and `wasm32`, run `moq-net`'s codec tests and fuzz corpora in debug (`ub_checks`), release, and ASan/Miri, and compare `swole` instruction counts against Rust `moq-net`.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64

## Required

- [Translate Rattle MIR to unsafe Rust](/quest/m1/mir2rs.md) - compiles the proven MIR to Rust
- [Trial sans-IO moq-net and kixel-net in Rattle](/quest/m1/moq-net-trial.md) - settles `bytes::Bytes` and dependency stand-in boundaries before porting

## Related

- [Non-Bazel driver and pre-checked stdlib bundle](/quest/m1/toolchain.md) - `tools/native` migrator if landed
- [Port kongest to native Rattle](/quest/m1/kongest-port.md) - `just drift` manifest helper if landed
