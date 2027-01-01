# [M] Partition large mir2rs output into inline submodules for multi-CGU compilation

## Goal

Partition large `mir2rs` outputs across call-graph/crate-clustered inline Rust submodules (`mod m0 { ... }`) inside `mir.rs` when [`mir2rs-shrink-and-profile-compile-time.md`](/quest/m9/mir2rs-shrink-and-profile-compile-time.md)'s `rustc -Z time-passes` and peak-RSS profile confirms single-CGU LLVM codegen is a major wall-time or RSS sink, cutting cross-platform debug and release compile time and peak RSS (without Linux `MALLOC_CONF`) without regressing runtime performance (`snek rs bench`), `mir.map` line mapping, AVX2 dispatch, or `.crate` packaging.

If [`mir2rs-shrink-and-profile-compile-time.md`](/quest/m9/mir2rs-shrink-and-profile-compile-time.md)'s profile instead shows that single-threaded `rustc` front-end parsing/typeck (such as `std::collections::btree_map`'s ~15,578 monomorphized functions) dominates and LLVM CGU splitting yields negligible wall-time or RSS improvement, record the measured No-Go and file a targeted `kixel-ai/rattle` issue for `BTreeMap` monomorphization sharing instead of adding speculative partitioning machinery.

Non-goals: splitting `mir.rs` across multiple filesystem `.rs` files (`mir_00.rs`..`mir_NN.rs`), splitting one Rattle crate into multiple Cargo sub-crates, or altering `mir2rs::files`'s 6-file contract, `snek rs emit`'s `OWNED` list, or downstream `build.rs` scripts.

## Plan

Decided 2026-12-31 (orchestrator, `/quest-import` for [`#880`](https://github.com/kixel-ai/snek/issues/880)):
- ✅ Use **inline `mod m0 { ... }` submodules inside `mir.rs`** rather than splitting into multiple filesystem `.rs` files (`mir_00.rs`..`mir_NN.rs`) or multiple Cargo sub-crates, because `rustc_monomorphize::partitioning` keys codegen units (CGUs) on the defining Rust `mod` path (not filesystem files), giving identical multi-CGU LLVM parallelism with zero churn to `mir2rs::files`'s 6-file contract ([`mir2rs/src/config.rs:659-747`](/mir2rs/src/config.rs#L659-L747)), `OWNED` ([`snek/src/rs.rs:219`](/snek/src/rs.rs#L219)), `mir.map` ([`mir2rs/src/map.rs:1-85`](/mir2rs/src/map.rs#L1-L85)), `snek rs inspect`'s `const RUST = "/out/mir.rs:"` ([`snek/src/rs/inspect.rs:263`](/snek/src/rs/inspect.rs#L263)), or downstream consumer `build.rs` scripts (rejected: multi-file `mir_NN.rs` output, which forces file-ownership, `mir.map`, and `snek rs inspect` churn for zero extra CGU parallelism; splitting one Rattle crate into multiple Cargo sub-crates, which breaks `snek release`'s 1-to-1 `crates.io` package model).

Implementation steps:

1. **Gate Go vs No-Go on [`mir2rs-shrink-and-profile-compile-time.md`](/quest/m9/mir2rs-shrink-and-profile-compile-time.md)'s `rustc -Z time-passes` and peak-RSS data:**
   - Inspect the post-shrink debug (`opt-level=0`) and release (`opt-level=3`) `rustc -Z time-passes` breakdown and peak RSS (without Linux `MALLOC_CONF`) on `moq_route`, `kuic_endpoint`, and (if available) `moq_host`.
   - **No-Go path:** if single-threaded `rustc` front-end work (parsing/resolve/typeck of `std::collections::btree_map`'s ~15,578 monomorphized functions) dominates and a prototype confirms multi-CGU LLVM splitting delivers negligible wall-time or RSS savings, record the measured No-Go (in [`quest/m9/README.md`](/quest/m9/README.md) and [`docs/mir2rs.md`](/docs/mir2rs.md)), file a targeted issue in `kixel-ai/rattle` for `BTreeMap` monomorphization sharing citing the measured counts and pass timings (per `AGENTS.md`: own `kixel-ai/rattle`), and close `#880`.
   - **Go path:** if single-CGU LLVM codegen or monomorphization/codegen memory is a substantial sink, implement steps 2–4 below.

2. **Cluster items by call graph / originating Rattle crate into inline `mod m0 { ... }` submodules ([`mir2rs/src/emit.rs`](/mir2rs/src/emit.rs), [`mir2rs/src/fold.rs`](/mir2rs/src/fold.rs)):**
   - Keep small crates unpartitioned below a measured function-count or byte threshold so tiny generated crates remain flat.
   - Partition large crates by call-graph neighborhoods / originating Rattle crate (avoiding naive round-robin partitioning, which can inflate LLVM work and peak RSS via cross-CGU `LocalCopy` duplication of `#[inline]`/`#[inline(always)]` callees).
   - Keep storage types, statics, and thread-locals reachable across submodules (`use super::*;`) and re-export partitioned functions at `mod mir` scope (`pub use m0::*;` or qualified paths) so `api.rs`, `dyn` dispatch tables, and addressed function pointers work with zero changes to `mir2rs::files`'s 6-file layout or consumer `build.rs`. For 32-bit narrow-target aliases ([`mir2rs/src/fold.rs:93`](/mir2rs/src/fold.rs#L93)), emit `pub use crate::mir::{first} as {own};` (or keep all aliases at `mod mir` scope) rather than `pub use self::{first} as {own};` — otherwise cross-submodule aliases fail to compile on 32-bit targets (`wasm32`, `armv7`, `i686`) because `use super::*` is a private import. Add a partitioned 32-bit compile test covering cross-submodule narrow aliases.

3. **Preserve AVX2 dispatch, `mir.map`, and `snek rs inspect`:**
   - Keep `pub mod avx2` and `avx2 = "leaves"` dispatch ([`mir2rs/src/fold.rs:23-56,101-118`](/mir2rs/src/fold.rs#L23-L56), [`mir2rs/tests/sets.rs`](/mir2rs/tests/sets.rs)) intact, keeping SIMD leaf subgraphs coherent so `#[target_feature(enable = "avx2,fma")]` / `#[inline(always)]` helper rules and `pick!` call paths hold without regression.
   - Account for inline `mod mN {` / `}` wrapper lines in `Output::push` ([`mir2rs/src/fold.rs:147-169`](/mir2rs/src/fold.rs#L147-L169)) so [`mir2rs/src/map.rs:1-85`](/mir2rs/src/map.rs#L1-L85), [`mir2rs/tests/map.rs`](/mir2rs/tests/map.rs), and `snek rs inspect` ([`snek/src/rs/inspect.rs:263`](/snek/src/rs/inspect.rs#L263)) preserve exact line-to-statement attribution, and verify [`mir2llvm/tests/kit/replay.rs:206-229`](/mir2llvm/tests/kit/replay.rs#L206-L229) (`only_types`) handles inline `mod mN { ... }` wrappers cleanly.

4. **Measure and verify (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged (no `.rt`, `.antt`, MIR, or `mir2llvm` edits).
   - **Tested only:** record before/after debug and release wall time, CPU time, peak RSS (without Linux `MALLOC_CONF`), `rustc -Z time-passes`, and `.crate` gzipped size on `moq_route`/`kuic_endpoint` (and `moq_host` if available); verify zero runtime regression via `snek rs bench`, full differential interpreter parity (`calls` / `interpreted`), `cargo test -p mir2rs -p rattle-lower`, Miri (x86-64 / i686 / s390x), AVX2/no-AVX2 `mir2rs/tests/sets.rs`, `mir2rs/tests/map.rs` + `snek rs inspect`, `snek rs verify-package`, and `just ci`.

## Required

- [Shrink mir2rs output and profile rustc compile time](/quest/m9/mir2rs-shrink-and-profile-compile-time.md) - provides the post-shrink `rustc -Z time-passes` and peak-RSS profile gating CGU partitioning

## Closes

- [mir2rs: split or shrink monolithic emitted mir.rs (48 MiB for moq_host)](https://github.com/kixel-ai/snek/issues/880)

## Related

- [Add a mir2rs hot-path benchmark suite and regression gate against Rust baselines](https://github.com/kixel-ai/snek/issues/876) - benchmark gating context for multi-CGU inlining parity

## Hosts

- linux - runs `rustc -Z time-passes`, `/usr/bin/time -v`, Miri (x86-64/i686/s390x), AVX2/no-AVX2 tests, `snek rs bench`, `snek rs verify-package`, and `just ci`
