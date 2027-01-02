# [M] Add snek fuzz libFuzzer driver and deterministic corpus replay

## Goal

Add a consumer-facing `snek fuzz <crate> <target>` workflow (consolidating [`#958`](https://github.com/kixel-ai/snek/issues/958) and `#935` Part 2) that compiles Rattle fuzz entry points via [`mir2llvm`](/mir2llvm) with libFuzzer coverage instrumentation, `NativeOptions::is_checked` MIR fact checks + LLVM ASan on lowered Rattle MIR, and ASan+UBSan on the C runtime/shims, plus bounded timeout/RSS limits, crash minimization, corpus merge, deterministic `snek fuzz --replay` for PR gates, and optional `mir2rs` replay parity for `crates.io`-publishing crates — so pure-Rattle repos (`moq.pro`, `kodecs`) can retire `cargo-fuzz` and nightly `rustc` while fuzzing native `mir2llvm` codegen directly.

Non-goals: porting `snek`'s internal translator differential fuzzers (`mir2llvm-fuzz` and `snek-ffi-fuzz`, owned by [`rattle-fuzzers.md`](/quest/m24/rattle-fuzzers.md)), silently dropping coverage/ASan/`is_checked` instrumentation on targets lacking `libclang_rt.fuzzer`, claiming clang UBSan instruments Rattle MIR directly (UBSan covers only C runtime/shims), or claiming formal proofs over fuzzed code.

## Plan

Verified baseline on `main`:
- [`mir2llvm/src/tools.rs:323-332`](/mir2llvm/src/tools.rs#L323-L332) runs only LLVM's `asan` pass on MIR-emitted LLVM IR when `is_sanitized` is enabled; [`mir2llvm/src/tools.rs:394-404`](/mir2llvm/src/tools.rs#L394-L404) passes `-fsanitize=address,undefined -fsanitize-trap=undefined` to `clang` when compiling C runtime/shims, so UBSan never reaches Rattle MIR directly.
- [`mir2llvm/src/options.rs:37-38`](/mir2llvm/src/options.rs#L37-L38) already provides `NativeOptions::is_checked` (*"Has the program test each fact that is on, and stop at one that doesn't hold, in place of telling LLVM"*), which catches strict arithmetic overflows and invalid MIR assumptions in unproved Rattle code.
- [`snek/src/main.rs:420-455`](/snek/src/main.rs#L420-L455) has no `Fuzz` subcommand; `just fuzz-mir` / `just fuzz-ffi` fuzz only `snek`'s own translators.

Implementation steps:

1. **Verify `libclang_rt.fuzzer` availability and define fail-closed target support:**
   - Audit `llvmPackages_23` (Nix) and the `m22` stripped LLVM 23 tool bundles on `x86_64-linux`, `aarch64-linux`, and `aarch64-darwin` to confirm `libclang_rt.fuzzer` (and ASan/UBSan runtimes) are present and linkable; if stripped bundles omit `libclang_rt.fuzzer`, either include it cleanly or fail closed with an actionable diagnostic naming the missing runtime.
   - Fail closed on unsupported targets (`wasm32`, unsupported Windows configs) rather than silently dropping `-fsanitize=fuzzer`, ASan, or `is_checked`.
2. **Add `mir2llvm` fuzz-target lowering and `snek fuzz` CLI (`snek/src/cmd/`):**
   - Define the Rattle fuzz target declaration/entry-point contract (`fn(bytes: &[u8])` / `LLVMFuzzerTestOneInput` trampoline) and compile lowered MIR with `NativeOptions::is_checked = true` ([`mir2llvm/src/options.rs:37-38`](/mir2llvm/src/options.rs#L37-L38)), LLVM `asan`, and LLVM `SanitizerCoverage` passes, while compiling the C runtime/shims with `-fsanitize=fuzzer,address,undefined -fsanitize-trap=undefined` (honestly reporting `ASan + mir2llvm checked facts (Rattle MIR)` and `ASan + UBSan (C runtime/shims)` — never claiming clang UBSan checks Rattle MIR).
   - Implement `snek fuzz <crate> <target>` supporting bounded execution (`--max-total-time`, `--runs`, `--rss-limit-mb`), corpus directory input/output, crash artifact saving, `--minimize` (`-minimize_crash=1`), `--merge` (`-merge=1`), and `--json` summary output.
   - Implement deterministic `snek fuzz --replay <corpus-dir>` (running every seed in sorted order with zero libFuzzer nondeterminism, suitable for PR gates) and an optional `--with-rs` replay mode that runs the same corpus seeds through `mir2rs` for `crates.io` parity.
   - Coordinate CLI flags and `--json` schema carry-forward into [`rattle-snek-cli-backends-and-test.md`](/quest/m24/rattle-snek-cli-backends-and-test.md) (and keep `[foreign.hosted]` reference-oracle fuzzing composable once [`hosted-llvm-foreign-linking.md`](/quest/m21/hosted-llvm-foreign-linking.md) lands).
3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged (`snek fuzz` is strictly **tested only**).
   - **Tested only:**
     - Positive fuzz target: verify coverage-guided execution discovers a multi-byte branch target within a short bounded run, `--merge` deduplicates corpus files, and `--replay` (including `--with-rs`) passes deterministically.
     - Negative controls (planted bugs): verify `snek fuzz` and `snek fuzz --replay` catch a planted strict arithmetic overflow in unproved Rattle code (proving `NativeOptions::is_checked` traps it, even with no out-of-bounds memory access) and a memory-safety violation (ASan), exit non-zero, and emit a reproducible crash artifact; also verify unsupported targets fail closed by name.
     - Update [`docs/testing.md`](/docs/testing.md) and run `just fix` + `nix develop --command quest gate just ci`.

## Closes

- [Add snek fuzz for coverage-guided libFuzzer targets and deterministic corpus seed replay on Rattle crates](https://github.com/kixel-ai/snek/issues/958)

## Related

- [Add native Rattle test/oracle runner (mir2llvm #[test] + [foreign] C libs), libFuzzer driver (snek fuzz), and swole protocol-2 benchmarks (snek bench --swole)](https://github.com/kixel-ai/snek/issues/935) - Part 2 (`snek fuzz`) consolidated here
- [Link [foreign.hosted] C reference oracles and dual mir2llvm/mir2rs checks in snek test --native](/quest/m23/native-rattle-oracle-and-dual-backend-tests.md) - sibling native testing runner
- [Support declared [foreign] linking and conditional axioms in hosted mir2llvm builds](/quest/m21/hosted-llvm-foreign-linking.md) - enables differential C reference-oracle fuzz targets
- [Wire rs, c, js, ffi, tv, release, build, run, and test into native-Rattle snek](/quest/m24/rattle-snek-cli-backends-and-test.md) - self-hosted `snek` carries forward `snek fuzz`
- [Port mir2llvm-fuzz and snek-ffi-fuzz differential fuzzers to native Rattle](/quest/m24/rattle-fuzzers.md) - internal translator fuzzers (distinct scope)

## Hosts

- linux - verifies libFuzzer + ASan/UBSan builds, planted-bug detection, replay, and `just ci`
- macos - verifies Apple Silicon `libclang_rt.fuzzer` linking and replay
- x86_64
- aarch64
