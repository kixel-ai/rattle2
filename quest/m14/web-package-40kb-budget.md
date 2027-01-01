# [S] Bring moq_wire per-message web package under 40 kB gzipped and gate it in CI

## Goal

Bring `moq_wire`'s 14-export per-message `snek js --size` (`-Oz`) web package back under its 40 kB (`40,960` bytes) gzipped budget by loading metadata directly from `index.wasm`'s `snek.index` custom section instead of double-fetching `index.json`, shrinking the redundant `web.mjs` + `shared.mjs` JS runtime payload with zero non-bundled runtime tool dependencies, adding a fail-closed CI size budget with a per-file breakdown, and refreshing the size table in [`docs/mir2llvm.md`](/docs/mir2llvm.md).

Non-goals: adding `bun`/`esbuild`/Node minifiers to `snek`'s runtime toolchain (`m22` standalone bundles ship only LLVM 23 + Binaryen 133), raising or weakening the 40 kB target to fit current `main`, removing `index.json` from Node native addons (`snek-ffi/src/native/node.mjs`), or changing `moq_wire`'s exported API semantics.

## Plan

Decided 2026-12-31 (orchestrator, `/quest-import` for [`#872`](https://github.com/kixel-ai/snek/issues/872)):
- ✅ Load metadata once directly from `index.wasm`'s `snek.index` custom section in `mir2llvm/web.mjs` (eliminating ~2.9 kB redundant transfer, 1 HTTP fetch, and making `index.wasm`/`index.json` drift unrepresentable — superseding the 2026-12-28 `index.json` cross-check recorded in [`/quest/m14/README.md`](/quest/m14/README.md); update `/quest/m14/README.md` in the implementation PR once open PR `#866` settles), shrink the 13.9 kB gzipped unminified `web.mjs` + `shared.mjs` payload at `snek` build/dev time or via pure-Rust stripping/minification with zero non-bundled runtime tool dependencies, add a fail-closed CI gate (`<= 40 kB` gzipped with per-file breakdown), and refresh `docs/mir2llvm.md#L630-L641` (rejected: double-fetching `index.json` + hashing it with WebCrypto; requiring `esbuild`/`bun` at `snek js` runtime; relaxing the 40 kB target).

Verified baseline on `main`:
- Building `PACKAGES["moq_wire, per-message"]` ([`mir2llvm/bench/run.py#L77-L81`](/mir2llvm/bench/run.py#L77-L81), [`#L134-L146`](/mir2llvm/bench/run.py#L134-L146)) with `--size` (`-Oz`, `gzip -9`) currently measures **46,220 bytes** (exceeding [`docs/mir2llvm.md#L635`](/docs/mir2llvm.md) / [`#L640`](/docs/mir2llvm.md)'s recorded 39,906 bytes and [`#173`](https://github.com/kixel-ai/snek/issues/173)'s 40 kB target):
  - `index.wasm`: 29,455 bytes (already embeds the full `index.json` payload inside its `snek.index` custom section at [`mir2llvm/src/web/package.rs#L95-L115`](/mir2llvm/src/web/package.rs#L95-L115))
  - `index.mjs`: 10,658 bytes (unminified [`mir2llvm/web.mjs`](/mir2llvm/web.mjs), comments + full whitespace)
  - `index.json`: 2,872 bytes (fetched separately and checked for byte equality against `snek.index` at [`mir2llvm/web.mjs#L14-L44`](/mir2llvm/web.mjs#L14-L44))
  - `shared.mjs`: 3,235 bytes (unminified [`snek-ts/src/shared.mjs`](/snek-ts/src/shared.mjs))
- Nothing in `justfile`, `quest.toml`, or `mir2llvm` tests currently gates this package size.

Implementation steps:

1. **Make `index.wasm`'s `snek.index` custom section the single metadata source for web packages:**
   - Update [`mir2llvm/web.mjs#L14-L44`](/mir2llvm/web.mjs#L14-L44) so `load()` fetches/reads only `index.wasm` (eliminating the second HTTP request / file read for `index.json`) and `instantiate(wasm)` decodes and validates the single `snek.index` custom section directly (still failing closed if `canonicalSections.length !== 1`, JSON is malformed, or `schema !== WEB_ABI_VERSION`).
   - Stop emitting `index.json` in web packages ([`mir2llvm/src/web/package.rs#L106-L122`](/mir2llvm/src/web/package.rs#L106-L122) and [`snek/src/js.rs#L29`](/snek/src/js.rs#L29)), while keeping `index.json` untouched for Node native addons ([`snek-ffi/src/native/node.mjs`](/snek-ffi/src/native/node.mjs), [`snek-ffi/src/native.rs#L689`](/snek-ffi/src/native.rs#L689), [`snek/src/ffi/pack/node.rs`](/snek/src/ffi/pack/node.rs)) which have no `.wasm` custom section.
   - Update all in-repo web callers, tests, and docs to match the single-source metadata contract (run a repo-wide `rg index\.json` excluding Node native packages under `snek-ffi/src/native/` and `snek/src/ffi/pack/node.rs` so no reader is missed), including:
     - [`ffi/release/consume.sh#L275-L295`](/ffi/release/consume.sh#L275-L295)
     - [`mir2llvm/tests/shared.mjs#L218-L285`](/mir2llvm/tests/shared.mjs#L218-L285) (preserving negative controls for missing, duplicate, schema-mismatched, and corrupted `snek.index` sections)
     - [`mir2llvm/tests/web.mjs#L106`](/mir2llvm/tests/web.mjs#L106) and [`mir2llvm/tests/web/`](/mir2llvm/tests/web) (`arrays.mjs`, `binding.mjs`, `lists.mjs`, `operators.mjs`)
     - [`mir2llvm/bench/bench.mjs#L274-L276`](/mir2llvm/bench/bench.mjs#L274-L276) and [`mir2llvm/bench/run.py#L129`](/mir2llvm/bench/run.py#L129), [`#L144`](/mir2llvm/bench/run.py#L144)
     - [`parity/js/compare.ts#L295`](/parity/js/compare.ts#L295)
     - [`snek-ffi/javascript/snek-moq/test.ts#L77`](/snek-ffi/javascript/snek-moq/test.ts#L77)
     - [`snek/tests/js.rs`](/snek/tests/js.rs) (decode `snek.index` directly from `index.wasm` to verify opt-in `--include-tests` exports)
     - [`docs/rust2.md`](/docs/rust2.md) (update published web package file list at `L25`) and [`/quest/m14/README.md`](/quest/m14/README.md) (record the superseding single-source `snek.index` decision)
   - File a downstream migration issue in `moq-dev/moq` if changing `instantiate(wasm)` or removing `index.json` from `snek js` output breaks any downstream web caller.

2. **Trim redundant JS runtime payload with zero non-bundled runtime tool dependencies:**
   - Shrink the emitted `index.mjs` + `shared.mjs` payload (currently 13,893 bytes gzipped combined) either via pure-Rust comment/whitespace stripping or build-time minification embedded into `mir2llvm`/`snek-ts` (verified deterministically against source in tests/CI), keeping zero runtime dependency on `bun`/`esbuild`/Node inside `snek js`.
   - Also check whether `snek.index` JSON or `index.mjs` carries unused per-package metadata/code that cleanly trims further without breaking debuggability of errors or ABI checks.
   - Verify the total loaded `moq_wire` per-message package (`index.wasm` + `index.mjs` + `shared.mjs`, `gzip -9`) is strictly `<= 40,960` bytes (`40 kB`), with comfortable headroom where clean.

3. **Add a fail-closed CI size gate and refresh `docs/mir2llvm.md`:**
   - Add a deterministic size-budget gate in `quest.toml` / `mir2llvm` (building `moq_wire`'s 14 per-message exports at `-Oz`, compressing each loaded file with `gzip -9`, printing a per-file byte breakdown, and failing closed if total gzipped bytes exceed `40,960`).
   - Refresh the size table and prose in [`docs/mir2llvm.md#L630-L641`](/docs/mir2llvm.md) with the newly measured numbers (updating "four files" -> "three files" once `index.json` is retired from web packages) and cite the exact host/tool versions.

4. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged (`rattle/moq_wire` 64-bit MIR proof is untouched).
   - **Tested only:** `mir2llvm` web tests (`just llvm-web`), `snek/tests/js.rs`, `ffi/release/consume.sh` (`use_web`), the new fail-closed 40 kB CI size gate (including a negative-control check that exceeding the budget prints the per-file breakdown and fails), `just docs`, and `just ci`.

## Closes

- [moq_wire's per-message web package is 46,220 bytes gzipped, past its 40 kB target](https://github.com/kixel-ai/snek/issues/872)

## Related

- [mir2llvm web backend size benchmarks](/docs/mir2llvm.md) - recorded 40 kB target and size table (`L630-L641`) to refresh
- [kixel-ai/snek#173](https://github.com/kixel-ai/snek/issues/173) - original 40 kB `lite-07` web package target
- [kixel-ai/snek#841](https://github.com/kixel-ai/snek/issues/841) - wasm64 spike that discovered the regression

## Hosts

- linux
- x86_64 - builds `moq_wire` web packages with LLVM 23 + Binaryen 133, runs JS/web tests and the new 40 kB CI gate, and runs `just ci`
