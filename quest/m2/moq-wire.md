# [L] Port and prove moq-net's sans-IO wire codecs via mir2rs

## Goal

`kixel-net`'s core (`path/{parts,mod,prefix}`, `identity`, `node`, `rate`, `auth::Grant`, plus a small native `.rt` `kio-clock` stand-in) and `moq-net`'s bottom-up sans-IO wire core (`coding/`, pure `ietf/` and `lite/` message codecs excluding stateful `ietf/request_update` and `PeerSetupState`/`PeerImplementation`, `path`, `ledger`, `model/time`, `model/object`, `version`, `error`, and pure `setup` — Stages 1–2 of [`rattle/PORTING.md`](/rattle/PORTING.md), ~925 fns total, zero `unsafe`; `route` follows in Stage 3 `kixel-net-route`) are ported to native Rattle, proved `#[total]` (zero panics, zero OOB reads, guaranteed termination on hostile peer bytes) with wire round-trip invariants, compiled via `mir2rs`, and tested against `kixel-net` and `moq-net`'s unit and fuzz vectors.

## Plan

- First build the small native `.rt` `kio-clock` stand-in (`Instant`, `Wall`, `Deadline`, differentially tested against `kio::clock`) and `kixel-net-core` (`path/{parts,mod,prefix}`, `identity`, `node`, `rate`, `auth::Grant` with entropy injected from Rust) so `moq-wire` gets lawful native `Instant`/`Path`/`Prefix`/`NodeId`/`Identity` keys.
- Use the `tools/native` migrator from [toolchain](/quest/m1/toolchain.md) (if landed) and the stand-in decisions from [`rattle/PORTING.md`](/rattle/PORTING.md) (no `bytes::Bytes` stand-in in Rattle; pure `&[u8]`/`Vec<u8>` codecs with `model/time.rs` and `model/object.rs` included; stateful `ietf/request_update`, `PeerSetupState`/`PeerImplementation`, and `route` excluded) to port `moq-wire` inside `rattle2`, tracking `moq`'s `main` with `just drift` (from [kongest-port](/quest/m1/kongest-port.md) if landed, or adding the manifest check here).
- Keep the port strictly sans-IO (zero `tokio`, `kuic`, or `moq-auth` dependencies) and omit `#![targets("x86_64-linux")]` so the crate's own function proofs hold over 32-bit and 64-bit `usize` (while `mir2rs` keeps `.strict` arithmetic checked on `wasm32`).
- Prove `#[total]` parsing and encoding on arbitrary hostile byte slices plus round-trip `decode(encode(msg)) == Ok(msg)` for core wire messages; confirm planted parser/bounds bugs fail verification and differential interpreter checks.
- Compile via `mir2rs` for 64-bit and `wasm32`, run `moq-net`'s codec tests and fuzz corpora in debug (`ub_checks`), release, and ASan/Miri, and compare `swole` instruction counts against Rust `moq-net`.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64

## Required

- [Translate Rattle MIR to unsafe Rust](/quest/m1/mir2rs.md) - compiles the proven MIR to Rust

## Related

- [Non-Bazel driver and pre-checked stdlib bundle](/quest/m1/toolchain.md) - `tools/native` migrator if landed
- [Port kongest to native Rattle](/quest/m1/kongest-port.md) - `just drift` manifest helper if landed
