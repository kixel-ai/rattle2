# [M] Implement proven native-Rattle snek_json and snek_toml crates

## Goal

Write two permanent, zero-syscall, panic-free native-Rattle foundation crates — `rattle/snek_json` (replacing `serde_json` across `rattle-ir`, `snek-semver`, `snek-ffi`, `snek-release`, and `snek`) and `rattle/snek_toml` (replacing `toml` and `toml_edit` across `snek-manifest`, `rattle-lower`, `mir2rs`, `mir2llvm`, `snek-release`, and `snek`) — proved in Rattle MIR with `specs/Allows.antt` (`no_more` / `allocations`, zero syscalls) and differentially verified against Rust `serde_json`, `toml`, and `toml_edit` on all in-repo `.rpkg.json`, `snek.toml`, and `Cargo.toml` files.

Non-goals: porting shadow-port `rattle/moq_json` (RFC 7396 track codec slated for graduation to `moq-dev/moq`), implementing a general-purpose `serde` reflection framework, or modifying existing Rust crates yet.

## Plan

Verified baseline on `main`:
- `snek` uses `serde_json` with `float_roundtrip` and `unbounded_depth` (to parse deeply nested `.rpkg.json` MIR trees without stack overflow), `toml` (strict parsing with unknown-key rejection), and `toml_edit` (format-preserving `Cargo.toml` version/dependency bumps in `snek-release/src/bump.rs`).
- `rattle/snek_json` and `rattle/snek_toml` have zero external waits and can land immediately.

Implementation steps:

1. **`rattle/snek_json` (RFC 8259 streaming & DOM parser + serializer):**
   - Implement an explicit-stack (non-recursive, immune to stack overflow on deeply nested MIR trees while enforcing explicit caller-configured depth/size bounds) JSON parser and streaming reader/writer (`Reader`, `Writer`, `Value`).
   - Support exact IEEE-754 `f64` roundtrip parsing/formatting (matching `serde_json`'s `float_roundtrip`, reusing proven `core` float/int helpers), full UTF-8 / UTF-16 surrogate-pair escape handling, and structured parse errors with byte/line/column offsets.
   - Add `specs/Allows.antt` banning all syscalls and panics, plus `#[macro_derive]` helper macros if helpful for typed struct encode/decode boilerplate without proc macros.
2. **`rattle/snek_toml` (TOML 1.0 parser + format-preserving editor):**
   - Implement a strict TOML 1.0 parser (`Document`, `Table`, `Value`) rejecting duplicate keys, invalid escapes, and malformed dates/numbers, plus strict typed-struct extraction helpers that fail closed on unknown keys (matching `#[serde(deny_unknown_fields)]` used by `snek-manifest`).
   - Implement format-preserving AST/span editing (`DocumentMut`) sufficient for `snek-release/src/bump.rs` (updating `[package].version`, `[workspace.package].version`, `[dependencies]`/`[workspace.dependencies]` versions, and `[release]` entries while preserving comments, whitespace, and key ordering).
   - Add `specs/Allows.antt` banning all syscalls and panics.
3. **Differential verification & performance check (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** `rattle/snek_json` and `rattle/snek_toml` prove panic-free, memory-safe, and syscall-free via `just mir --upload snek_json snek_toml`.
   - **Tested only:**
     - Differential tests comparing `snek_json` against `serde_json` across a corpus of valid/malformed JSON, NaN/float roundtrips, surrogate pairs, deeply nested trees, and real `.rpkg.json` files (including 160 MB `compiler/cli/rattle` JSON parse latency benchmarked against `serde_json`).
     - Differential tests comparing `snek_toml` against `toml` across all 266 in-repo `snek.toml` files + root `snek.toml` + every workspace `Cargo.toml`, and comparing `DocumentMut` edits against `toml_edit` on `snek-release` bump fixtures.
     - Run `just fix`, `just docs`, and `nix develop --command quest gate just ci`.

## Related

- [Port snek-manifest and build proven snek_cli parser in native Rattle](/quest/m24/rattle-snek-manifest-and-cli-core.md) - immediate consumer of `rattle/snek_toml`
- [Port rattle-ir and fixtures to proven native Rattle](/quest/m24/rattle-ir-and-fixtures.md) - immediate consumer of `rattle/snek_json`
- [Port snek-release and snek ffi publish to native Rattle](/quest/m24/rattle-snek-release.md) - consumer of format-preserving `rattle/snek_toml`

## Hosts

- linux - proves `rattle/snek_json` and `rattle/snek_toml`, runs differential tests, and runs `just ci`
- x86_64
- aarch64
