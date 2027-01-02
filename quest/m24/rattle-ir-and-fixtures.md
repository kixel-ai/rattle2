# [M] Port rattle-ir and fixtures to proven native Rattle

## Goal

Port [`rattle-ir`](/rattle-ir/src/lib.rs) (7,025 prod LOC) and [`rattle-ir/fixtures`](/rattle-ir/fixtures) (976 prod LOC) into a proven, zero-syscall native-Rattle crate `rattle/rattle_ir` (plus `rattle/rattle_fixtures` test helper), decoding `.rpkg.zst` packages (with authenticated `ProvedMir`/`ConditionalMir`/`UnprovedMir` provenance enforcement) and hand-written `.mir` syntax, computing type instantiation/layout/join/arms/marks/modules/stdlib/unwind/surface/written, and matching Rust `rattle-ir` identically across every crate and fixture in the repository.

Non-goals: deleting Rust `rattle-ir` yet (kept until Wave 5 cutover), changing `.rpkg.zst` `SCHEMA_VERSION`, or coupling `rattle_ir` to host filesystem I/O (keep pure byte-slice decoding under `specs/Allows.antt` with zero syscalls; thin FS helpers stay separate).

## Plan

Verified baseline on `main`:
- [`rattle-ir`](/rattle-ir/src) has 21 prod files (7,025 LOC) + 8 test files (1,395 LOC): `arms`, `interface`, `join`, `layout`, `marks`, `modules`, `parse`, `pkg`, `proof`, `stdlib`, `surface`, `syntax`, `types`, `unwind`, `words`, `written`, depending only on `ruzstd`, `serde`, `serde_json`, and `sha2`.
- [`rattle/rattle_ir`] becomes the single source of truth for MIR syntax, layout, and surface classification across all self-hosted `m24` crates (`rattle_lower`, `mir2rs`, `mir2llvm`, `mir2llvm_tv`, `snek_ffi`, `snek_semver`).

Implementation steps:

1. **Port core MIR model, parser, and `.rpkg.zst` decoder (`rattle/rattle_ir`):**
   - Port `syntax`, `interface`, `pkg` (using `rattle/snek_json` and `rattle/snek_zstd`, enforcing fail-closed `SCHEMA_VERSION` and `ProvedMir`/`ConditionalMir`/`UnprovedMir` provenance checks landed in [`/quest/m12/authenticated-proved-mir-handoff.md`](/quest/m12/authenticated-proved-mir-handoff.md)), and `parse` (hand-written `.mir` parser for tests and `mir2llvm` fixtures).
   - Port `types`, `layout` (all 64-bit, 32-bit, and big-endian layouts), `join`, `arms`, `marks`, `modules`, `stdlib`, `unwind`, `surface`, `words`, `written`, and pure `proof` hash/sibling verification (using `rattle/sha256`).
   - Add `specs/Allows.antt` proving zero syscalls and zero panics across the entire pure `rattle_ir` library.
2. **Port `rattle-ir/fixtures` → `rattle/rattle_fixtures`:**
   - Port programmatic MIR builders and fixture helpers used by `rattle_lower`, `mir2rs`, `mir2llvm`, `mir2llvm_tv`, and `snek_ffi` unit tests.
3. **Differential verification & performance check (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** `rattle/rattle_ir` proves panic-free, memory-safe, and syscall-free via `just mir --upload rattle_ir`.
   - **Tested only:**
     - Differential test decoding every committed `.rpkg.zst` in `snek` plus every `.mir` fixture in `mir2llvm/tests/*.mir` and comparing normalized AST, `Interface`, layouts (64-bit, 32-bit, i686, s390x, wasm32), `surface`, `unwind`, and `written` outputs against Rust `rattle-ir` — plus negative controls for corrupt zstd, unknown schema versions, mismatched sibling hashes, and `UnprovedMir` refusal.
     - Benchmark `rattle_ir` parsing the 160 MB `compiler/cli/rattle` package JSON against Rust `rattle-ir`'s recorded 1.21s baseline ([`quest/m19/README.md`](/quest/m19/README.md#plan)) and fix any algorithmic regression before landing.
     - Run `just fix`, `just docs`, and `nix develop --command quest gate just ci`.

## Required

- [Consume authenticated MirFile header and conditional verdict --mir from kixel-ai/rattle](/quest/m12/authenticated-proved-mir-handoff.md) - defines `MirFile` provenance (`ProvedMir`/`ConditionalMir`/`UnprovedMir`) in `rattle-ir/src/pkg.rs` and `rattle verdict --mir` inherited by Waves 2–4
- [Prove termination (#![total]), add TOML limits/spans, and tighten JSON escapes in snek_json and snek_toml](/quest/m24/harden-snek-json-and-toml.md) - hardens `rattle/snek_json` (`#![total]`, compact escapes, native throughput baseline) before Wave 2 builds on it
## Related

- [Port rattle-lower to proven native Rattle](/quest/m24/rattle-lower.md) - primary downstream consumer of `rattle/rattle_ir`

## Hosts

- linux - proves `rattle/rattle_ir`, runs differential and 160 MB parse benchmarks, and runs `just ci`
- x86_64
- aarch64
