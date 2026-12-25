# [L] Per-crate CGU splitting, stable symbols, and ThinLTO caching in mir2llvm

## Goal

`mir2llvm` partitions monomorphized functions into deterministic, content-addressed per-crate codegen units with stable hashed symbol names and ThinLTO incremental caching, cutting `moq_wire` shared-library edit rebuilds from 8.3–9.8 s to under 1 s at `-O3` (and under 0.25 s at `-O0`) while preserving bit-for-bit reproducible multi-target shared and static libraries, full `-O3` runtime speed (including cross-CGU inlining and vectorization), and `--debug` DWARF/CodeView line info.

Non-goals: changing `mir2rs`, linking Rust crates directly via Cross-Language LTO, or relaxing target symbol-visibility checks.

## Plan

- **Deterministic content/signature-stable symbol naming ([`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs)):**
  - Replace BFS discovery-order function numbering (`@f0.foo`, `@f1.bar`, ...), which shifts every downstream symbol name and busts 100% of caches on any single edit, with deterministic mangled symbols keyed by canonical `(path, canonical_generic_args)` hash (`@r.<crate>.<short>.<hash8>`), sorting items deterministically before emission.
  - Keep exported C symbols (`[c.exports]`) and `--debug` DWARF/CodeView subprogram names/lines unchanged.
- **Per-crate CGU partitioning and content-addressed cache ([`mir2llvm/src/library.rs`](/mir2llvm/src/library.rs), [`mir2llvm/src/tools.rs`](/mir2llvm/src/tools.rs)):**
  - Split monomorphized functions by origin crate (putting Rattle stdlib crates `core`, `alloc`, `std`, `heap`, `os`, `global` into shared stdlib CGUs reused across `moq_wire`, `moq_track`, `flate`, and multi-crate `snek ffi` libraries, and bucketing large crates deterministically into ~64-function CGUs).
  - Cache compiled CGU artifacts under `~/.cache/snek/llvm/` keyed by `sha256(target_triple, cpu, opt_level, facts, is_checked, is_sanitized, has_debug, llvm_version, normalized_cgu_ir)`.
- **Fast `-O0` and `-O3` ThinLTO pipelines (preserving strict archive symbol hiding):**
  - **Selective shared vs static outputs (`Library::build`):** today `Library::build` ([`mir2llvm/src/library.rs`](/mir2llvm/src/library.rs)) unconditionally builds both the shared library and the static archive. Add an output selector (shared-only, archive-only, or both) so fast edit/dev builds and shared-only callers only run the incremental shared-library link, building `.a`/`.lib` only when requested (e.g., release packaging or static-link tests).
  - **`-O0` shared libraries:** run parallel `llc -O0` only on dirty CGUs, linking cached `.o` files directly into shared libraries via `ld.lld`/`ld64.lld`/`lld-link` with the export list.
  - **`-O3` shared libraries:** run per-CGU `opt -passes="thinlto-pre-link<O3>" --thinlto-bc` (cached per CGU, with `asan` preserved when `is_sanitized`), then run ThinLTO internalization + cross-CGU inlining + vectorization + parallel codegen (`ld.lld`/`ld64.lld`/`lld-link` `--thinlto-cache-dir=... --thinlto-jobs=...`) so cross-crate inlining (`core::slice::len`, `moq_coding` into `moq_wire`) stays intact.
  - **Static archives (`.a`/`.lib`) without leaking cross-CGU globals or losing `-O3` optimizations (uniform across ELF, Mach-O, and COFF):** cross-CGU calls require global symbols across separate `.o` files, which would fail `check_names` (`mir2llvm/src/library.rs`) and cause duplicate-symbol collisions when a C caller links two archives, and pinned LLVM 23 `ld64.lld` has no `-r` (nor does `.#llvm` ship `llvm-objcopy`). Furthermore, `thinlto-pre-link<O3>` leaves cross-module inlining, loop unrolling, and vectorization to the post-link LTO pass. For static archives on every target (ELF, Mach-O, and Windows COFF), link the cached per-CGU pre-link `.bc` modules via `llvm-link` into one module, run `opt -passes="internalize,globaldce,lto<O3>" -internalize-public-api-list=<exports>` at `-O3` (or `internalize,globaldce` at `-O0`, appending `asan` when `is_sanitized`, explicitly preserving `self.exports` per `mir2llvm/src/library.rs:125-133`), compile that single internalized module to one `.o`, verify `check_names` and `check_calls` strictly, and archive with `llvm-ar rcsD`. Archives therefore pay a whole-module post-link pass only when explicitly requested, keeping full `-O3` cross-CGU inlining and vectorization and exposing only `self.exports` on all 10 targets with zero new linker tools.
- **Verification (tested, not proven):**
  - Benchmark `moq_wire` and `moq_track` cold and single-function-edit shared-library builds at `-O0` and `-O3` (plus on-demand static archive builds), and compare runtime instructions/cycles (`just llvm-bench`) for **both** shared libraries and static archives confirming no runtime regression vs monolithic `-O3`.
  - Verify bit-for-bit identical `.so`/`.dylib`/`.dll`/`.a`/`.lib` outputs between cold builds, warm incremental builds, and across hosts (`x86_64-linux`, `aarch64-linux`, `aarch64-macos`), both with and without `--debug`, and verify a C program linking two static archives sharing stdlib functions has zero duplicate-symbol errors and resolves every exported symbol on ELF, Mach-O, and Windows COFF.
  - Plant cache-key mistakes (omitting `target`/`cpu`, `facts`, or `has_debug` from the CGU key, and omitting `-internalize-public-api-list` or skipping internalization on static archives) and confirm tests catch each one.

## Required

- [Show a debugger the lines of what mir2llvm builds](/quest/m13/llvm-platforms.md) - introduces `--debug` / `Options::has_debug` so CGU caching keys and verifies debug outputs too

## Related

- [Shared range analysis and verified scalar-peer selection in rattle-ir](/quest/m13/rattle-ir-ranges-and-peers.md) - feeds tighter range metadata and dead-arm pruning into `mir2llvm`
- [Self-hosting verified MIR→MIR optimizer (`rattle/miropt`)](/quest/m14/miropt/README.md) - reduces function count and `with_storage` volume before CGU splitting
- [WebAssembly (wasm32) codec backend in mir2llvm](/quest/m13/llvm-wasm32.md) - reuses the same CGU and symbol infrastructure
- [Write the C functions of snek ffi in Rattle](/quest/m13/ffi-glue-c.md) - major beneficiary of shared stdlib CGUs across multi-crate FFI libraries

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for cross-host byte-identity and Apple linker checks
