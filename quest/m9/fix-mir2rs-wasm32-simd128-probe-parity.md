# [S] Fix mir2rs wasm32 +simd128 probe hygiene, docs, and mir2llvm parity

## Goal

Close the remaining `wasm32 +simd128` probe and cross-backend parity gaps left by [PR #910](https://github.com/kixel-ai/snek/pull/910) and [PR #968](https://github.com/kixel-ai/snek/pull/968):

1. **Fix `mir2rs-rt/src/wasm.rs` & `mir2rs-rt/build.rs` hygiene (and sync the standalone consumer template):**
   - Treat empty `OUT_DIR=""` as unset (`!it.is_empty()`) in [`mir2rs-rt/src/wasm.rs:45`](/mir2rs-rt/src/wasm.rs#L45) instead of writing probe folders into CWD.
   - Preserve `wasm_compile` errors ahead of `remove_dir_all` cleanup errors ([`mir2rs-rt/src/wasm.rs:58-63`](/mir2rs-rt/src/wasm.rs#L58-L63)), fallback unset `RUSTC` to `"rustc"` ([`wasm.rs:10`](/mir2rs-rt/src/wasm.rs#L10)), and emit `cargo::rerun-if-changed` directives in [`mir2rs-rt/build.rs`](/mir2rs-rt/build.rs) so Cargo doesn't re-spawn `rustc` on unrelated edits.
   - Sync [`snek/tests/consumer/build.rs`](/snek/tests/consumer/build.rs) with `mir2rs-rt/src/wasm.rs` (enforced by [`snek/tests/consumer.rs:827`](/snek/tests/consumer.rs#L827)).
2. **Fix stale `cfg` prose in [`docs/mir2rs.md`](/docs/mir2rs.md) (line 198):**
   - Line 198 still says a standalone crate declares none of our `cfg`s, whereas [`docs/proving.md`](/docs/proving.md) instructs standalone crates to copy `snek/tests/consumer/build.rs`, which calls `check_wasm()` and declares `mir2rs_wasm_simd128_lshr_ok`.
3. **Close `mir2rs-rt/src/wasm.rs` and `mir2llvm/src/web/simd128.rs` probe coverage gaps:**
   - Keep `mir2rs-rt/src/wasm.rs` strictly at `-O3` (where `rustc` auto-vectorizes plain Rust loops; `-O0`/`-O2` emit scalar code and would permanently refuse `+simd128` even after LLVM fixes `#887`), and add `u8x4`/`u16x4` probes to `mir2rs-rt/src/wasm.rs` only if verified to auto-vectorize to `v128` stores under `rustc -O3`.
   - Add variable-LHS shift probes to `mir2llvm/src/web/simd128.rs` (which feeds explicit vector IR to `llc` at `-O0` and `-O3`), extending `wrong()` (`mir2llvm/src/web/simd128.rs:170-175`) beyond negative `i32.const` literal matching to inspect LHS zero-extension (`extract_lane_s` vs `extract_lane_u`/mask) so broken variable-LHS lowerings are actually detected.

Non-goals: emitting a second `build.rs` from `snek rs materialize` or allowing `unexpected_cfgs` globally (standalone packages already copy `snek/tests/consumer/build.rs`, which calls `check_wasm()`), bypassing the `wasm32 +simd128` guard before upstream LLVM fixes [#873](https://github.com/kixel-ai/snek/issues/873)/[#887](https://github.com/kixel-ai/snek/issues/887), or rewriting `mir2rs-rt` in Rattle.

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-plan` PR audit + round-1 review):
- ✅ Keep `wasm.rs`/`build.rs` hygiene, `docs/mir2rs.md` line 198 correction, `snek/tests/consumer/build.rs` sync, and `mir2rs`/`mir2llvm` probe matrix parity in a standalone `[S]` `m9` quest, dropping the initially proposed `snek rs materialize` `build.rs` generation after confirming `snek/tests/consumer/build.rs` already runs `check_wasm()` and is synced by `snek/tests/consumer.rs:827` (rejected: colliding with the standalone `build.rs` template or suppressing `unexpected_cfgs` warnings).

Implementation steps:

1. **Harden `mir2rs-rt/src/wasm.rs`, `mir2rs-rt/build.rs`, and `snek/tests/consumer/build.rs`:**
   - Filter empty `OUT_DIR`, ensure cleanup uses a drop guard or never masks `wasm_compile`'s `Err`, default unset `RUSTC` to `"rustc"`, emit `cargo::rerun-if-changed=build.rs` / `src/wasm.rs` in `mir2rs-rt/build.rs`, and keep `snek/tests/consumer/build.rs` in sync (`snek/tests/consumer.rs:827`).
2. **Update [`docs/mir2rs.md`](/docs/mir2rs.md) (line 198):**
   - Align the standalone `cfg` statement with `docs/proving.md` and `snek/tests/consumer/build.rs` (`check_wasm()`).
3. **Close probe matrix gaps (`mir2rs-rt/src/wasm.rs`, `mir2llvm/src/web/simd128.rs`):**
   - Keep `mir2rs-rt/src/wasm.rs` at `-O3` only; verify whether `rustc -O3` auto-vectorizes `u8x4` / `u16x4` loops to `v128` stores and add them (synced to `snek/tests/consumer/build.rs`) if and only if they vectorize cleanly.
   - Add variable-LHS probes to `mir2llvm/src/web/simd128.rs` and extend `wrong()` beyond its negative-`i32.const` check so it detects sign-extended / unmasked variable-LHS shifts (`extract_lane_s` vs `extract_lane_u`/mask), with positive and negative controls in `mir2rs/tests/wasm.rs` and `mir2llvm/src/web/simd128.rs`.
4. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged.
   - **Tested only:** `cargo test -p mir2rs --test wasm --test lints`, `cargo test -p mir2llvm simd128`, `cargo test -p snek --test consumer`, `just fix`, and `nix develop --command just ci`.

## Related

- [PR #910](https://github.com/kixel-ai/snek/pull/910) - added the `mir2rs` `wasm32 +simd128` guard and probe
- [PR #968](https://github.com/kixel-ai/snek/pull/968) - isolated per-probe temporary folders
- [#978](https://github.com/kixel-ai/snek/issues/978) - related `mir2rs` generated lint attributes issue

## Hosts

- linux - runs `mir2rs` wasm/lint tests, `mir2llvm` simd128 probe tests, `snek` consumer tests, and `just ci`
- x86_64
- aarch64
