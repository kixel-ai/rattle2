# [M] Link [foreign.hosted] C reference oracles and dual mir2llvm/mir2rs checks in snek test --native

## Goal

Extend `snek test --native` (established by [`native-rattle-workspace-workflow.md`](/quest/m24/native-rattle-workspace-workflow.md)) with declared `[foreign.hosted]` C reference-oracle linking (`libopenh264`, `libavcodec`, `libopus`, etc.), deterministic oracle version/input hashing with fail-closed missing-library/missing-tool refusal, and dual `mir2llvm` + `mir2rs` verification from shared `.rt` test suites — so `moq-dev/kodecs` can retire outer Rust test harnesses without losing `crates.io`, SIMD, 32-bit, or Miri parity coverage.

Non-goals: duplicating the core `snek test --native` runner (owned by [`native-rattle-workspace-workflow.md`](/quest/m24/native-rattle-workspace-workflow.md)), bundling libFuzzer (`snek fuzz`, split into [`snek-fuzz-libfuzzer-and-replay.md`](/quest/m23/snek-fuzz-libfuzzer-and-replay.md)), bundling `swole` benchmark discovery (split into [`snek-bench-swole-discovery.md`](/quest/m23/snek-bench-swole-discovery.md)), or claiming Rattle proofs over foreign C reference oracles or unproved test harnesses.

## Plan

Verified baseline on `main`:
- [`snek/src/main.rs:420`](/snek/src/main.rs#L420) and [`snek/src/tester.rs:1-3`](/snek/src/tester.rs#L1-L3) currently run `snek test` only over Cargo/Rust `mir2rs` crates.
- Contrary to `#935`'s premise that `snek prove --tests` is x86-64-only, [`snek/src/plan.rs:2085-2115`](/snek/src/plan.rs#L2085-L2115) already runs `snek prove --tests` via hosted `mir2llvm` (`hosted-test`) on ARM64 Linux and macOS — the real remaining gaps (after [`native-rattle-workspace-workflow.md`](/quest/m24/native-rattle-workspace-workflow.md) adds unproved `#[test]` suites) are hardcoded `is_foreign: false` at [`snek/src/plan.rs:2076`](/snek/src/plan.rs#L2076) (preventing `[foreign.hosted]` C oracle linking) and dual `mir2llvm` + `mir2rs` execution from shared `.rt` test suites.
- **Sequencing note:** This quest builds on `snek test --native` from [`native-rattle-workspace-workflow.md`](/quest/m24/native-rattle-workspace-workflow.md) (tracked in `## Waiting` because `quest check` forbids `m23` listing an `m24` quest under `## Required`, preventing premature scheduling once `hosted-llvm-foreign-linking.md` lands).

Implementation steps:

1. **Link declared `[foreign.hosted]` C reference oracles into `snek test --native`:**
   - Reuse PR `#918`'s `[foreign.hosted]` manifest contract ([`hosted-llvm-foreign-linking.md`](/quest/m21/hosted-llvm-foreign-linking.md)) for test targets so test crates can link declared C reference libraries (`libopenh264`, `libavcodec`, `libopus`, or local C shims) without lifting `is_foreign: false` on pure library proofs.
   - Hash oracle library/shim inputs and reported tool/library versions into the test cache key; fail closed by name whenever a declared oracle library, header, or tool is missing or mismatched (never silently skipping oracle tests).
   - Keep verification tiers strictly explicit in text and `--json` output (`tested (mir2llvm + foreign oracle)` / `unproved` harness over `proven` library MIR).
2. **Add dual `mir2llvm` + `mir2rs` execution from shared `.rt` test suites:**
   - Add an explicit dual-backend mode (e.g. `snek test --native --with-rs` or manifest-configured dual verification) that compiles and runs the same `.rt` test cases against both hosted `mir2llvm` and `mir2rs` (covering `avx2`/`no-avx2`/`no-fma`, 32-bit, and Miri targets where configured) so retiring outer Rust harnesses in `kodecs` never drops `crates.io` `mir2rs` coverage.
   - Carry forward the CLI flags and `--json` schema into [`rattle-snek-cli-backends-and-test.md`](/quest/m24/rattle-snek-cli-backends-and-test.md).
3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged.
   - **Tested only:**
     - Add an end-to-end fixture linking a small local C reference oracle into `snek test --native`, verifying differential pass, cache invalidation when the C oracle changes, and fail-closed refusal when the oracle library is missing or returns a mismatched result.
     - Verify dual `mir2llvm` + `mir2rs` execution catches a planted `mir2rs`-only or oracle-divergence failure fail-closed.
     - Update [`docs/proving.md`](/docs/proving.md) / [`docs/testing.md`](/docs/testing.md) and run `just fix` + `nix develop --command quest gate just ci`.

## Required

- [Support declared [foreign] linking and conditional axioms in hosted mir2llvm builds](/quest/m21/hosted-llvm-foreign-linking.md) - settles the `[foreign.hosted]` C library and axiom schema

## Waiting

- kixel-ai/snek: [Add native Rattle workspace workflow (snek build, snek run, snek test --native)](/quest/m24/native-rattle-workspace-workflow.md) lands on `main` so `snek test --native` exists to extend (kept in `## Waiting` instead of `## Required` because `quest check` forbids `m23` requiring `m24`). Check `test ! -e quest/m24/native-rattle-workspace-workflow.md`.

## Closes

- [Add native Rattle test/oracle runner (mir2llvm #[test] + [foreign] C libs), libFuzzer driver (snek fuzz), and swole protocol-2 benchmarks (snek bench --swole)](https://github.com/kixel-ai/snek/issues/935)

## Related

- [Add native Rattle workspace workflow (snek build, snek run, snek test --native)](/quest/m24/native-rattle-workspace-workflow.md) - establishes `snek test --native` and unproved `#[test]` execution (logical prerequisite in `m24`)

- [Add snek fuzz libFuzzer driver and deterministic corpus replay](/quest/m23/snek-fuzz-libfuzzer-and-replay.md) - Part 2 of `#935` (`snek fuzz`), kept as a separate runner
- [Replace Valgrind Callgrind in snek bench with SwoleSim and native bench discovery](/quest/m23/snek-bench-swole-discovery.md) - Part 3 of `#935` (`snek bench` / `SWOLE_PROTOCOL` v3), kept as a separate runner
- [Wire rs, c, js, ffi, tv, release, build, run, and test into native-Rattle snek](/quest/m24/rattle-snek-cli-backends-and-test.md) - self-hosted `snek` carries forward oracle and dual-backend `snek test --native` flags
- [Add Windows x86-64 hosted runtime to mir2llvm](/quest/m24/hosted-windows-x64-runtime.md) - enables Windows native test execution

## Hosts

- linux - verifies `[foreign.hosted]` oracle linking, dual `mir2llvm`+`mir2rs` tests, and `just ci`
- macos - verifies Apple Silicon hosted oracle test execution
- x86_64
- aarch64
