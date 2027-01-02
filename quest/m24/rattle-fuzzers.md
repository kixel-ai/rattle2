# [M] Port mir2llvm-fuzz and snek-ffi-fuzz differential fuzzers to native Rattle

## Goal

Port [`mir2llvm-fuzz`](/mir2llvm-fuzz/src) (5,735 prod LOC: seeded & deep Tier-2 MIR differential fuzzer comparing `mir2llvm -O0/-O3`/ThinLTO/allocators vs `mir2rs`, `mir2llvm-tv`, and Rattle's interpreter) and [`snek-ffi-fuzz`](/snek-ffi-fuzz/src) (4,383 prod LOC: Tier-3 random-API 7-language + web FFI differential fuzzer under ASan/UBSan) into native Rattle (`rattle/mir2llvm_fuzz` and `rattle/snek_ffi_fuzz`), removing the last two Rust verification binaries before Wave 5 retires the Rust toolchain workspace.

Non-goals: deleting Rust `mir2llvm-fuzz` or `snek-ffi-fuzz` yet (deleted together with all Rust toolchain crates in [`self-host-bootstrap-and-retire-rust-snek.md`](/quest/m24/self-host-bootstrap-and-retire-rust-snek.md)) or weakening fuzz coverage, negative controls, or determinism.

## Plan

Verified baseline on `main`:
- [`mir2llvm-fuzz`](/mir2llvm-fuzz/src) has 11 prod files (5,735 LOC) + 1 test file (303 LOC), depending only on `mir2llvm`, `mir2llvm-tv`, `mir2rs`, and `rattle-ir`.
- [`snek-ffi-fuzz`](/snek-ffi-fuzz/src) has 10 prod files (4,383 LOC) + 1 test file (239 LOC), depending only on `mir2llvm`, `mir2llvm-tv`, `rattle-ir`, `rattle-lower`, `snek-ffi`, `snek-manifest`, `serde_json`, and `toml`.

Implementation steps:

1. **Port `mir2llvm-fuzz` → `rattle/mir2llvm_fuzz`:**
   - Port deterministic PRNG, random MIR & `.rt` generator (including `--extremes` float min/max/NaN/sNaN cases, SIMD, atomics, ThinLTO/allocator modes), differential oracle (`mir2llvm` vs `mir2rs` vs `mir2llvm-tv` vs Rattle `interpret`), and failure shrinker/reproducer emitter using `rattle/rattle_ir`, `rattle/mir2rs`, `rattle/mir2llvm`, and `rattle/mir2llvm_tv`.
2. **Port `snek-ffi-fuzz` → `rattle/snek_ffi_fuzz`:**
   - Port random FFI API/contract generator and 7-language + web ASan/UBSan differential harness (including any coverage added by [`/quest/m12/expand-snek-ffi-fuzz-coverage.md`](/quest/m12/expand-snek-ffi-fuzz-coverage.md)) using `rattle/snek_ffi`, `rattle/mir2llvm`, and `rattle/mir2llvm_tv`.
3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR, conditional):** generator/oracle pure modules prove panic-free and memory-safe; hosted fuzzer executables prove conditional on `calls_with_children` external runtime axioms via `rattle verdict --mir`.
   - **Tested only:**
     - Run seeded `just fuzz-mir`, `just fuzz-mir --extremes`, and `snek-ffi-fuzz` through the native-Rattle binaries, confirming zero false positives on clean `main` AND confirming planted-bug negative controls (a deliberately wrong lowering / FFI marshaling fault) are caught identically to the Rust fuzzers.
     - Run `just fix`, `just docs`, and `nix develop --command quest gate just ci`.

## Required

- [Port mir2rs to proven native Rattle (preserving crates.io publication)](/quest/m24/rattle-mir2rs.md) - provides `rattle/mir2rs`
- [Port mir2llvm tool, ThinLTO, and hosted build driver to native Rattle](/quest/m24/rattle-mir2llvm-driver.md) - provides `rattle/mir2llvm`
- [Port mir2llvm-tv SMT translation validator to native Rattle](/quest/m24/rattle-mir2llvm-tv.md) - provides `rattle/mir2llvm_tv`
- [Port snek-ffi Python/Kotlin/Node generators and snek ffi pack to native Rattle](/quest/m24/rattle-snek-ffi-py-kt-node-pack.md) - provides `rattle/snek_ffi`

## Related

- [Expand snek-ffi-fuzz coverage across async cancellation, callbacks, and error paths](/quest/m12/expand-snek-ffi-fuzz-coverage.md) - keep fuzz surface aligned if `m12` lands first
- [Verify stage-1 == stage-2 self-hosting bootstrap and retire Rust snek](/quest/m24/self-host-bootstrap-and-retire-rust-snek.md) - cuts `just fuzz-*` and nightly workflows over and deletes Rust fuzzers

## Hosts

- linux - proves and runs native-Rattle `mir2llvm_fuzz` and `snek_ffi_fuzz` under ASan/UBSan and runs `just ci`
- x86_64
- aarch64
