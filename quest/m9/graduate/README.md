# Graduate proven crates into owning repositories

## Goal

Package `snek` as an external multi-repo toolchain with unauthenticated HTTPS MIR storage, zero-`build-dep` `crates.io` `.rs` materialization, and pinned external Git Rattle dependencies, then graduate `kodecs_h265` and `rbsp` into `moq-dev/kodecs` as Vertical Slice #1 and retire their shadow ports, `parity/` harness, and `just drift` entries here.

## Plan

- **Standalone toolchain first:** bundle `rattle2`'s proof/print scripts inside `snek`, ship both Nix (`packages.${system}.snek`) and prebuilt Linux/macOS/Windows binaries for non-Nix CI, emit canonical typed `.rpkg.zst` bundles (replacing text `program.mir` + `interface.txt`), serve `.rpkg.zst` and stdlib artifacts from public Cloudflare R2 (`mir.moq.dev`) over unauthenticated HTTPS, support zero-`build-dep` Rust generation + `crates.io` `.rs` materialization, and add pinned external Git Rattle deps so shared crates like `rbsp` live in one owning repo.
- **Explicit trust base:** every graduated crate states that Rattle proves its MIR (64-bit `core`/`alloc`), while `mir2rs`, `mir2wasmgc`, `mir2llvm`, `rustc`, and downstream tests are tested only.
- **Retire shadow ports on cutover:** once a crate lands in its owning repo with unique `parity/` vectors migrated into permanent tests, delete its `rattle/` copy, `generated/` crate, `parity/` harness, and `[oracle]` drift pin here.
