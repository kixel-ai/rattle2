# [M] Shrink mir2rs output and profile rustc compile time

## Goal

Cut `mir2rs`'s emitted `mir.rs` size and `rustc` front-end/allocator overhead on large multi-protocol crates (dropping internal `mod mir` `///` doc-comment bloat, leading indentation whitespace and blank lines, redundant `()` unit temporaries, and unshared layout-constant functions while preserving `mir.map`, `snek rs inspect`, and runtime parity), and record a pinned `rustc -Z time-passes` / peak-RSS / compressed `.crate` profile (debug `opt-level=0` and release `opt-level=3`, without Linux `MALLOC_CONF`) to ground follow-up CGU/submodule partitioning in [`mir2rs-submodule-cgu-partitioning.md`](/quest/m9/mir2rs-submodule-cgu-partitioning.md).

Non-goals: partitioning `mir.rs` across inline Rust submodules or multiple `.rs` files (owned by [`mir2rs-submodule-cgu-partitioning.md`](/quest/m9/mir2rs-submodule-cgu-partitioning.md)), changing public `api.rs` doc comments or safe Rust signatures, changing `mir2rs::files`'s 6-file contract or `snek rs emit`'s `OWNED` set, or relying on Linux-only `MALLOC_CONF` workarounds.

## Plan

Decided 2026-12-31 (orchestrator, `/quest-import` for [`#880`](https://github.com/kixel-ai/snek/issues/880)):
- ✅ Split `#880` into two sequenced `[M]` quests — landing the unambiguous `mir.rs` shrinking wins alongside a rigorous `rustc -Z time-passes`, peak-RSS, and compressed `.crate` profile first, then deciding CGU/submodule partitioning in [`mir2rs-submodule-cgu-partitioning.md`](/quest/m9/mir2rs-submodule-cgu-partitioning.md) — because profiling the real 47.59 MiB `moq_host` `mir.rs` already proved ~22.1 MiB (46.5% raw, 47.59 → 25.47 MiB; 35.3% gzip-6, 4.97 → 3.22 MiB) is pure internal `///` doc-comment accumulation ([`emit.rs:145`](/mir2rs/src/emit.rs#L145), 11.63 MiB) plus leading indentation whitespace and blank lines ([`body.rs:220,235`](/mir2rs/src/body.rs#L220-L236), 10.45 MiB) (rejected: one blind `[L]` rewrite combining shrinking and CGU splitting before profiling front-end vs LLVM time; a zero-code profiling-only spike that defers already-proven 46.5% size wins).

Verified baseline on `main`:
- [`mir2rs/src/emit.rs:133-147,212-227,488-492,640-644,698-715,962-966`](/mir2rs/src/emit.rs#L133-L147): emits `///` doc comments on every private `mod mir` item and appends `other.doc += &written.doc` for every folded monomorphization (`emit.rs:145`).
- [`mir2rs/src/body.rs:215-241`](/mir2rs/src/body.rs#L215-L241) and [`mir2rs/src/fold.rs:147-169`](/mir2rs/src/fold.rs#L147-L169): writes `"    ".repeat(self.depth)` indentation on every local declaration and statement line plus blank separator lines (`self.push("\n")`).
- [`mir2rs/src/body.rs:215-229,316-328,468-515`](/mir2rs/src/body.rs#L215-L229): declares and assigns `()` unit temporaries (`let mut _N: ();`, `_N = ...;`).
- [`mir2rs/src/body.rs:1337-1346`](/mir2rs/src/body.rs#L1337-L1346) and [`rattle-lower/src/mono/share.rs:73-83`](/rattle-lower/src/mono/share.rs#L73-L83): emits `size_of::<T>()` / `align_of::<T>()` instead of constant-folding via `emit::number(...)` ([`mir2rs/src/emit.rs:1057-1065`](/mir2rs/src/emit.rs#L1057-L1065)), and `share.rs:73-79` keys ABI-invariant layout queries (`values == [values[0]; 3]`) by `Query::Type(ty, size)` instead of `Query::Layout(values)`.
- [`mir2rs/src/emit.rs:246-277`](/mir2rs/src/emit.rs#L246-L277) and [`mir2rs/src/fold.rs:106-116`](/mir2rs/src/fold.rs#L106-L116): emits unconditional `#[inline(always)]` under `Goal::Speed`, including in debug builds.
- [`snek/src/rs/package.rs:26,34`](/snek/src/rs/package.rs#L26-L34): `snek rs verify-package` ships only `.rs` files (excluding `mir.map`) against `crates.io`'s `LIMIT = 10 MiB`; `moq_host` compresses to ~5.02 MiB (~50% of `LIMIT`).
- Coordinate on claim if still open: [PR #858](https://github.com/kixel-ai/snek/pull/858) overlaps `mir2rs/src/{body,config,emit,fold}.rs`, `rattle-lower/src/mono/share.rs`, `mir2rs/tests/{runs,sets}.rs`, and `snek/src/rs/package.rs`; [PR #860](https://github.com/kixel-ai/snek/pull/860) overlaps `snek/src/rs.rs`.

Implementation steps:

1. **Capture baseline and post-change compile-time, RSS, and compressed size profiles:**
   - Measure both debug (`opt-level=0`) and release (`opt-level=3`) builds **without** Linux `MALLOC_CONF`: wall time, user+sys CPU time, peak RSS via `/usr/bin/time -v` (Linux) or `/usr/bin/time -l` (macOS), `rustc -Z time-passes` pass breakdown (front-end parse/expand/resolve/typeck/borrowck vs MIR/monomorphize/LLVM codegen), raw `mir.rs` bytes, and gzipped emitted `.rs` bytes (measuring `.rs` archives directly for in-repo Rattle crates `moq_route` and `kuic_endpoint`, which have no enclosing Cargo package, and running `snek rs verify-package` on a Cargo-backed consumer package such as `snek/tests/consumer` or external `moq_host` if available).
   - Record the before/after breakdown in the PR `## Validation` (and update [`mir2rs-submodule-cgu-partitioning.md`](/quest/m9/mir2rs-submodule-cgu-partitioning.md)'s baseline note if helpful) so Quest 2 has pinned measurements.

2. **Strip internal `///` doc comments from private `mod mir` items ([`mir2rs/src/emit.rs`](/mir2rs/src/emit.rs#L133-L147), [`mir2rs/src/fold.rs`](/mir2rs/src/fold.rs#L58-L68)):**
   - Remove internal `///` doc generation and `other.doc += &written.doc` accumulation for private `mod mir` functions, addressed wrappers, `dyn` dispatches, statics, thread-locals, and storage types (`emit.rs:133-147,212-227,488-492,640-644,698-715,962-966` and `Written.doc` in `fold.rs:58-68,155-169`). Leave public `api.rs` doc comments (`mir2rs/tests/names.rs`) untouched.
   - Update [`mir2llvm/tests/kit/replay.rs:104-135`](/mir2llvm/tests/kit/replay.rs#L104-L135) (`functions()`), which currently parses `/// \`path\`` comments above `pub unsafe fn` as its only link from generated Rust function names to MIR paths (read non-generic paths from the `mir.map` / metadata `mir2rs::generate` already returns instead).
   - Accept dropping monomorphized generic instance names from `mir.rs` (human-readable generated Rust is an explicit non-goal in `VISION.md`, and `mir.map` tracks bare paths) and update tests asserting on internal `///` comments or doc-carried paths: [`mir2rs/tests/runs.rs:710,775-801`](/mir2rs/tests/runs.rs#L710), [`mir2rs/tests/sets.rs:56,74,99-102,145,174`](/mir2rs/tests/sets.rs#L56), and [`mir2rs/tests/library.rs:423-424`](/mir2rs/tests/library.rs#L423-L424) (verify emitted `pub unsafe fn` counts/bodies or `mir.map` entries instead).

3. **Strip leading indentation whitespace and blank lines in `mir.rs` ([`mir2rs/src/body.rs:215-241`](/mir2rs/src/body.rs#L215-L241), [`mir2rs/src/fold.rs:147-169`](/mir2rs/src/fold.rs#L147-L169)):**
   - Remove `"    ".repeat(self.depth)` in `Body::declarations` and `Body::line` and superfluous blank lines in `Output::add` while strictly preserving 1-statement-per-line newlines so [`mir2rs/src/map.rs:1-85`](/mir2rs/src/map.rs#L1-L85), [`mir2rs/tests/map.rs`](/mir2rs/tests/map.rs), and `snek rs inspect` ([`snek/src/rs/inspect.rs:263`](/snek/src/rs/inspect.rs#L263)) maintain exact line-to-statement attribution.
   - Update [`mir2llvm/tests/kit/replay.rs:206-229`](/mir2llvm/tests/kit/replay.rs#L206-L229) (`only_types()`), which currently detects the end of a function by matching a column-0 `}` line; switch it to brace-depth tracking or explicit item boundaries so unindented nested `}` lines (and Quest 2's `mod mN { ... }` wrappers) do not truncate functions into the types-only `mir.rs`.

4. **Drop redundant `()` unit local declarations and assignments ([`mir2rs/src/body.rs:215-229,316-328,468-515`](/mir2rs/src/body.rs#L215-L229)):**
   - Skip `let mut _N: ();` declarations and no-op `_N = ();` writes wherever `mir.map`-safe (substituting `()` on reads of `()` locals and emitting side-effecting `()` calls/rvalues as statement expressions without binding a dead temporary, keeping `mir.map` statement lines intact).

5. **Constant-fold `Rvalue::SizeOf`/`Rvalue::AlignOf` and evaluate `share.rs` ABI-invariant layout sharing (benchmark-gated on ARM64 and 32-bit):**
   - Lower `Rvalue::SizeOf`/`Rvalue::AlignOf` in [`mir2rs/src/body.rs:1337-1346`](/mir2rs/src/body.rs#L1337-L1346) via `emit::number(...)` ([`mir2rs/src/emit.rs:1057-1065`](/mir2rs/src/emit.rs#L1057-L1065)).
   - Evaluate changing [`rattle-lower/src/mono/share.rs:73-83`](/rattle-lower/src/mono/share.rs#L73-L83) (where commit `47b82fe02` deliberately used `Query::Type(ty, size)` for ABI-invariant `values == [values[0]; 3]` queries) to `Query::Layout(values)` on both 32-bit (`narrow`) and 64-bit (`wide`) targets: gate 64-bit sharing on **ARM64 Linux** `snek rs bench moq_route` (re-checking the prior 1.2% ARM64 regression noted in [`docs/mir2rs.md#size`](/docs/mir2rs.md#size)), gate 32-bit sharing on `just size` + `wasm32`/`armv7` timing, keep separate bodies on any target tier that regresses, and refresh [`docs/mir2rs.md#size`](/docs/mir2rs.md#size) if sizes change.

6. **Evaluate gating `#[inline(always)]` in debug builds ([`mir2rs/src/emit.rs:246-277`](/mir2rs/src/emit.rs#L246-L277), [`mir2rs/src/fold.rs:106-116`](/mir2rs/src/fold.rs#L106-L116)):**
   - Measure `#[cfg_attr(not(debug_assertions), inline(always))]` (which works in materialized `crates.io` tarballs with no `OPT_LEVEL` in `build.rs`) for `Goal::Speed` on plain debug (`opt-level=0`), plain release (`opt-level=3`), and optimized builds with `debug-assertions = true` (e.g. fuzzing/dev-override profiles like `parity/flate/Cargo.toml`). Record whether losing `#[inline(always)]` under `opt-level = 3 + debug-assertions` is acceptable (or update `docs/mir2rs.md#size` accordingly).
   - Preserve `#[inline(always)]` or explicit `#[target_feature(enable = "avx2,fma")]` on helpers inside `pub mod avx2` (`mir2rs/src/fold.rs:106-116`, `mir2rs/src/emit.rs:246-277`) so debug builds never compile an AVX2 helper out-of-line without `#[target_feature(enable = "avx2,fma")]` and release SIMD codegen does not regress.

7. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged (no `.rt`, `.antt`, MIR, or `mir2llvm` translator edits; only `mir2llvm/tests/kit/replay.rs` test harness updates).
   - **Tested only:** differential interpreter checks (`calls` / `interpreted`), `cargo test -p mir2rs -p rattle-lower`, `cargo test -p mir2llvm --test check` (exercising `replay.rs`), Miri on x86-64 / i686 / s390x, AVX2 and no-AVX2 `mir2rs/tests/sets.rs` (debug and release), `mir2rs/tests/map.rs` and `snek rs inspect`, `snek rs verify-package` (on a Cargo-backed consumer package), `snek rs bench` (including ARM64 Linux for step 5), `just size`, and `just ci`.

## Related

- [mir2rs: split or shrink monolithic emitted mir.rs (48 MiB for moq_host)](https://github.com/kixel-ai/snek/issues/880) - parent issue (closed by `mir2rs-submodule-cgu-partitioning.md`)
- [Partition large mir2rs output into inline submodules for multi-CGU compilation](/quest/m9/mir2rs-submodule-cgu-partitioning.md) - follow-up quest gated on this quest's `rustc -Z time-passes` and peak-RSS profile
- [Add a mir2rs hot-path benchmark suite and regression gate against Rust baselines](https://github.com/kixel-ai/snek/issues/876) - benchmark gating context for layout-constant sharing and inlining changes
- [PR #858](https://github.com/kixel-ai/snek/pull/858) - overlapping edits in `mir2rs/src/{body,config,emit,fold}.rs` and `rattle-lower/src/mono/share.rs`
- [PR #860](https://github.com/kixel-ai/snek/pull/860) - overlapping edits in `snek/src/rs.rs`

## Hosts

- linux - runs `rustc -Z time-passes`, `/usr/bin/time -v`, Miri (x86-64/i686/s390x), AVX2/no-AVX2 tests, `snek rs bench`, `just size`, and `just ci`
- aarch64 - runs `snek rs bench moq_route` on ARM64 Linux to gate step 5's 64-bit sharing check where the prior 1.2% regression occurred
