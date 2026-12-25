# Other languages, and upkeep of what is proven

## Goal

Turn what is already proven into something other languages can use, and pay back what the first ports left open.

## Plan

- Export the proven authorization and media cores to Rust, TypeScript, Python and C from one package, with real names and documentation, and compare them with `moq/js` in Node and in a browser (done).
- Give the H.265, AV1 and archive ports the parts that a caller needs to replace the original (done).
- Keep our remaining ungraduated copies in step with `moq` and `kodecs`, and collapse `[oracle]` `parity/*` into one pinned workspace per upstream repo.
- Cut recurring agent token sinks and proof/CI stalls (`README.md` split + generated proven catalog, single-turn `snek check` + stdlib lookup, and `rattle2`-native skills + grouped `justfile`), purge mutant/planted runners, Cartesian recorded fixtures, and redundant emulator/FFI matrices, trim bloated/duplicate Cargo and Nix dependencies, cut CI and dev-loop wall/CPU time by 4x–8x (`ci-speedup`: lock-free per-task target dirs, warm `snek prove`/`fetch`/`test`, parallel JS/WasmGC/LLVM harnesses, narrower `quest.toml` paths, minimal `rattle-root`), and split monolithic module DAGs and conflict magnets (`dag-and-conflicts`: layered `rattle-ir`, `snek.toml` `program-deps`, `slab_store`/`kuic_varint` splits, modular `justfile` + fast-path recipes, decoupled `snek` registries/features and `flake.nix`).
- Package `snek` for external repositories (typed `.rpkg.zst` bundles, `mir.moq.dev` HTTPS store, zero-`build-dep` `crates.io` `.rs` materialization, pinned external Git Rattle deps), scale `snek` and `mirtext` for 500+ crates and large codecs (sub-second `status`, `O(V + E)` weighted scheduler, direct `bwrap` with decoupled canonical sealed-spec cache key, `O(F)` hash-indexed `mirtext` serialization), close immediate downstream consumer seams (`consumer-seams`: fused clamp-narrow and rounding-average SIMD ops + dual-plane H.264 chroma for `kodecs`, plus digest-checked materialization, translator-only cache keys, and a dedicated non-safety-critical `.rpkg` metadata envelope), and graduate `kodecs_h265` + `rbsp` into `moq-dev/kodecs` as Vertical Slice #1.

Decided 2026-12-23: ✅ drop the port of `moq-e2ee`, since `moq` [plans to delete it](https://github.com/moq-dev/moq/blob/main/quest/0.23/delete-e2ee.md) in 0.23 and [PR 38](https://github.com/kixel-ai/rattle2/pull/38) had dropped it already (rejected: porting it).
