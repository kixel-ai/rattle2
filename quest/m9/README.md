# Other languages, and upkeep of what is proven

## Goal

Turn what is already proven into something other languages can use, and pay back what the first ports left open.

## Plan

- Export the proven authorization and media cores to Rust, TypeScript, Python and C from one package, with real names and documentation, and compare them with `moq/js` in Node and in a browser (done).
- Give the H.265, AV1 and archive ports the parts that a caller needs to replace the original (done).
- Make our vector kernels at least as fast as the hand-written ones, or say why not.
- Keep our remaining ungraduated copies in step with `moq` and `kodecs`, collapse `[oracle]` `parity/*` into one pinned workspace per upstream repo, and fix `mir2rs::build()`'s 201-file manifest scan.
- Cut recurring agent token sinks and proof/CI stalls (`README.md` split + generated proven catalog, dropping committed per-program `stdlib32/catalog.txt`, single-turn `snek check` + stdlib lookup, `just mir` / CI streamlining, parity branch coverage, and `rattle2`-native skills + grouped `justfile`), and purge mutant/planted runners, Cartesian recorded fixtures, redundant emulator/FFI matrices, and copy-pasted generated-crate unit tests.
- Package `snek` for external repositories (typed `.rpkg.zst` bundles, `mir.moq.dev` HTTPS store, zero-`build-dep` `crates.io` `.rs` materialization, pinned external Git Rattle deps), scale `snek` to 500+ crates (sub-second `status`, `O(V + E)` weighted scheduler, direct `bwrap` with decoupled canonical sealed-spec cache key), and graduate `kodecs_h265` + `rbsp` into `moq-dev/kodecs` as Vertical Slice #1.

Decided 2026-12-23: ✅ drop the port of `moq-e2ee`, since `moq` [plans to delete it](https://github.com/moq-dev/moq/blob/main/quest/0.23/delete-e2ee.md) in 0.23 and [PR 38](https://github.com/kixel-ai/rattle2/pull/38) had dropped it already (rejected: porting it).
