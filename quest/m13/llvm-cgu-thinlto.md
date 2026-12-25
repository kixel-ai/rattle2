# [L] Per-crate CGU splitting, stable symbols, and ThinLTO caching in mir2llvm

## Goal

`mir2llvm` partitions monomorphized functions into deterministic, content-addressed per-crate codegen units with stable hashed symbol names and ThinLTO incremental caching, cutting `moq_wire` edit rebuilds from 8.3–9.8 s to under 1 s at `-O3` (and under 0.25 s at `-O0`) while preserving bit-for-bit reproducible multi-target libraries, runtime speed, and `--debug` DWARF/CodeView line info.

Non-goals: changing `mir2rs`, linking Rust crates directly via Cross-Language LTO, or relaxing target symbol-visibility checks.

## Plan

- **Deterministic content/signature-stable symbol naming ([`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs)):**
  - Replace BFS discovery-order function numbering (`@f0.foo`, `@f1.bar`, ...), which shifts every downstream symbol name and busts 100% of caches on any single edit, with deterministic mangled symbols keyed by canonical `(path, canonical_generic_args)` hash (`@r.<crate>.<short>.<hash8>`), sorting items deterministically before emission.
  - Keep exported C symbols (`[c.exports]`) and `--debug` DWARF/CodeView subprogram names/lines unchanged.
- **Per-crate CGU partitioning and content-addressed cache ([`mir2llvm/src/library.rs`](/mir2llvm/src/library.rs), [`mir2llvm/src/tools.rs`](/mir2llvm/src/tools.rs)):**
  - Split monomorphized functions by origin crate (putting Rattle stdlib crates `core`, `alloc`, `std`, `heap`, `os`, `global` into shared stdlib CGUs reused across `moq_wire`, `moq_track`, `flate`, and multi-crate `snek ffi` libraries, and bucketing large crates deterministically into ~64-function CGUs).
  - Cache compiled CGU artifacts under `~/.cache/snek/llvm/` keyed by `sha256(target_triple, cpu, opt_level, facts, is_checked, is_sanitized, has_debug, llvm_version, normalized_cgu_ir)`.
- **Fast `-O0` and `-O3` ThinLTO pipelines:**
  - **`-O0`:** run parallel `llc -O0` only on dirty CGUs, linking cached `.o` files directly via `ld.lld`/`ld64.lld`/`lld-link` and archiving with `llvm-ar rcsD`.
  - **`-O3`:** run per-CGU `opt -passes="thinlto-pre-link<O3>" --thinlto-bc` (cached per CGU), then run ThinLTO internalization + cross-CGU inlining + parallel codegen (`ld.lld --thinlto-cache-dir=... --thinlto-jobs=...` for shared libraries; `llvm-lto2` or ThinLTO backend `.o` outputs archived deterministically via `llvm-ar rcsD` for portable static `.a`/`.lib` archives) so cross-crate inlining (`core::slice::len`, `moq_coding` into `moq_wire`) stays intact and export-list hiding (`internalize-public-api-list`) still passes `check_names` and `check_calls`.
- **Verification (tested, not proven):**
  - Benchmark `moq_wire` and `moq_track` cold and single-function-edit builds at `-O0` and `-O3`, plus runtime instructions/cycles (`just llvm-bench`) confirming no runtime regression vs monolithic `-O3`.
  - Verify bit-for-bit identical `.so`/`.dylib`/`.dll`/`.a`/`.lib` outputs between cold builds, warm incremental builds, and across hosts (`x86_64-linux`, `aarch64-linux`, `aarch64-macos`), both with and without `--debug`.
  - Plant cache-key mistakes (omitting `target`/`cpu`, `facts`, or `has_debug` from the CGU key, and leaving an internal symbol visible) and confirm tests catch each one.

## Related

- [Shared MIR optimization middle-end and scalar-peer hook in rattle-ir](/quest/m13/rattle-ir-middle-end.md) - reduces function count and `alloca` volume before CGU splitting
- [WebAssembly (wasm32) codec backend in mir2llvm](/quest/m13/llvm-wasm32.md) - reuses the same CGU and symbol infrastructure
- [Write the C functions of snek ffi in Rattle](/quest/m13/ffi-glue-c.md) - major beneficiary of shared stdlib CGUs across multi-crate FFI libraries

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for cross-host byte-identity and Apple linker checks
