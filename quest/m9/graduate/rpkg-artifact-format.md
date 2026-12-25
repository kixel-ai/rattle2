# [L] Replace text program.mir and interface.txt with typed .rpkg.zst bundles

## Goal

`rattle/mirtext` emits one canonical, schema-versioned zstd-compressed JSON bundle (`<sha256>.rpkg.zst`, committed as a single `mir/rpkg.sha256` digest) directly from Rattle's compiler `codegen::Unit` and `resolve::Interface`, retiring text `program.mir` and `mir/interface.txt` as committed/uploaded crate artifacts and deleting source-span alias splicing (`written.rt`), `rattle-ir`'s `interface.rs` and `surface.rs` text parser, and `refuse_alias` failures before `mir.moq.dev` cutover and `kodecs`/`moq` graduation.

Non-goals: changing Rattle's proof boundary (Rattle still proves 64-bit MIR; `mirtext` and `rattle-ir` remain tested only), changing `api.json` FFI compatibility locks, deleting `mirtext list`/`slice` used by `rattle/print.sh` and the interpreter, or removing hand-written MIR text fixture parsing (`rattle-ir/src/typed/instead.mir`, `mir2llvm/tests/*.mir`, `snek-ffi/src/leaf/test.rs`).

## Plan

Decided 2026-12-25:
- ✅ Replace text `program.mir` + `mir/interface.txt` as the committed/cached/uploaded crate artifact with one canonical zstd-compressed JSON bundle (`<sha256>.rpkg.zst`, deterministic sorted keys, schema-versioned) and an on-demand `snek inspect mir` text renderer (rejected: keeping text `program.mir` + `interface.txt` in git/R2; custom binary encoding requiring separate codecs in Rattle and Rust).
- ✅ Land `.rpkg.zst` before `mir.moq.dev` cutover and Slice #1 graduation so R2, `moq-dev/kodecs`, and `moq-dev/moq` start directly on `.rpkg.zst` + `mir/rpkg.sha256` without a legacy dual-format migration (rejected: shipping `.mir.zst` + `interface.txt` to R2/downstream first and migrating later).

- **Direct typed extraction in [`rattle/mirtext`](/rattle/mirtext):**
  - Add a `mirtext package` subcommand emitting one deterministic, sorted-key JSON document (`schema_version`, `program`, `interface`, `targets`) directly from Rattle's `codegen::Unit`, `mir::*`, `mir_library::Bodies` hints, and `resolve::Interface` (`types::Table` resolved `TyTree`s with type aliases already expanded, `Send`/`Sync`, `Drop`, `Owns`, and trait impls).
  - Read `.rt` `syntax::File` strictly for source-only metadata not present in `resolve::Interface`: doc comments, parameter names, `pub` visibility, `#[total]`/`#[partial]`/`#[repr]`/`#[derive]`/`#![targets]`, `ghost` field markers, contract clause keywords (`requires`, `total_if`), and `extern "Rattle"` source lines (for `imports.axioms`).
  - **Keep** `mirtext list` and `mirtext slice` (which [`rattle/print.sh`](/rattle/print.sh) calls to discover `From`/`TryFrom` conversions and cut slices for `rattle/interpret`), while deleting [`rattle/mirtext/src/written.rt`](/rattle/mirtext/src/written.rt) and text `interface.txt` emission.
  - Add `snek inspect mir <crate>` in Rust to render the exact MIR text grammar read by `rattle/mir2wasm` (`src/parse.rt`) and `rattle/corpus/answers.py` (plus human debugging / `shown.mir`) directly from a loaded `.rpkg.zst` bundle, so `rattle/mir2wasm` and the corpus pipeline stay working with zero `program.mir` in git or R2.
- **Schema-versioned loader in [`rattle-ir`](/rattle-ir):**
  - Add a compact `serde_json` deserialization loader (`pkg.rs`) that refuses unknown `schema_version`s or missing fields loudly, deleting [`rattle-ir/src/interface.rs`](/rattle-ir/src/interface.rs)'s text parser, [`rattle-ir/src/surface.rs`](/rattle-ir/src/surface.rs)'s lexer/parser, `refuse_alias`, and [`rattle-ir/src/proof.rs`](/rattle-ir/src/proof.rs)'s dual-file mismatch checks.
  - **Keep** [`rattle-ir/src/parse.rs`](/rattle-ir/src/parse.rs) strictly for hand-written MIR text fixtures embedded or tested in-repo ([`rattle-ir/src/typed/instead.rs`](/rattle-ir/src/typed/instead.rs)'s `instead.mir`, `mir2llvm/tests/{small,local,wide}.mir`, `snek-ffi/src/leaf/test.rs`) — never on the production crate-loading path.
  - Because `resolve::Interface` expands type aliases directly into resolved `ItemId` `TyTree`s, eliminate string-based source-to-MIR name re-alignment across `mir2rs`, `mir2llvm`, `mir2js`, and `snek-ffi`.
- **Single committed hash per crate (`mir/rpkg.sha256`):**
  - Replace committed `rattle/*/mir/program.sha256` and `rattle/*/mir/interface.txt` with one content-addressed `mir/rpkg.sha256` (zstd-compressed as `<sha256>.rpkg.zst` in `~/.cache/snek/mir/` and release storage; keep `api.json` where FFI lock checks exist and optional `lines.sha256` where debug line maps exist).
  - Update `snek` (`mir.rs`, `repo.rs`, `plan.rs`), `mir2rs/src/config.rs`, `mir2llvm/src/library.rs`, `mir2js/src/config.rs`, and `snek-ffi` to load `.rpkg.zst` via `rattle-ir`.
- **Proven vs tested & verification:**
  - **Proven** by Rattle (64-bit MIR): each crate's proven MIR remains unchanged.
  - **Tested only:** `mirtext` JSON extraction, `rattle-ir` `.rpkg` decoding, `snek inspect mir` text rendering, and all downstream backends.
  - Re-extract `.rpkg.zst` for all translated crates, confirm identical interpreter differential replay across `mir2rs`, `mir2llvm`, `mir2js`, and `snek-ffi`, verify `snek inspect mir` output round-trips through `rattle/mir2wasm` and `rattle/corpus`, add a regression test exporting a function whose signature uses a type alias (previously refused by `refuse_alias`), and add unit tests verifying loud refusal on bad `schema_version`, corrupted JSON, mismatched `rpkg.sha256`, and dropped `#[total]`/`ghost` metadata without adding mutant hooks.

## Related

- [Fetch MIR and stdlib over unauthenticated HTTPS with Cloudflare R2 upload](/quest/m9/graduate/mir-https-r2.md) - uploads and fetches `<sha256>.rpkg.zst` from `mir.moq.dev`
- [Zero-build-dep Rust generation and crates.io .rs materialization](/quest/m9/graduate/crates-io-materialize.md) - keys `snek rs emit` and `build.rs` on `mir/rpkg.sha256`
- [Lift ExportSchema and EffectTable into rattle-ir for mir2llvm, mir2js, and snek-ffi](/quest/m13/rattle-ir-export-schema.md) - builds directly on typed `rpkg` interface trees

## Hosts

- linux - running `mirtext` with Rattle to re-extract `.rpkg.zst` requires x86-64 Linux
- x86_64
