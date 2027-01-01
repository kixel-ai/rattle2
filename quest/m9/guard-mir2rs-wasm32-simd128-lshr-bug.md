# [M] Fail closed on rustc LLVM 23 wasm32 +simd128 u8/u16 right-shift miscompilation in mir2rs

## Goal

Guard [`mir2rs`](/mir2rs)-generated crates fail-closed against `rustc`/LLVM 23's `wasm32 +simd128` vectorized `u8`/`u16` right-shift miscompilation via a `compile_error!` gated by a zero-`[build-dependencies]`, `std`-only `rustc` probe across `mir2rs::build()`, [`mir2rs-rt`](/mir2rs-rt), and the materialized consumer `build.rs` template (plus `snek test --allow-stale-mir`'s build script), with refusal and scalar-loop differential tests, explicit `snek test --target simd128` probe coordination, updated documentation, and downstream `build.rs`-sync issues.

Non-goals:
- Widening or wrapping scalar shifts in [`mir2rs/src/ops.rs`](/mir2rs/src/ops.rs) (mechanically disproven: InstCombine narrows `(0x80u32 >> (by[i] & 7)) as u8` back to buggy `<16 x i8>` `lshr`, and `rotate_right` and unsigned division by powers of two also trigger the miscompilation).
- Relying on `-Cllvm-args=-vectorize-loops=false` / `-vectorize-slp=false` as a standalone fix (Cargo `build.rs` cannot inject `-Cllvm-args` into external Cargo or `crates.io` consumer builds).
- Emitting an unconditional `compile_error!` for `wasm32 +simd128` (which would permanently lock published `crates.io` tarballs out of `wasm32 +simd128` even after downstream users upgrade to a fixed `rustc`).
- Waiting passively on an upstream `rustc` upgrade without a fail-closed guard, or submitting upstream LLVM/Rust bug reports autonomously.

## Plan

Decided 2026-12-31 (orchestrator, `/quest-import` for [`#887`](https://github.com/kixel-ai/snek/issues/887)):
- ✅ Fail closed per [`AGENTS.md`](/AGENTS.md) (matching [`#873`](https://github.com/kixel-ai/snek/issues/873) / [PR `#885`](https://github.com/kixel-ai/snek/pull/885) for `mir2llvm` and [`mir2rs/src/lib.rs#L60-L61`](/mir2rs/src/lib.rs#L60-L61)'s existing 32-bit x86 `sse2` `compile_error!` guard) with a `cfg(mir2rs_wasm_simd128_lshr_ok)` gate driven by a zero-`[build-dependencies]`, `std`-only `rustc` probe in `mir2rs::build()`, `mir2rs-rt/build.rs`, `snek/tests/consumer/build.rs`, and `snek/src/tester/debug_build.rs`, lifting automatically once `rustc` ships a fixed LLVM (rejected: silently shipping miscompiled `wasm32 +simd128` media/codec binaries while waiting on an upstream `rustc` upgrade; an unconditional `compile_error!` that permanently breaks published `crates.io` tarballs on future fixed `rustc`; widening/wrapping shifts in `mir2rs/src/ops.rs` because InstCombine narrows them back and `rotate_right` / div-by-pow2 still miscompile; `-Cllvm-args=-vectorize-loops=false` because Cargo `build.rs` cannot inject `-Cllvm-args` into external Cargo/`crates.io` builds).

Verified baseline on `main`:
- Verified live on `rustc 1.100.1 (20ddd0171 2026-11-25)` / LLVM 23.1.5 ([`rust-toolchain.toml#L2`](/rust-toolchain.toml#L2)) under `--target wasm32-wasip1 -Ctarget-feature=+simd128` at `-O2`/`-O3`: LLVM LoopVectorize and SLP vectorize ordinary scalar Rust — `rt::Int::shr` even with 32-bit checked-shift guards, `u8`/`u16::wrapping_shr`, `u8::rotate_right`, unsigned division by powers of two, widened-then-truncated `(u32 >> k) as u8`, and variable `(x as u8) >> k` — into sign-extended `i32.const -128` / `i32.const -32768` or unmasked `local.get 0` fed directly into `i32.shr_u`.
- Critical architectural constraint: [`mir2rs-rt`](/mir2rs-rt/Cargo.toml) is **not** a `crates.io` Cargo dependency (`publish = false`, zero workspace Cargo dependents). Instead, `mir2rs::runtime()` ([`mir2rs/src/lib.rs#L32-L43`](/mir2rs/src/lib.rs#L32-L43)) embeds `mir2rs-rt/src/{rt,simd}.rs` via `include_str!` into every generated crate. Adding a `build.rs` in `mir2rs-rt/` alone would **not** cover `generated/*` crates or materialized `crates.io` tarballs.
- [`mir2rs/src/lib.rs#L54-L67`](/mir2rs/src/lib.rs#L54-L67) writes `mir.rs` with existing compile-time `compile_error!` guards at `#L58-L61` (pointer width and 32-bit x86 `sse2`).
- [`snek/src/testing/targets.rs#L305-L318`](/snek/src/testing/targets.rs#L305-L318) and [`#L354-L357`](/snek/src/testing/targets.rs#L354-L357) put `simd128` (`wasm32-wasip1 -Ctarget-feature=+simd128`, `-O2`, `wasmtime`) in `group: "host"`, which `snek test --strict-targets` runs in CI ([`quest.toml#L1906-L1914`](/quest.toml#L1906-L1914)).
- [`mir2rs/tests/lints.rs#L52-L57`](/mir2rs/tests/lints.rs#L52-L57), [`mir2rs/tests/sets.rs#L540-L547`](/mir2rs/tests/sets.rs#L540-L547), [`#L820-L851`](/mir2rs/tests/sets.rs#L820-L851), and [`mir2rs/tests/runs.rs#L141-L150`](/mir2rs/tests/runs.rs#L141-L150) (plus `lanes_shift_by_varying_amounts_on_wasm32` in open [PR `#885`](https://github.com/kixel-ai/snek/pull/885)) invoke `cargo clippy` or `rustc` directly with `--target wasm32-* -Ctarget-feature=+simd128`.

Implementation steps:

1. **Emit the fail-closed `compile_error!` guard in generated `mir.rs` and `mir2rs-rt`:**
   - In `module()` ([`mir2rs/src/lib.rs#L54-L67`](/mir2rs/src/lib.rs#L54-L67), right beside the existing 32-bit x86 `sse2` `compile_error!` at `#L60-L61`) and in [`mir2rs-rt/src/lib.rs`](/mir2rs-rt/src/lib.rs), emit:
     ```rust
     #[cfg(all(
         target_arch = "wasm32",
         target_feature = "simd128",
         not(mir2rs_wasm_simd128_lshr_ok)
     ))]
     compile_error!(
         "mir2rs refuses wasm32 +simd128 on this rustc: its LLVM miscompiles vectorized u8/u16 right shifts \
          (https://github.com/kixel-ai/snek/issues/887). Drop +simd128 or upgrade rustc."
     );
     ```
   - Putting the guard in `mir.rs` (generated into every `mir2rs` crate, including materialized `crates.io` packages) AND `mir2rs-rt/src/lib.rs` ensures every generated crate, standalone `rustc` invocation, and `mir2rs-rt` unit test fails closed unless the active `rustc` passed the probe.

2. **Add a shared, zero-`[build-dependencies]`, `std`-only `rustc` probe in every build entry point:**
   - Declare `cargo::rustc-check-cfg=cfg(mir2rs_wasm_simd128_lshr_ok)` unconditionally in:
     1. [`mir2rs/src/config.rs#L68-L70`](/mir2rs/src/config.rs#L68-L70) (`mir2rs::build()`)
     2. `mir2rs-rt/build.rs` (new `std`-only build script; keep zero `[build-dependencies]` in [`mir2rs-rt/Cargo.toml`](/mir2rs-rt/Cargo.toml))
     3. [`snek/tests/consumer/build.rs#L5-L17`](/snek/tests/consumer/build.rs#L5-L17) (the self-contained materialized consumer `build.rs` template documented in [`docs/proving.md`](/docs/proving.md#a-proven-crate-on-cratesio) lines 245–268, preserving [`VISION.md`](/VISION.md#bold-bets)'s zero-`build-dep` `.rs` materialization contract, just like its inline `sha256` helper)
     4. [`snek/src/tester/debug_build.rs#L4-L7`](/snek/src/tester/debug_build.rs#L4-L7) (`snek test --allow-stale-mir` private workspace build script)
     5. Root [`Cargo.toml#L44-L51`](/Cargo.toml#L44-L51) (`[workspace.lints.rust].unexpected_cfgs`)
   - Gate execution of the probe on `CARGO_CFG_TARGET_ARCH == "wasm32"` AND `CARGO_CFG_TARGET_FEATURE` (comma-separated) containing `"simd128"`, so non-`wasm32+simd128` builds incur zero probe overhead.
   - Probe behavior (shared via one `std`-only module inside this repo for `mir2rs` / `mir2rs-rt` / `snek`, mirrored standalone in `snek/tests/consumer/build.rs` with a unit test verifying parity so they never drift):
     - Feed a minimal `#![no_std]` library source (works offline on any `wasm32-*` target with prebuilt `core` installed — such as `wasm32-unknown-unknown` and `wasm32-wasip1` — with zero `wasmtime`, `llvm-objdump`, or `std` dependency) using **straight-line fixed-size arrays** (no dynamic-length loops, so LLVM emits zero loop trip-count masks like `i32.const -16` or scalar remainder loops):
       - Constant-LHS probes: `probe_u8_16_const(by: &[u8; 16], out: &mut [u8; 16])` (`0x80u8 >> (by[i] & 7)`), `probe_u8_8_const(by: &[u8; 8], out: &mut [u8; 8])`, and `probe_u16_8_const(by: &[u16; 8], out: &mut [u16; 8])` (`0x8000u16 >> (by[i] & 15)`). (`[u8; 4]` and `[u16; 4]` are omitted from the Rust-source probe because live `rustc 1.100.1` at `-Copt-level=3` leaves both 4-lane arrays scalar, whereas the 8- and 16-lane arrays vectorize deterministically through the same wasm backend 8/16-bit `lshr` legalization; all five IR widths remain covered directly by `mir2llvm`'s IR probe in `#873` / `#885`.)
       - Variable-LHS probes taking a **`u32` parameter** (not `u8`/`u16`, because the wasm ABI already zero-extends narrow params): `probe_u8_16_var(x: u32, by: &[u8; 16], out: &mut [u8; 16])` (`(x as u8) >> (by[i] & 7)`) and `probe_u16_8_var(x: u32, by: &[u16; 8], out: &mut [u16; 8])` (`(x as u16) >> (by[i] & 15)`).
     - Invoke `RUSTC` with `--edition=2024 --crate-type=lib -Copt-level=3 --target $TARGET -Ctarget-feature=+simd128 --emit=asm -o -`. (Verified live on `rustc 1.100.1`: `-Copt-level=3` deterministically vectorizes all five straight-line probe functions through the same buggy wasm backend `lshr` legalization, whereas `-Copt-level=2` unrolls fixed arrays scalarly.) If `RUSTC` exits non-zero (for example, a `-Zbuild-std` build lacking prebuilt `core`), keep refusing fail-closed **and** emit `cargo::warning=...` including `rustc`'s stderr so the caller sees why the probe itself could not run rather than blaming LLVM.
     - Inspect the emitted wasm assembly text directly in Rust (matching [PR `#885`](https://github.com/kixel-ai/snek/pull/885)'s `mir2llvm/src/web/simd128.rs` fail-closed inspection discipline) for each expected `<name>:` .. `end_function` body:
       - **Require positive evidence of vectorization** (`v128.store` in `u8_16`/`u16_8`, `v128.store64_lane` in `u8_8`, plus `i8x16`/`i16x8` lane ops or vector shift lowering). Treat scalar-only output (no `v128.store*`) as **not proven** and refuse fail-closed so a future `rustc` cost-model change that skips vectorizing the small probe cannot prematurely lift the guard while larger codec loops still miscompile.
       - **Inspect the direct left operand of each `i32.shr_u`** (tracking both the wasm operand stack and `local.set` / `local.tee` assignments within the straight-line block, so a reused local such as `local 0` counts as zero-extended once assigned a masked value, and unrelated constants are never rejected): in `*_const` functions, refuse when `i32.shr_u`'s left operand is a negative `i32.const` (e.g. `-128` / `-32768`) or not provably zero-extended to the lane width; in `*_var` functions (where `local 0` starts as an unmasked `x: u32`), refuse when an unmasked value derived from `local 0` reaches `i32.shr_u`'s left operand without an intervening mask or unsigned lane extract (`i32.const 255`/`65535` + `i32.and`, or `i8x16.extract_lane_u`/`i16x8.extract_lane_u`).
     - Emit `cargo::rustc-cfg=mir2rs_wasm_simd128_lshr_ok` **only** when every probe function passes cleanly.
   - Add unit tests for the probe:
     - Live negative control against `rustc 1.100.1` at `-Copt-level=3` (must reject both `*_const` and `*_var`).
     - Live negative control for **scalar-only output** (e.g. `rustc 1.100.1` at `-Copt-level=2` where `[u8; 16]` stays scalar with `i32.store8` and no `v128.store`: must refuse fail-closed, never pass).
     - Negative controls for broken/truncated/missing-symbol assembly and non-zero `rustc` exit (must refuse and emit a `cargo::warning` carrying `rustc`'s stderr).
     - Positive control fixtures captured from real compiler output (real fixed vectorized wasm assembly where `*_const` shifts positive `128`/`32768` and `*_var` masks `local.get 0` with `255`/`65535` before `i32.shr_u`, verifying the guard lifts cleanly on a fixed compiler).
     - A parity check across `mir2rs`, `mir2rs-rt/build.rs`, and `snek/tests/consumer/build.rs`.

3. **Coordinate `snek test --target simd128` and direct-`rustc` / Clippy tests with the probe:**
   - Because [`snek/src/testing/targets.rs`](/snek/src/testing/targets.rs) is `no_std`, probe `rustc` once in `host()` ([`snek/src/tester/cli.rs#L97-L135`](/snek/src/tester/cli.rs#L97-L135), when `simd128` is selected/in-scope) and record the result on `Host` ([`snek/src/testing/targets.rs#L26-L36`](/snek/src/testing/targets.rs#L26-L36), alongside `has_aarch32`).
   - In [`snek/src/testing/targets.rs#L305-L318`](/snek/src/testing/targets.rs#L305-L318) and [`#L354-L357`](/snek/src/testing/targets.rs#L354-L357), when the active `rustc` fails the probe:
     - Configure the `simd128` target for fail-closed refusal verification (following `miri-i586` at [`targets.rs#L433-L437`](/snek/src/testing/targets.rs#L433-L437): `only: Some(&[])`, `runtime: None`, `refuses: &["wire_simd"]`), update `verdict::is_refusal` ([`snek/src/testing/verdict.rs#L220-L232`](/snek/src/testing/verdict.rs#L220-L232)) to match the `#887` `compile_error!` diagnostic, and log an explicit notice naming `#887` and the active `rustc` version so `just ci` / `snek test --strict-targets` verifies the refusal loudly rather than silently skipping or executing miscompiled `simd128` code.
     - Handle external workspaces (`!checkout.workspace.has_translator()` in [`snek/src/tester/deciding.rs#L105`](/snek/src/tester/deciding.rs#L105)) explicitly when `rustc` fails the probe: report `simd128` as skipped by name with `#887` in a default `snek test` run or bare `snek test --strict-targets` (matching `Words::choose` in [`snek/src/tester/cli.rs#L63-L70`](/snek/src/tester/cli.rs#L63-L70), so external repo CI in `moq-dev/kodecs` keeps running all other targets cleanly), and fail with an actionable `#887` error only when `--target` explicitly names `simd128` or a group containing it.
     - Because [`snek/src/tester/passes.rs`](/snek/src/tester/passes.rs) already fingerprints `rustc` and `Target::settings()` includes `runtime`, upgrading `rustc` to a fixed release automatically flips `simd128` back to full `wasmtime` execution and invalidates cached refusal passes.
   - Coordinate direct-`rustc` / Clippy tests:
     - [`mir2rs/tests/lints.rs#L18-L25`](/mir2rs/tests/lints.rs#L18-L25), [`#L52-L57`](/mir2rs/tests/lints.rs#L52-L57): add `cargo::rustc-check-cfg=cfg(mir2rs_wasm_simd128_lshr_ok)` to the test `build.rs`; assert that `wire_simd` on `wasm32-unknown-unknown +simd128` without the probe passing fails closed with `#887`, while keeping non-executed Clippy/MSRV-1.91 linting of `simd.rs`'s `wasm32` arm explicit (passing `--cfg mir2rs_wasm_simd128_lshr_ok` only for that lint-only check with an explicit `#887` comment, or gating on the probe).
     - [`mir2rs/tests/sets.rs#L540-L547`](/mir2rs/tests/sets.rs#L540-L547), [`#L820-L851`](/mir2rs/tests/sets.rs#L820-L851): assert default direct-`rustc` `wasm32 +simd128` fails closed with `#887`, and coordinate the `wasm` float/shift assembly checks cleanly with the probe.
     - [`mir2rs/tests/runs.rs#L141-L150`](/mir2rs/tests/runs.rs#L141-L150) (and `lanes_shift_by_varying_amounts_on_wasm32` added by [PR `#885`](https://github.com/kixel-ai/snek/pull/885)): verify fail-closed refusal on buggy `rustc` and automatically run full `wasmtime` execution once `rustc` passes the probe.

4. **Add scalar-loop differential tests and consumer refusal tests:**
   - In [`mir2rs/tests/runs.rs`](/mir2rs/tests/runs.rs), add scalar-loop differential tests covering `rt::Int::shr` (strict shift), `wrapping_shr`, `rotate_right`, unsigned division by powers of two, and widened-then-truncated `(u32 >> k) as u8` / `(u32 >> k) as u16` splats and variable LHS for `u8`/`u16` across `-O0`, `-O2`, and `-O3`:
     - Assert that default `wasm32-wasip1 -Ctarget-feature=+simd128` compilation fails closed with the `#887` `compile_error!` on buggy `rustc` (and verify `-Ctarget-feature=-simd128` continues to compile and match the host/interpreter exactly).
     - Once the active `rustc` passes the probe, automatically run the compiled `wasm32-wasip1 +simd128` binaries under `wasmtime` and assert exact parity against scalar `wasm32` and host/interpreter across `-O0`, `-O2`, and `-O3`.
   - In [`snek/tests/consumer.rs`](/snek/tests/consumer.rs), verify that a materialized consumer crate fails closed under `wasm32` with `-Ctarget-feature=+simd128` on buggy `rustc` (reporting `#887`), while plain `wasm32` without `+simd128` still builds and passes offline with zero `[build-dependencies]`.

5. **Update docs, coordinate open PRs, and file downstream migration issues:**
   - Update [`docs/mir2rs.md`](/docs/mir2rs.md#what-the-translator-covers), [`docs/simd.md`](/docs/simd.md#kernels-on-vectors), [`docs/testing.md`](/docs/testing.md#which-tests-run-on-32-bits) (noting that `simd128` runs only the `wire_simd` refusal check — not random SIMD inputs — while `rustc` fails the probe, and adding it to the required-compile-errors table), and [`docs/proving.md`](/docs/proving.md#a-proven-crate-on-cratesio) (documenting `cargo::rustc-check-cfg=cfg(mir2rs_wasm_simd128_lshr_ok)`, the zero-`build-dep` `std`-only `rustc` probe in consumer `build.rs`, and the fail-closed `#887` refusal on affected `rustc`/LLVM 23 releases). Also add a one-line verification note and `## Related` link in [`quest/m21/lower-codec-simd-and-masked-ops.md`](/quest/m21/lower-codec-simd-and-masked-ops.md) (in the implementation PR, after [PR `#885`](https://github.com/kixel-ai/snek/pull/885) lands) so future codec SIMD work knows `mir2rs` `wasm32 +simd128` parity tests stay gated on the `rustc` probe. Run `python3 docs/catalog.py --check`.
   - Per [`AGENTS.md`](/AGENTS.md), file downstream migration issues in `moq-dev/kodecs`, `moq-dev/moq`, and `moq-dev/metrics` (linking this PR and `#887`) requesting the full rollout: upgrade pinned `snek`, sync `build.rs` with `check-cfg(mir2rs_wasm_simd128_lshr_ok)` and the `std`-only `rustc` probe, re-materialize (`snek rs materialize`) so generated `mir.rs` carries the `compile_error!` guard, and republish affected `crates.io` crates.
   - **PR sequencing:** coordinate edits with [PR `#885`](https://github.com/kixel-ai/snek/pull/885) (if still open, or adapt to its merged `mir2rs/tests/runs.rs` and `docs/mir2rs.md` changes).

6. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged.
   - **SMT-validated (`mir2llvm-tv`):** unchanged (this miscompilation occurs in `rustc`'s LLVM 23 backend on `mir2rs` output, downstream of MIR).
   - **Tested only:** `cargo test -p mir2rs --test runs --test lints --test sets`, `cargo test -p mir2rs-rt`, `cargo test -p snek --features rs --test consumer`, `just test --target simd128`, `python3 docs/catalog.py --check`, and `nix develop --command quest gate just ci`.

## Closes

- [rustc's LLVM 23 miscompiles vectorized u8/u16 right shifts in mir2rs output for wasm32 +simd128](https://github.com/kixel-ai/snek/issues/887)

## Related

- [Fail closed on LLVM 23 wasm32 +simd128 8/16-bit vector lshr miscompilation](/quest/m14/guard-wasm32-simd128-lshr-bug.md) - sibling `mir2llvm` guard for [`#873`](https://github.com/kixel-ai/snek/issues/873) ([PR `#885`](https://github.com/kixel-ai/snek/pull/885)); match its `mir2llvm/src/web/simd128.rs` fail-closed assembly-probe discipline and coordinate `mir2rs/tests/runs.rs` and `docs/mir2rs.md` edits
- [Lower codec SIMD MIR ops and masked vector loads/stores in mir2llvm and mir2rs](/quest/m21/lower-codec-simd-and-masked-ops.md) - `mir2rs` `wasm32 +simd128` codec parity tests stay gated on the `rustc` probe until a fixed `rustc`/LLVM ships

## Hosts

- linux - tests the `rustc` LLVM 23 `wasm32 +simd128` probe, runs `mir2rs` / `consumer` refusal and differential tests under `wasmtime`, runs `just test --target simd128`, and runs `just ci`
