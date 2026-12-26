# [S] Retire mir2wasmgc pure-WasmGC mode and collapse 4-mode test matrix

## Goal

Make hybrid split-memory WasmGC the single compilation mode of [`mir2wasmgc`](/mir2wasmgc/Cargo.toml) by deleting the dead pure-WasmGC mode (`Options::is_pure`, `Emitter::is_hybrid`, `host::arrays()`, and pure-only branches across the backend) and collapsing the 4-way `KINDS` test matrix in [`mir2wasmgc/tests/run/mod.rs`](/mir2wasmgc/tests/run/mod.rs) down to the single shipping hybrid-optimized mode (keeping a focused differential unit test for [`mir2wasmgc/src/drops.rs`](/mir2wasmgc/src/drops.rs)).

Non-goals: removing `[js]` from [`rattle/collections/snek.toml`](/rattle/collections/snek.toml) (needed for `calls.txt` without a `generated/` crate), modifying linear-memory region ABI or `RegionPool` (owned by [`wasmgc-zero-copy-diagnostics.md`](/quest/m14/wasmgc-zero-copy-diagnostics.md) and [`wasmgc-region-stride-and-abi-contract.md`](/quest/m14/wasmgc-region-stride-and-abi-contract.md)), or changing `slab`'s export facade.

Proven vs tested: Rattle proves 64-bit MIR; `mir2wasmgc` and its JS/WasmGC harness are **tested** only against Rattle's interpreter.

## Plan

### Why this pays back immediately

- [`quest/m14/README.md`](/quest/m14/README.md) permanently settled hybrid split-memory WasmGC as the sole web backend (linear memory is required for zero-copy `Region` / WebCodecs buffers), and `snek js` ([`mir2wasmgc/src/config.rs`](/mir2wasmgc/src/config.rs)) always hardcodes `is_pure: false, is_optimized: true`.
- Yet `mir2wasmgc` still maintains a full dead pure-WasmGC codegen path (`Options::is_pure`, `Emitter::is_hybrid`, `host::arrays()` emitting `$new_u8`/`$set_u8`/`$get_u8`, conditional memory/import sections in [`mir2wasmgc/src/module.rs`](/mir2wasmgc/src/module.rs) and [`mir2wasmgc/src/config.rs`](/mir2wasmgc/src/config.rs)).
- Worse, [`mir2wasmgc/tests/run/mod.rs`](/mir2wasmgc/tests/run/mod.rs) runs every test across a 4-way Cartesian product `KINDS: [Options; 4]` (`is_pure × is_optimized`) across all JS engines (Node, Bun, Chromium), burning ~4× wall time on every `mir2wasmgc` PR and CI run to test dead/unshipped modes.

### Implementation

1. **Delete pure-WasmGC mode (`is_pure` / `is_hybrid`):**
   - Remove `Options::is_pure` from [`mir2wasmgc/src/config.rs`](/mir2wasmgc/src/config.rs) and `Emitter::is_hybrid` from [`mir2wasmgc/src/emit.rs`](/mir2wasmgc/src/emit.rs).
   - Delete `host::arrays()` from [`mir2wasmgc/src/host.rs`](/mir2wasmgc/src/host.rs), remove pure-WasmGC branches from [`mir2wasmgc/src/memory.rs`](/mir2wasmgc/src/memory.rs), [`mir2wasmgc/src/module.rs`](/mir2wasmgc/src/module.rs), and [`mir2wasmgc/examples/translate.rs`](/mir2wasmgc/examples/translate.rs), and drop pure-only test branches in `mir2wasmgc/tests/`.
2. **Collapse `KINDS` in [`mir2wasmgc/tests/run/mod.rs`](/mir2wasmgc/tests/run/mod.rs) from 4 modes to 1:**
   - Remove both `is_pure: true` variants and the full-suite `is_optimized: false` sweep from `KINDS`, running full integration suites in the single shipping hybrid-optimized mode (`is_optimized: true`).
   - Add one targeted differential test exercising [`mir2wasmgc/src/drops.rs`](/mir2wasmgc/src/drops.rs) with `is_optimized: false` vs `true` on representative allocation/drop programs so destructor elision stays verified without doubling every crate and web suite across all JS engines.
3. **Update pure-mode benchmark harnesses and [`README.md`](/README.md):**
   - [`mir2wasmgc/bench/run.py`](/mir2wasmgc/bench/run.py) and [`mir2wasmgc/bench/bench.mjs`](/mir2wasmgc/bench/bench.mjs): remove `"pure V1 -O3"` from `KINDS`/`TIMED` and remove the `own.memory === undefined` (`$new_u8`/`$set_u8`) pure branch from `opened()`, so `just gc-bench` benchmarks only hybrid WasmGC modules.
   - [`parity/aac/web.py`](/parity/aac/web.py) and [`parity/aac/web.mjs`](/parity/aac/web.mjs) (`just aac-web`): remove the pure-mode `mir2wasmgc` `collected()` comparison (mirroring how `mir2js` was removed after the completed `m16` AAC spike recorded its baseline at commit `bbcd7c6a`), keeping `just aac-web` working cleanly for `mir2rs` scalar vs `simd128`.
   - [`README.md`](/README.md): update the `mir2wasmgc` hybrid/pure prose and the `just aac-web` note to reflect hybrid-only `mir2wasmgc` (preserving historical commit-pinned spike tables as dated snapshots).

### Checks

- Run the full `mir2wasmgc` test suite (`programs`, `crates`, `web`, `refuse`) plus the targeted `drops.rs` differential test across all configured JS engines.
- Verify `just aac-web` and `mir2wasmgc/bench/run.py` (smoke/dry check or run) no longer invoke `pure` or `$new_u8`/`$new_i16`.
- Confirm `grep -rn 'is_pure\|is_hybrid\|\$new_u8' mir2wasmgc/ parity/aac/` returns zero matches.

## Related

- [Absorb orphaned rattle-typed into mir2wasmgc and delete dead mir2js abstractions](/quest/m14/absorb-orphaned-rattle-typed-into-mir2wasmgc.md) - complementary dead-code removal in `mir2wasmgc`
- [Wrap and verify MoQ's proven cores for the web](/quest/m14/web-cores.md) - primary consumer of `mir2wasmgc`

## Hosts

- linux - runs `mir2wasmgc` suites against committed/fetched MIR (`azure-arm`, `fedora`, or `desktop`)
