# [M] Add native Rattle workspace workflow (snek build, snek run, snek test --native)

## Goal

Give pure-Rattle workspaces across the org (`moq`, `kodecs`, `metrics`, and `snek`'s own `m24` crates) a first-class, zero-Cargo development loop — `snek build`, `snek run`, and `snek test --native` — that compiles and runs native Rattle executables, `#[test]` suites, and native-Rattle `klaw` checks directly (defaulting to verified `x86-model` on `x86_64-linux` when supported and opt-in/automatic hosted `mir2llvm` on `aarch64-linux` and `aarch64-darwin`, with `--unproved` fast iteration and `--json` output) without requiring a Rust Cargo wrapper crate.

Non-goals: replacing `snek test` for `mir2rs` Rust targets (`miri`/`asan`/`wasm32`/`armv7`), changing `snek prove`'s strict verification semantics, or adding Windows native proving.

## Plan

Verified baseline on `main`:
- Today, building and running a native Rattle executable requires `snek prove --executable` / `--o3` / `--hosted` / `--unproved` with manual `.tmp/proofs/` path invocation, while `snek test` ([`snek/src/tester.rs`](/snek/src/tester.rs)) drives Cargo/Rust test targets over `generated/*`.
- As org repositories exit Rust completely (keeping Rust only for materialized `crates.io` publication), developers and CI need ergonomic native Rattle build/run/test commands that work uniformly on `x86_64-linux`, `aarch64-linux`, and `aarch64-darwin`.

Implementation steps:

1. **Add `snek build` and `snek run` subcommands ([`snek/src/main.rs`](/snek/src/main.rs), `snek/src/cmd/`):**
   - `snek build [CRATE] [--release | --o3] [--hosted] [--from-mir] [--unproved] [--out PATH] [--json]`: builds a program crate (verified x86-64 default on `x86_64-linux`; hosted `mir2llvm` automatically on non-x86-64 hosts or when `--hosted` / `hosted = true` is set; `--from-mir` compiles a hosted executable directly from fetched proved `.rpkg.zst` MIR without running Rattle's prover, so non-proving hosts like `x86_64-windows` can build hosted executables once [`hosted-windows-x64-runtime.md`](/quest/m24/hosted-windows-x64-runtime.md) lands), never silently downgrading a proved build to `--unproved` and printing explicit verification tier (`proven`, `conditional`, `tested (mir2llvm)`, or `unproved`).
   - `snek run [CRATE] [build flags] -- [ARGS...]`: builds (hitting cache) and executes the resulting native binary with forwarded arguments, stdin/stdout/stderr, and exit status.
2. **Add `snek test --native` ([`snek/src/tester.rs`](/snek/src/tester.rs), [`snek/src/plan.rs`](/snek/src/plan.rs)):**
   - Run native Rattle `#[test]` suites across selected library/program crates (supporting `--filter`, `--jobs`, `--unproved` for fast dev-loop testing vs proved `--tests` default, and `--json` summary output) without invoking `cargo` or requiring `[rs]` exports.
   - Ensure hosted `mir2llvm` test binaries run cleanly on `aarch64-linux` and `aarch64-darwin` alongside native `x86-model` test binaries on `x86_64-linux`, reporting exact verification tier (`proven` vs `tested (mir2llvm)`).
3. **Document & verify (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged (proved `snek build` / `snek test --native` runs Rattle's prover identically to `snek prove`).
   - **Tested only:** add end-to-end CLI tests in `snek/tests/` exercising `snek build`, `snek run -- ...`, and `snek test --native` (both proved and `--unproved`, plus fail-closed error reporting when `--unproved` is omitted on unproved code), update [`docs/proving.md`](/docs/proving.md), and run `just fix` + `nix develop --command quest gate just ci`.

## Related

- [Wire rs, c, js, ffi, tv, release, build, run, and test into native-Rattle snek](/quest/m24/rattle-snek-cli-backends-and-test.md) - self-hosted `snek` carries forward these exact subcommands
- [`kixel-ai/rattle#238`](https://github.com/kixel-ai/rattle/issues/238) - fast incremental unproved `--mir` speeds up `snek build --unproved` / `snek test --native --unproved`

## Hosts

- linux - verifies verified x86-64 and ARM64 hosted `snek build`/`run`/`test --native`
- macos - verifies Apple Silicon hosted `snek build`/`run`/`test --native`
- x86_64
- aarch64
