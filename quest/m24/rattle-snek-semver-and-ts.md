# [S] Port snek-semver and snek-ts to proven native Rattle

## Goal

Port [`snek-semver`](/snek-semver/src/lib.rs) (1,464 prod LOC) and [`snek-ts`](/snek-ts/src/lib.rs) (736 prod LOC + [`shared.mjs`](/snek-ts/src/shared.mjs)) into two proven, zero-syscall native-Rattle crates (`rattle/snek_semver` and `rattle/snek_ts`) with byte-for-byte identical diff classifications, JSON diagnostics, and generated `.d.ts` / `.mjs` wrapper output compared to their Rust counterparts.

Non-goals: deleting Rust `snek-semver` or `snek-ts` yet (kept until Wave 5 cutover) or changing TypeScript ABI or semver classification rules (including deferred AnTT contract-body diffing in [`#839`](https://github.com/kixel-ai/snek/issues/839)).

## Plan

Verified baseline on `main`:
- [`snek-semver`](/snek-semver/src) is 1 prod file (1,464 LOC) + 1 test file (1,781 LOC), depending only on `rattle-ir`, `serde`, and `serde_json`.
- [`snek-ts`](/snek-ts/src) is 1 prod file (736 LOC) + `shared.mjs` + 1 test file (349 LOC), depending only on `serde`.

Implementation steps:

1. **Port `snek-semver` → `rattle/snek_semver`:**
   - Port full `.rpkg.zst` `Interface` + `program` enum-discriminant diffing, `fix`/`additive`/`breaking` phase classification, `sig.owner` / `From` / `TryFrom` / kwarg / variance rules, and `--json` report serialization (via `rattle/snek_json`).
   - Add `specs/Allows.antt` banning all syscalls and panics.
2. **Port `snek-ts` → `rattle/snek_ts`:**
   - Port TypeScript `.d.ts` and `.mjs` binding generation (including scoped `withView()`, `copyBytes`, `region.readBytes`/`write`/`fill`, fixed-size arrays, release-stable naming, and `shared.mjs` embedding via `include_bytes!` / `include_str!` once available, or a checked build-time byte module until [`kixel-ai/rattle#238`](https://github.com/kixel-ai/rattle/issues/238) lands).
   - Add `specs/Allows.antt` banning all syscalls and panics.
3. **Differential verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** `rattle/snek_semver` and `rattle/snek_ts` prove panic-free, memory-safe, and syscall-free via `just mir --upload snek_semver snek_ts`.
   - **Tested only:**
     - Run every `snek-semver` and `snek-ts` unit test fixture differentially against Rust `snek-semver` and `snek-ts`, asserting byte-for-byte identical JSON diffs, phase verdicts, and generated `.d.ts`/`.mjs` files across all web/Node packages.
     - Run `just fix`, `just docs`, and `nix develop --command quest gate just ci`.

## Required

- [Port rattle-ir and fixtures to proven native Rattle](/quest/m24/rattle-ir-and-fixtures.md) - provides `rattle/rattle_ir`

## Related

- [Port mir2llvm pure MIR-to-LLVM IR emitter to proven native Rattle](/quest/m24/rattle-mir2llvm-core.md) - consumes `rattle/snek_ts`
- [Port snek-release and snek ffi publish to native Rattle](/quest/m24/rattle-snek-release.md) - consumes `rattle/snek_semver`

## Hosts

- linux - proves `rattle/snek_semver` and `rattle/snek_ts`, runs differential tests, and runs `just ci`
- x86_64
- aarch64
