# [M] Port rattle-lower to proven native Rattle

## Goal

Port [`rattle-lower`](/rattle-lower/src) (6,860 prod LOC) into a proven, zero-syscall native-Rattle crate `rattle/rattle_lower` — providing the single source of truth for whole-program monomorphization, lowering, export/ABI surface classification, and source-line attribution across `rattle/mir2rs`, `rattle/mir2llvm_ir`, `rattle/mir2llvm_tv`, and `rattle/snek_ffi` — and verify exact structural parity against Rust `rattle-lower` across all in-repo crates and the 208,911-function `compiler/cli/rattle` program.

Non-goals: deleting Rust `rattle-lower` yet (kept until Wave 5 cutover) or altering lowering semantics or refusal rules.

## Plan

Verified baseline on `main`:
- [`rattle-lower`](/rattle-lower/src) has 13 prod files (6,860 LOC) + 5 test files (1,525 LOC), depending only on `rattle-ir`, `snek-manifest`, `serde`, and `toml`.
- On `compiler/cli/rattle` (209 crates, 208,911 monomorphized functions), Rust `rattle-lower::mono::lower` runs in 2.32s and 2.0 GB peak RSS ([`quest/m19/README.md`](/quest/m19/README.md#plan)).

Implementation steps:

1. **Port all `rattle-lower` passes (`rattle/rattle_lower`):**
   - Port monomorphization (`mono`), witness/dispatch arm resolution, export/boundary surface classification (including any soundness fixes landed from [`/quest/m9/fix-rattle-lower-model-only-and-32bit-soundness.md`](/quest/m9/fix-rattle-lower-model-only-and-32bit-soundness.md)), 32-bit `needs_64bit` analysis, `stand-ins` / `model-only` guards, and source-line map lowering (`lines`).
   - Add `specs/Allows.antt` proving zero syscalls and zero panics across the pure lowering crate.
2. **Differential verification & performance check (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** `rattle/rattle_lower` proves panic-free, memory-safe, and syscall-free via `just mir --upload rattle_lower`.
   - **Tested only:**
     - Differential test comparing lowered monomorphized functions, layouts, surface decisions, and exact refusal errors of `rattle/rattle_lower` against Rust `rattle-lower` across all permanent crates, `.mir` fixtures, and refusal cases.
     - Benchmark monomorphizing the full 208,911-function `compiler/cli/rattle` package against Rust `rattle-lower`'s 2.32s / 2.0 GB RSS baseline and address any memory/time blowup before landing.
     - Run `just fix`, `just docs`, and `nix develop --command quest gate just ci`.

## Required

- [Port rattle-ir and fixtures to proven native Rattle](/quest/m24/rattle-ir-and-fixtures.md) - provides `rattle/rattle_ir`
- [Port snek-manifest and build proven snek_cli parser in native Rattle](/quest/m24/rattle-snek-manifest-and-cli-core.md) - provides `rattle/snek_manifest`

## Related

- [Port mir2rs to proven native Rattle](/quest/m24/rattle-mir2rs.md) - consumes `rattle/rattle_lower`
- [Port mir2llvm pure MIR-to-LLVM IR emitter to proven native Rattle](/quest/m24/rattle-mir2llvm-core.md) - consumes `rattle/rattle_lower`

## Hosts

- linux - proves `rattle/rattle_lower`, runs differential and 208k-function benchmarks, and runs `just ci`
- x86_64
- aarch64
