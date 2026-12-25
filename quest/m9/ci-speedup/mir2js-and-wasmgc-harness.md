# [M] Speed up mir2js and mir2wasmgc test harnesses and fix Chromium timeout

## Goal

Cut warm `[tests.mir2js]` (currently 305 s wall / 837 CPU-s locally, #1 wall-time gate task with a 22% Chromium timeout rate) by 5×+ and warm `[tests.mir2wasmgc]` (41.5 s wall / 75.8 CPU-s across 9 separate Chromium launches) by 3×+ by caching `js_std` emission, batching `tsc` type-checks, parallelizing Chromium crate execution and test binaries (`cargo nextest`), and sharing one Chromium process per `mir2wasmgc` test binary.

Non-goals: trimming recorded `mir/*_cases.txt` fixture vectors (owned by [`tagged-minimal-fixtures`](/quest/m9/test-purge/tagged-minimal-fixtures.md)), altering `mir2js` or `mir2wasmgc` emitted code semantics, or relaxing `tsc --strict` / `refuse_casts` checks.

## Plan

Decided 2026-12-25:
- ✅ Parallelize `in_chromium` crate generation and Chromium replay execution (via parallel WebWorkers / per-crate concurrent browser pages with a per-crate progress watchdog instead of a single 120 s wall timer across 16 serial crates) rather than merely bumping the 120 s timeout (which leaves `in_chromium` burning ~145 s serially).
- ✅ Batch `tsc --strict` per `is_debug` mode and cache `js_std`'s lowered/emitted package per `is_debug` while keeping the byte-identical `js_std` invariance assertion and `refuse_casts` checks intact.

Implementation:

- **Cache `js_std` package generation per `is_debug` ([`mir2js/src/config.rs`](/mir2js/src/config.rs), [`mir2js/tests/run/mod.rs`](/mir2js/tests/run/mod.rs)):**
  - `mir2js::generate(library, own, is_debug)` currently re-lowers and re-emits the entire `js_std` library ~56 times per test run (each spawning a 256 MiB stack thread). Expose a reusable pre-lowered/pre-emitted library state (or cache `js_std`'s emitted files and shared metadata per `is_debug` via `OnceLock` in tests while keeping one end-to-end assertion in `library.rs` that `js_std` emitted alongside another crate stays byte-identical to standalone `js_std`).
- **Batch `tsc --strict` across generated crates ([`mir2js/tests/run/mod.rs`](/mir2js/tests/run/mod.rs), [`mir2js/tests/crates.rs`](/mir2js/tests/crates.rs)):**
  - Replace the ~51 separate cold `tsc -p` subprocess spawns in `crates.rs` (one per crate × 2 `is_debug` modes) by writing emitted crate packages side-by-side under a shared temp workspace and running one batched `tsc --noEmit` per `is_debug` mode (listing all generated `*/index.ts` files in `tsconfig.json`), while keeping strict compiler options (`strict`, `noImplicitOverride`, `verbatimModuleSyntax`, `erasableSyntaxOnly`) and `refuse_casts` unchanged.
- **Parallelize `mir2js` `in_chromium` and replace the global 120 s wall timer ([`mir2js/tests/library.rs`](/mir2js/tests/library.rs), [`mir2js/tests/browser.mjs`](/mir2js/tests/browser.mjs)):**
  - In `library.rs::in_chromium`, generate the 16 crates' packages in parallel with `std::thread::scope` instead of a serial `for` loop.
  - In `browser.mjs`, execute crate replays concurrently across a bounded pool of WebWorkers (e.g., 4–8 workers inside the headless Chromium page, or split into concurrent per-crate/chunked tests) and reset the watchdog timer whenever a crate completes (reporting which crate stalled on timeout instead of a silent 120 s wall-clock kill across all 16 crates).
- **Share one headless Chromium instance per `mir2wasmgc` test binary ([`mir2wasmgc/tests/run/mod.rs`](/mir2wasmgc/tests/run/mod.rs), [`mir2wasmgc/tests/browser.mjs`](/mir2wasmgc/tests/browser.mjs)):**
  - Replace the 9 separate cold Chromium launches across `mir2wasmgc/tests/crates.rs` (5) and `programs.rs` (4) with one shared persistent HTTP + headless Chromium worker process per test binary (via `OnceLock` + request/response channel, cleaned up cleanly on exit) so each test reuses the warm browser instance.
- **Run `mir2js` and `mir2wasmgc` test binaries concurrently ([`quest.toml`](/quest.toml)):**
  - Switch `[tests.mir2js]` and `[tests.mir2wasmgc]` from `cargo test -p ...` (which runs `library` and `crates` sequentially, doubling wall time) to `cargo nextest run -p mir2js` and `cargo nextest run -p mir2wasmgc` (`cargo-nextest` is already installed in the default dev shell).
- **Verification (tested, not proven):**
  - Benchmark `mir2js` (`library`, `crates`, `programs`, `refuse`, and full `cargo nextest run -p mir2js`) and `mir2wasmgc` via `quest gate` before and after, reporting wall and CPU time deltas.
  - Intentionally introduce a TypeScript type error in one generated crate locally (reverted before commit) to verify batched `tsc --strict` catches it loudly, and confirm zero leaked `chromium-headless` child processes remain after test exit.
  - Run `just ci`.

## Hosts

- linux - verifies headless Chromium, Node, Bun, and `cargo nextest` on x86-64 Linux
- x86_64

## Closes

- [mir2js: in_chromium fails on a busy host, as its limit goes by the clock](https://github.com/kixel-ai/rattle2/issues/320)

## Related

- [Replace Cartesian recorded fixtures with single target-tagged minimal files](/quest/m9/test-purge/tagged-minimal-fixtures.md) - complementary reduction of recorded replay line counts
