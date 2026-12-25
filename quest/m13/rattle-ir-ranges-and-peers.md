# [M] Shared range analysis and verified scalar-peer selection in rattle-ir

## Goal

`rattle-ir` provides the two backend analyses that [the verified `rattle/miropt` optimizer](/quest/m14/miropt/README.md) leaves out of scope — shared interprocedural integer range/non-null analysis (lifted from `mir2js`) and proof-verified scalar-peer selection (recorded in `.rpkg.zst` under `mir/rpkg.sha256`, or `mir/peers.txt` prior to `.rpkg.zst`) — consumed by both `mir2llvm` and `mir2js`, eliminating duplicated range analysis in `mir2js`, tightening LLVM `!range`/32-bit trap elision in `mir2llvm`, and unlocking proven scalar fallbacks for non-SIMD targets.

Non-goals: duplicating MIR→MIR DCE, dead-drop folding, copy/constant folding, syntactic function deduplication, inlining, or `with_storage` SROA (all owned as verified Rattle passes in [`quest/m14/miropt/`](/quest/m14/miropt/README.md)), migrating `mir2rs` during [`m9/graduate`](/quest/m9/graduate/README.md) `crates.io` graduation, or altering the raw MIR fed to `rattle/mir2wasm --covered`.

## Plan

Decided 2026-12-25: ✅ narrow `rattle-ir`'s shared analysis quest to strictly what `quest/m14/miropt/` leaves out of scope (shared interprocedural range analysis + `mir/peers.txt` proven scalar-peer selection) feeding `mir2llvm` and `mir2js`, keeping `mir2rs` untouched during `crates.io` graduation and bypassing it on `mir2wasm --covered` (rejected: duplicating `m14/miropt`'s five MIR passes in Rust; dropping range/peer sharing and `llvm-wasm32.md`; migrating `mir2rs` now).

- **Shared interprocedural integer range and non-null analysis (`rattle_ir::range` / `rattle_ir::bounds`):**
  - Lift [`mir2js/src/bounds.rs`](/mir2js/src/bounds.rs) and [`mir2js/src/range.rs`](/mir2js/src/range.rs) into `rattle-ir` behind a `--no-range-facts` toggle so every backend shares one range/interval/non-null fixpoint over monomorphized MIR. Because `bounds.rs` depends on `mir2js`'s `flow.rs` and `form.rs` (plus signature/type queries from `Emitter`), extract those shared `flow`/`form` structures into `rattle-ir` in coordination with [the `mir2wasmgc` spike](/quest/m14/mir2wasmgc-spike.md): whichever quest lands first extracts `flow`/`form` into `rattle-ir` and the other builds on it.
  - Have `mir2js` delete its local copies and consume `rattle-ir`'s ranges to keep integers `< 2^53` as plain JavaScript numbers (with zero regression in `mir2js` tests or benchmarks).
  - Have `mir2llvm` consume `rattle-ir`'s ranges to emit tighter `!range` metadata, prune provably-dead `cond`/`switch` arms before LLVM, and elide provably-safe 32-bit overflow traps in [the `wasm32` backend](/quest/m13/llvm-wasm32.md).
- **Proof-verified scalar-peer selection (stored in `.rpkg.zst` under `mir/rpkg.sha256`, or `mir/peers.txt` prior to `.rpkg.zst`):**
  - Because MIR carries no proof contracts, translators on `azure-arm`/`mini` cannot re-verify equivalence theorems from fetched MIR alone.
  - During the x86-64 proof run (`just mir` / `snek prove --write`), verify each `[scalar_peers]` entry in `snek.toml` against a proven equivalence lemma in the crate's verdict (`simd_fn(args) == scalar_fn(args)` with identical parameter/result types and no extra `requires`), and record the verified `(simd_path, scalar_path)` pairs in the `.rpkg.zst` bundle's `peers` field (covered by `mir/rpkg.sha256`; or `mir/peers.txt` hashed into `mir/program.sha256` if this lands before [rpkg-artifact-format.md](/quest/m9/graduate/rpkg-artifact-format.md)).
  - In `rattle-ir`, verify the recorded `peers` table against the committed digest and refuse any scalar-peer substitution not recorded there. When targeting a backend without vector registers (`mir2js`, or `--scalar` `mir2llvm` builds), `rattle-ir` lowers calls to the verified scalar peer — unlocking `wire_simd` (and `rbsp` while in-repo) in `mir2js` and powering scalar fallback in [the `wasm32` backend](/quest/m13/llvm-wasm32.md). Prove the equivalence theorem on an in-repo SIMD crate (`wire_simd`, plus `rbsp` if not yet retired to `moq-dev/kodecs`).
- **Proven vs tested & verification:**
  - **Proven** by Rattle (64-bit MIR): each scalar-peer equivalence theorem (`simd_fn == scalar_fn`).
  - **Tested only:** `rattle-ir`'s range fixpoint and `snek`'s emission of the verified `peers` table (`.rpkg.zst` / `mir/peers.txt`) run after Rattle's MIR, so they are tested, never proven. Run differential tests comparing `--no-range-facts` vs enabled ranges against Rattle's interpreter across all recorded crates in `mir2llvm` and `mir2js` plus Rattle's corpus, and add unit tests verifying refusal of tampered or unrecorded `peers` table entries without adding mutant hooks to `rattle-ir`.

## Related

- [Lift ExportSchema and EffectTable into rattle-ir for mir2llvm, mir2js, and snek-ffi](/quest/m13/rattle-ir-export-schema.md) - provides the frozen `LoweredUnit` (`MonoProgram`, `EffectTable`, `ExportSchema`) that range analysis and scalar-peer selection attach to
- [Replace text program.mir and interface.txt with typed .rpkg.zst bundles](/quest/m9/graduate/rpkg-artifact-format.md) - carries the verified `peers` table directly inside `.rpkg.zst`
- [Self-hosting verified MIR→MIR optimizer (`rattle/miropt`)](/quest/m14/miropt/README.md) - owns verified DCE, copy/const folding, function deduplication, tiny-leaf inlining, and `with_storage` SROA across all backends
- [Call a proven loop in place of lanes where a target has no vector registers](https://github.com/kixel-ai/rattle2/issues/239) - shares this proven scalar-peer mechanism (stays open for `mir2rs` while `mir2rs` remains untouched during graduation)
- [Per-crate CGU splitting, stable symbols, and ThinLTO caching in mir2llvm](/quest/m13/llvm-cgu-thinlto.md) - orthogonal build-time multiplier for `mir2llvm`
- [WebAssembly (wasm32) codec backend in mir2llvm](/quest/m13/llvm-wasm32.md) - consumes shared range facts and verified scalar-peer selection
- [Compile MoQ's proven cores to TypeScript](/quest/m14/mir2js-collections-and-moq.md) - consumes `rattle-ir`'s lifted range analysis
- [Spike mir2wasmgc: Rattle MIR straight to WebAssembly GC](/quest/m14/mir2wasmgc-spike.md) - coordinates extracting `mir2js`'s `flow.rs`/`form.rs` into `rattle-ir` so whichever lands first owns the extraction

## Hosts

- linux - proving the scalar-peer equivalence theorem in Rattle requires x86-64 Linux
- x86_64
