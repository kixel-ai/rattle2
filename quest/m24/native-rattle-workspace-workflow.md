# [M] Add native Rattle workspace workflow (snek build, snek run, snek test --native)

## Goal

Give pure-Rattle workspaces across the org (`moq`, `kodecs`, `metrics`, and `snek`'s own `m24` crates) a first-class, zero-Cargo development loop — `snek build`, `snek run`, and `snek test --native` — that compiles and runs native Rattle executables, `#[test]` suites, and native-Rattle `klaw` checks directly (defaulting to verified `x86-model` on `x86_64-linux` when supported and opt-in/automatic hosted `mir2llvm` on `aarch64-linux` and `aarch64-darwin`, with explicit `-O0`/`-O3` optimization selection on `--unproved` test/bench/simulator harnesses linked against proven or `snek fetch`'d library `.rpkg.zst` MIR without re-proving library dependencies, and `--json` output) without requiring a Rust Cargo wrapper crate.

Non-goals: replacing `snek test` for `mir2rs` Rust targets (`miri`/`asan`/`wasm32`/`armv7`), changing `snek prove`'s strict verification semantics, linking `[foreign.hosted]` C reference oracles (tracked separately in [`#935`](https://github.com/kixel-ai/snek/issues/935) once hosted foreign linking lands), or adding Windows native proving.

## Plan

Verified baseline on `main`:
- Today, building and running a native Rattle executable requires `snek prove --executable` / `--o3` / `--hosted` / `--unproved` with manual `.tmp/proofs/` path invocation, while `snek test` ([`snek/src/tester.rs:1`](/snek/src/tester.rs#L1), [`snek/src/main.rs:420`](/snek/src/main.rs#L420)) drives Cargo/Rust test targets over `generated/*`.
- Note on existing hosted test and `--unproved` behavior:
  - `snek prove --tests` **already runs hosted on ARM64 Linux and macOS** via hosted `mir2llvm` (`hosted-test` in [`snek/src/plan.rs:2082-2110`](/snek/src/plan.rs#L2082-L2110)), not x86-64-only, but it unconditionally proves test bodies with AnTT ([`snek/src/plan.rs:990-994`](/snek/src/plan.rs#L990-L994)), which is infeasible for large unproved fuzzers, simulators, and differential harnesses.
  - `snek prove --unproved` **already builds at `-O3`** on both backends — native x86-64 `build()` always passes `-O3` ([`snek/src/plan.rs:2229-2230`](/snek/src/plan.rs#L2229-L2230)) and hosted `entry()` passes `Some(Level::O3)` ([`snek/src/plan.rs:1495`](/snek/src/plan.rs#L1495)). The real gaps for pure-Rattle workspaces (including [`#936`](https://github.com/kixel-ai/snek/issues/936)) are:
    - There is no `-O0` fast-iteration optimization level for unproved builds (optimization level is conflated with `group = "mode"` in [`snek/src/main.rs:248-266`](/snek/src/main.rs#L248-L266) rather than exposed as an orthogonal `-O <0|3>` flag).
    - `Mode::Unproved` rejects library crates ([`snek/src/plan.rs:928-934`](/snek/src/plan.rs#L928-L934)), so unproved `#[test]` suites on library crates cannot run.
    - `Mode::Unproved` compiles library dependencies from source with no proof ([`snek/src/plan.rs:1479,2247`](/snek/src/plan.rs#L1479)); it cannot link an unproved `.rt` harness directly against already-proven or `snek fetch`'d library `.rpkg.zst` MIR.
- As org repositories exit Rust completely (keeping Rust only for materialized `crates.io` publication), developers and CI need ergonomic native Rattle build/run/test commands that work uniformly on `x86_64-linux`, `aarch64-linux`, and `aarch64-darwin`.

Implementation steps:

1. **Add `snek build` and `snek run` subcommands ([`snek/src/main.rs`](/snek/src/main.rs), `snek/src/cmd/`):**
   - `snek build [CRATE] [-O <0|3>] [--hosted] [--from-mir] [--unproved] [--out PATH] [--json]`: builds a program crate (verified x86-64 default on `x86_64-linux`; hosted `mir2llvm` automatically on non-x86-64 hosts or when `--hosted` / `hosted = true` is set; `--from-mir` compiles a hosted executable directly from fetched proved `.rpkg.zst` MIR without running Rattle's prover, so non-proving hosts like `x86_64-windows` can build hosted executables once [`hosted-windows-x64-runtime.md`](/quest/m24/hosted-windows-x64-runtime.md) lands).
   - Expose `-O <0|3>` (written `-O0` / `-O3`) as one consistent optimization flag across `snek build`, `snek run`, and `snek test --native` (with `-O0` adding fast unproved edit-test compilation alongside the existing `-O3` path on both `rattle build --unproved` and hosted `mir2llvm`, instead of conflating optimization with clap's `mode` group).
   - Support linking unproved `.rt` harness crates against already-proven or `snek fetch`'d library `.rpkg.zst` MIR (instead of recompiling library dependencies unproved from source), under explicit crate/target discovery and a bounded resource policy.
   - Strictly preserve verification-tier honesty: never silently downgrade a proved build to `--unproved`. Report the harness tier (`proven` vs `unproved`), library MIR tier (`proven` / `conditional` / `unproved`), and lowering tier (`x86-model` vs `tested (mir2llvm)`) as separate `--json` fields alongside exact compiler and library MIR hashes, and label the combined binary's overall verification tier `unproved` whenever the harness is `--unproved` (since library proofs assume caller preconditions that an unproved harness does not establish).
   - `snek run [CRATE] [build flags] -- [ARGS...]`: builds (hitting cache) and executes the resulting native binary with forwarded arguments, stdin/stdout/stderr, and exit status (supporting corpus-emitting binaries such as `parity.bin` generators for `snek js` cross-checks).
2. **Add `snek test --native` ([`snek/src/tester.rs`](/snek/src/tester.rs), [`snek/src/plan.rs`](/snek/src/plan.rs)):**
   - Run native Rattle `#[test]` suites across selected library and program crates under explicit test discovery and bounded parallelism/resource limits (supporting `--filter`, `--jobs`, `--unproved` with `-O0`/`-O3` vs proved `--tests` default, linking against proven/fetched library `.rpkg.zst` MIR, and `--json` summary output with separate harness/library-MIR/lowering tier fields and compiler/library MIR hashes) without invoking `cargo` or requiring `[rs]` exports.
   - Ensure hosted `mir2llvm` test binaries run cleanly on `aarch64-linux` and `aarch64-darwin` alongside native `x86-model` test binaries on `x86_64-linux`, labeling the lowering tier explicitly (`x86-model` vs `tested (mir2llvm)`).
3. **Document & verify (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged (proved `snek build` / `snek test --native` runs Rattle's prover identically to `snek prove`; unproved harnesses always report overall tier `unproved`).
   - **Tested only:** add end-to-end CLI tests in `snek/tests/` exercising `snek build`, `snek run -- ...`, and `snek test --native` across proved, `--unproved -O0`, `--unproved -O3`, and unproved-harness-over-fetched-proven-library-MIR flows (verifying `-O0` and `-O3` actually emit distinct optimization levels and match fixture outcomes against each other and Rust baselines where applicable, verifying separate `--json` tier fields and recorded compiler/library MIR hashes, and verifying fail-closed refusal when `--unproved` is omitted on unproved code or library MIR is stale/missing), update [`docs/proving.md`](/docs/proving.md), and run `just fix` + `nix develop --command quest gate just ci`.

## Closes

- [Add native Rattle test and benchmark runner for unproved .rt suites at -O0/-O3 against proven/fetched library MIR](https://github.com/kixel-ai/snek/issues/936)

## Related

- [Wire rs, c, js, ffi, tv, release, build, run, and test into native-Rattle snek](/quest/m24/rattle-snek-cli-backends-and-test.md) - self-hosted `snek` carries forward these exact subcommands
- [`kixel-ai/rattle#238`](https://github.com/kixel-ai/rattle/issues/238) - fast incremental unproved `--mir` speeds up `snek build --unproved` / `snek test --native --unproved`

## Hosts

- linux - verifies verified x86-64 and ARM64 hosted `snek build`/`run`/`test --native`
- macos - verifies Apple Silicon hosted `snek build`/`run`/`test --native`
- x86_64
- aarch64
