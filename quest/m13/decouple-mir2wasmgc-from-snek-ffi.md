# [S] Sever mir2wasmgc from snek-ffi by extracting snek-ts

## Goal

Remove [`mir2wasmgc`](/mir2wasmgc/Cargo.toml)'s Cargo dependency on [`snek-ffi`](/snek-ffi/Cargo.toml) (which transitively pulls in `mir2llvm`, `mir2rs`, `rattle-lower`, and C/C++/Go/Swift/Python generators) by moving the self-contained TypeScript `.d.ts` generator ([`snek-ffi/src/typescript.rs`](/snek-ffi/src/typescript.rs)) into a tiny zero-backend-dep leaf crate `snek-ts` shared by `mir2wasmgc` and `snek-ffi`.

Non-goals: unifying `snek.toml` parsers across workspace crates (not worth cross-crate churn for small partial `#[derive(Deserialize)]` structs), or changing the generated `.d.ts` API surface (settled in [`ffi-node-and-react-native.md`](/quest/m13/ffi-node-and-react-native.md) and [`wasmgc-subtype-enums.md`](/quest/m14/wasmgc-subtype-enums.md)).

Proven vs tested: Rattle proves 64-bit MIR; `.d.ts` and dispatch-table generation are **tested** only.

## Plan

### Why this pays back immediately

- [`mir2wasmgc/Cargo.toml`](/mir2wasmgc/Cargo.toml) currently depends on `snek-ffi` **strictly** to import `snek_ffi::typescript` (used in [`mir2wasmgc/src/typescript.rs`](/mir2wasmgc/src/typescript.rs) and [`mir2wasmgc/src/package.rs`](/mir2wasmgc/src/package.rs)).
- [`snek-ffi/src/typescript.rs`](/snek-ffi/src/typescript.rs) depends only on `serde` and `std` and has zero internal callers inside `snek-ffi` today (Node and React Native in [`ffi-node-and-react-native.md`](/quest/m13/ffi-node-and-react-native.md) will also consume it).
- Keeping `typescript.rs` inside `snek-ffi` forces every edit to `mir2llvm`, `mir2rs`, `rattle-lower`, or C/C++/Go/Swift/Python FFI generators to rebuild and re-test `mir2wasmgc`.

### Implementation

1. **Create a tiny `snek-ts` leaf workspace crate:**
   - Move [`snek-ffi/src/typescript.rs`](/snek-ffi/src/typescript.rs) and its unit tests (`snek-ffi/src/typescript/test.rs`) into `snek-ts/src/lib.rs`, depending only on `serde` and `std` (chosen over placing it inside `rattle-lower` so `.d.ts` formatting edits never rebuild `mir2llvm` or `mir2rs`), with `[package.metadata.snek] role = "tool"`.
   - Add `snek-ts` to root [`Cargo.toml`](/Cargo.toml) and add `../snek-ts` to `lib.fileset.unions` in [`snek/package.nix`](/snek/package.nix).
2. **Switch `mir2wasmgc` and `snek-ffi` onto `snek-ts`, and wire gate coverage and docs:**
   - Replace `snek-ffi` with `snek-ts` in [`mir2wasmgc/Cargo.toml`](/mir2wasmgc/Cargo.toml) and update imports in [`mir2wasmgc/src/typescript.rs`](/mir2wasmgc/src/typescript.rs) and [`mir2wasmgc/src/package.rs`](/mir2wasmgc/src/package.rs).
   - Re-export `pub use snek_ts as typescript;` in [`snek-ffi/src/lib.rs`](/snek-ffi/src/lib.rs) (depending on `snek-ts` in [`snek-ffi/Cargo.toml`](/snek-ffi/Cargo.toml)) so in-flight Node/React Native work ([`ffi-node-and-react-native.md`](/quest/m13/ffi-node-and-react-native.md)) keeps working seamlessly.
   - Update [`quest.toml`](/quest.toml):
     - Replace `"snek-ffi/**"` with `"snek-ts/**"` in `[tests.mir2wasmgc]` `paths`, decoupling WasmGC gate invalidation from LLVM/FFI changes.
     - Add `"snek-ts/**"` to setup `inputs` and to `[tests.tools]`, `[tests.snek-ffi]`, `[tests.snek-ffi-c]`, `[tests.snek-ffi-libraries]`, `[tests.snek-ffi-python]`, and `[tests.ffi]` `paths`.
     - Add `-p snek-ts` to `[tests.tools]` `run` and `[tests.snek-ffi]` `run` (`cargo test -p snek-ts -p snek-ffi`) so every gate run covering `snek-ts/**` executes the moved generator unit tests.
   - Update [`README.md`](/README.md) (link to `snek-ffi/src/typescript.rs` -> `snek-ts/src/lib.rs`) and [`quest/m13/ffi-node-and-react-native.md`](/quest/m13/ffi-node-and-react-native.md) so documentation points to `snek-ts` (noting the `snek_ffi::typescript` re-export).

### Checks

- Verify `cargo tree -p mir2wasmgc --edges normal` contains no `snek-ffi`, `mir2llvm`, `mir2rs`, or `rattle-lower` edge (leaving `mir2rs` strictly as a `[dev-dependencies]` test oracle).
- Run `snek-ts` unit tests, `mir2wasmgc` tests, `snek-ffi` tests, and `quest check` (`just ci` / `quest test`).

## Related

- [Migrate mir2rs onto rattle-ir's LoweredUnit and sever snek-ffi's mir2rs dependency](/quest/m13/mir2rs-on-rattle-ir.md) - complementary backend decoupling
- [Node and React Native by snek ffi](/quest/m13/ffi-node-and-react-native.md) - co-consumer of `snek-ts`
- [Wrap and verify MoQ's proven cores for the web](/quest/m14/web-cores.md) - consumer of `mir2wasmgc` TypeScript output

## Hosts

- linux - runs `snek-ts`, `mir2wasmgc`, and `snek-ffi` suites from committed/fetched MIR (`azure-arm`, `fedora`, or `desktop`)
