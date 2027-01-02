# [M] Port snek-semver and snek-ts to proven native Rattle and cut snek-ts over

## Goal

Port [`snek-semver`](/snek-semver/src/lib.rs) (1,464 prod LOC) and [`snek-ts`](/snek-ts/src/lib.rs) (736 prod LOC + [`shared.mjs`](/snek-ts/src/shared.mjs)) into two proven, zero-syscall native-Rattle crates (`rattle/snek_semver` and `rattle/snek_ts`) with byte-for-byte identical diff classifications, JSON diagnostics, and generated `.d.ts` / `Bindings` output, then cut **`snek-ts`** over immediately via committed zero-`build-dep` `snek rs emit --out` Rust (freshness-checked in `just ci` so fresh checkouts, `just fetch`, `snek/release.sh`, and `snek/package.nix` build with an empty `~/.cache/snek/mir`) behind a `mir2rs`-expressible JSON boundary and delete handwritten `snek-ts/src/lib.rs` in the same PR.

Non-goals: deleting Rust `snek-semver` yet (kept until Wave 5 so no throwaway `rattle_ir::Package` conversion/serialization shim is built for `Library::several` in `snek/src/ffi_publish.rs:1182-1217` or `read_v1`/`read_v2` in `snek/src/baseline.rs:93-101`), using `mir2rs::build()` inside `snek`'s Cargo graph (which would deadlock `just fetch` on an empty `~/.cache/snek/mir`), changing TypeScript ABI or semver classification rules (including deferred AnTT contract-body diffing in [`#839`](https://github.com/kixel-ai/snek/issues/839)), or deleting the thin committed `snek-ts` Cargo crate before Wave 5 retires Rust `snek`.

## Plan

Verified baseline on `main`:
- [`snek-semver`](/snek-semver/src) is 1 prod file (1,464 LOC) + 1 test file (1,781 LOC), depending only on `rattle-ir`, `serde`, and `serde_json`.
- [`snek-ts`](/snek-ts/src) is 1 prod file (736 LOC) + `shared.mjs` + 1 test file (349 LOC), depending only on `serde`.

Implementation steps:

1. **Port `snek-semver` → `rattle/snek_semver`:**
   - Port full `.rpkg.zst` `Interface` + `program` enum-discriminant diffing, `fix`/`additive`/`breaking` phase classification, `sig.owner` / `From` / `TryFrom` / kwarg / variance rules, and `--json` report serialization (via `rattle/snek_json`).
   - Add `specs/Allows.antt` and `proofs/Guarantee.antt` banning all syscalls and panics (plus `#![total]` where provable).
2. **Port `snek-ts` → `rattle/snek_ts` with a `mir2rs`-expressible JSON boundary:**
   - Port TypeScript `.d.ts` and `Bindings` table generation (including scoped `withView()`, `copyBytes`, `region.readBytes`/`write`/`fill`, fixed-size arrays, release-stable naming, `stripped`, and `shared.mjs` embedding via `include_bytes!` / `include_str!` once available, or a checked build-time byte module until [`kixel-ai/rattle#238`](https://github.com/kixel-ai/rattle/issues/238) lands).
   - Expose a `mir2rs`-safe boundary (no `impl IntoIterator`, `BTreeMap`, or `serde::Serialize` traits on generated types): JSON function-spec input → JSON `{ dts, bindings, declared }` output (where `bindings` carries the serialized `Bindings` table consumed by `mir2llvm/src/web/package.rs:86-92` and `snek-ffi/src/native.rs:704-735`), plus `stripped(&str) -> Result<String, String>`.
   - Add `specs/Allows.antt` and `proofs/Guarantee.antt` banning all syscalls and panics (plus `#![total]` where provable).
3. **Differential verification & zero-`build-dep` `snek-ts` cutover (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** `rattle/snek_semver` and `rattle/snek_ts` prove panic-free, memory-safe, and syscall-free via `just mir --upload snek_semver snek_ts`.
   - **Tested only:**
     - Run every `snek-semver` and `snek-ts` unit test fixture differentially against the Rust baseline, asserting byte-for-byte identical JSON diffs, phase verdicts, and generated `.d.ts`/`Bindings` tables across all web/Node packages.
     - Emit zero-`build-dep` `.rs` sources for `rattle/snek_ts` via `snek rs emit --out` into `snek-ts/` (zero `mir2rs` build-dependency so fresh clones, `just fetch`, `snek/release.sh`, and `snek/package.nix` build with an empty `~/.cache/snek/mir`), add a `just ci` freshness check that re-emits `rattle/snek_ts` and refuses any diff against the committed file, update the thin `snek-ts` adapter/callers (`mir2llvm/src/web/{package,typescript}.rs`, `snek-ffi/src/{lock,native}.rs`), port `snek-ts` unit/negative-control fixtures into Rattle tests, delete handwritten `snek-ts/src/lib.rs`, verify `cargo build -p snek --no-default-features --features ffi,llvm` succeeds with an empty `~/.cache/snek/mir`, and run `just fix`, `just docs`, and `nix develop --command just ci`.

## Required

- [Port rattle-ir and fixtures to proven native Rattle](/quest/m24/rattle-ir-and-fixtures.md) - provides `rattle/rattle_ir`

## Related

- [Port mir2llvm pure MIR-to-LLVM IR emitter to proven native Rattle](/quest/m24/rattle-mir2llvm-core.md) - consumes `rattle/snek_ts`
- [Port snek-release and snek ffi publish to native Rattle](/quest/m24/rattle-snek-release.md) - consumes `rattle/snek_semver`

## Hosts

- linux - proves `rattle/snek_semver` and `rattle/snek_ts`, runs differential tests, and runs `just ci`
- x86_64
- aarch64
