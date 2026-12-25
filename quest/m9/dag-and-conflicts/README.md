# Split monolithic module DAGs and decouple parallel-PR conflict magnets

## Goal

Cut cross-crate rebuild fan-out and parallel-PR merge conflict rates across `rattle2` by splitting monolithic Rust and Rattle DAG hubs (`rattle-ir`, `slab`, `kuic_base`), keeping program-only `record` dependencies out of Rattle library closures via `snek.toml` `program-deps`, breaking hot shared registries and entrypoints (`justfile`, `snek/src/main.rs`, `snek/src/testing/{targets,workspace}.rs`, `flake.nix`), and adding missing scoped local fast-path recipes — without duplicating `ci-speedup`, `velocity`, `dep-trim`, or `m13` quests, and without weakening Rattle's 64-bit MIR proof boundary.

Non-goals: duplicating `README.md` splitting (owned by [`split-readme-and-catalog`](/quest/m9/velocity/split-readme-and-catalog.md)), Cargo/FFI lock-convoy removal, `mir2rs-rt` extraction, `snek test` caching, warm `prove --check`/`fetch`, `quest.toml` `snek.toml` glob trimming, `[tests.plans-standing]` split, or minimal `rattle-root` packages (all owned by [`ci-speedup`](/quest/m9/ci-speedup/README.md)), `snek status` / `O(V+E)` scheduler scaling (owned by [`snek-scale-status`](/quest/m9/snek-scale-status.md)), single-pin `parity/*` collapse (owned by [`parity-single-pin`](/quest/m9/parity-single-pin.md)), `mir2rs` migration onto `LoweredUnit` (owned by [`mir2rs-on-rattle-ir`](/quest/m13/mir2rs-on-rattle-ir.md)), or decomposing `rattle/moq_session` (whose final session quest is already in flight and whose slow tests are tracked in [#323](https://github.com/kixel-ai/rattle2/issues/323) and [#339](https://github.com/kixel-ai/rattle2/issues/339)).

## Plan

All five child quests are independently landable in parallel with zero cross-child blockers and explicit landing-order compatibility with [`ci-speedup`](/quest/m9/ci-speedup/README.md) and open `m9` PRs. Shared verification rules:

- Run `just ci` before pushing (and `just mir --upload` on x86-64 Linux whenever Rattle crate graphs or manifests change).
- **Proven vs tested:** Rattle crate splits (`slab_store`, `kuic_varint`) and `program-deps` manifest changes are **proven** up to 64-bit MIR by Rattle's sandboxed prover. All Rust crate splits (`rattle-ir`/`rattle-typed`/`rattle-lower`), `snek` CLI/registry refactors, `just` modules, fast-path recipes, and Nix module splits are **tested** only, never claimed proven.

## Related

- [Eliminate CI lock convoys, warm-check overhead, and test harness stalls](/quest/m9/ci-speedup/README.md) - complementary CI execution, caching, `mir2rs-rt`, and `quest.toml` speedups
- [Split README.md into per-crate docs and generate the proven catalog](/quest/m9/velocity/split-readme-and-catalog.md) - complementary root `README.md` conflict removal
- [Sub-second snek status, O(V+E) weighted Rust scheduler, and multi-crate check](/quest/m9/snek-scale-status.md) - complementary `snek` scheduler and `status` scaling
- [Unify oracle upstream pins and collapse parity/* into parity/moq and parity/kodecs](/quest/m9/parity-single-pin.md) - complementary `snek.toml` pin consolidation
- [Migrate mir2rs onto rattle-ir's shared middle-end and sever snek-ffi from mir2rs](/quest/m13/mir2rs-on-rattle-ir.md) - downstream consumer of `rattle-lower` once `m9/graduate` settles
