# [M] Link foreign Rust staticlib drivers behind Rattle FFI facades in snek ffi

## Goal

`snek ffi` and `mir2llvm` link a proven Rattle FFI facade crate together with a companion foreign `extern "C"` Rust `staticlib` (for OS, async runtime, and hardware codec drivers such as `moq-tokio`, `moq-video`, and `moq-audio`) into one multi-platform shared/static library for all seven native languages (C, C++, Python, Kotlin, Swift, Go, Node), with audited `imports.axioms` and zero `rustc_private`.

Non-goals: proving `tokio`, `moq-video`, or `moq-audio` internals in Rattle, lifting `mir2llvm`'s Android and Windows thread-local storage (TLS) restriction (split into parallel `/quest/m18/mir2llvm-android-windows-tls.md`), or modifying `moq-dev/moq` directly (tracked in [moq-dev/moq#13782](https://github.com/moq-dev/moq/issues/13782)).

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan`): ✅ split Android/Windows TLS lowering out into parallel `/quest/m18/mir2llvm-android-windows-tls.md` (`[S]`) and unblock this `[M]` foreign-driver linking quest immediately ahead of `retire-moq-auth` (rejected: keeping TLS and foreign-driver linking bundled in one blocked `[L]` quest).
Decided 2026-12-25: ✅ drop `moq` `0.23/ffi-exporter.md` (`rust2-ffi`) and build `snek ffi` v2 so `moq-ffi` cuts directly from UniFFI to `snek ffi` using Rattle FFI facades linked with foreign Rust `staticlib` drivers (rejected: migrating `moq-ffi` onto `rust2-ffi` in `0.23`; splitting `moq-ffi` at the sans-IO seam and rewriting platform wrappers to drive sockets/codecs separately).

- **Manifest & axiom boundary (`snek.toml`, `mir2llvm`):**
  - Extend `snek ffi`'s library manifest (`[ffi]` / `[c]`) to declare companion foreign static libraries (built by Cargo as `staticlib` per target) alongside the Rattle facade's `extern "C"` declarations and committed `imports.axioms` (reusing the `rattle/native_ffi` and `rattle/c_abi_models` contract pattern).
  - Verify `snek prove --check` fails whenever the verdict requires an axiom missing from `imports.axioms`, and verify `mir2llvm` / `snek ffi pack` links the `mir2llvm` object files and companion `staticlib` into one symbol-filtered library on every target (`x86_64`/`aarch64` Linux, macOS, iOS, Android API 26+, Windows).
  - **Linking split vs pure-Rattle `mir2llvm`:** Pure-Rattle libraries keep `mir2llvm`'s no-SDK one-host path (short system-symbol allowlists). Libraries declaring companion foreign Rust `staticlib` drivers (`tokio`, platform networking, hardware codecs) link against each target's standard platform SDK/linker (the same host/SDK matrix Cargo already uses to build the Rust `staticlib`, preserving `snek ffi pack`'s reproducible packaging and exported-symbol allowlist rather than inflating the no-SDK symbol tables).
- **Driver seam & visibility:**
  - Keep exported symbols strictly limited to the Rattle facade's `snek ffi` surface (hiding internal `extern "C"` driver symbols via linker version scripts / exported-symbol lists so zero Rust driver internals leak into the public ABI).
  - Support passing opaque driver handles and borrowed/owned byte buffers cleanly across the Rattle <-> foreign Rust boundary using `snek ffi`'s linear `opaque` handle rules from [the C functions of `snek ffi`](/docs/snek-ffi.md#other-languages-without-rust2).
- **Verification (proven vs tested):**
  - **Proven:** 64-bit Rattle MIR of the fixture facade crate conditional on its declared `imports.axioms`.
  - **Tested only:** Build a minimal end-to-end fixture in `snek` where a proven Rattle FFI facade calls a Rust `staticlib` driver (spawning a background thread / channel) and is packed and called from C, Python, and Go under ASan/TSan. Add negative integration tests verifying that an unlisted axiom fails `snek prove --check`, an exported internal driver symbol fails the symbol-visibility check, and a borrowed handle cannot be dropped while live.

## Related

- [Add proven async task runtime and C/C++ async handles in snek ffi](/quest/m18/ffi-async-runtime-and-c-cpp.md) - companion async contract for `moq-ffi`
- [Pack the bindings for every registry, reproducibly](/docs/snek-ffi.md#packing-a-release) - provides multi-platform library linking and packaging
- [Replace 0.23 rust2-wasm and rust2-ffi plans with rattle2](https://github.com/moq-dev/moq/issues/13782) - downstream `moq-ffi` cutover waiting on `snek ffi` v2

## Hosts

- linux - proving `[foreign]` fixture facade verdicts and audited axioms requires `x86_64` Linux; Apple targets tested on macOS
- x86_64
