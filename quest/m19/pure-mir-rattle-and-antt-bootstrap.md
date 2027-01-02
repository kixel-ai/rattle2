# [M] Support pure-MIR rattle and native-Rattle antt builds in compiler.py and bootstrap-arm64.sh

## Goal

Support pure-MIR (zero-`rustc`, zero-`libantt.a`, zero-`antt.shims`, zero-`libunwind.a`) builds of `rattle`, `antt`, and `antt-core` in [`rattle/hosted/compiler.py`](/rattle/hosted/compiler.py), [`rattle/bootstrap-arm64.sh`](/rattle/bootstrap-arm64.sh), and [`rattle/stdlib.sh`](/rattle/stdlib.sh) with reproducible offline stage verification and bounded `mir2llvm` compile time and peak RSS, and migrate the remaining `extern "Rust"` blocks in `rattle/` (`rattle/hosted/example`, `rattle/native_bench`, `rattle/native_crypto`) without breaking `m24`-gated consumers.

Non-goals: implementing native-Rattle AnTT itself (tracked upstream in [`kixel-ai/rattle#247`](https://github.com/kixel-ai/rattle/pull/247)), deleting `rattle/native_crypto` ahead of [`retire-migrate-and-native-rust-shells.md`](/quest/m24/retire-migrate-and-native-rust-shells.md)'s `moq-dev/moq#15166` gate, or breaking existing pinned `snek.toml` commits ahead of the native-Rattle AnTT cutover.

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-import` for [`#943`](https://github.com/kixel-ai/snek/issues/943)):
- ✅ Plan as a `[M]` `Waiting` quest in `m19` gated on native-Rattle AnTT landing in `kixel-ai/rattle` ([`kixel-ai/rattle#247`](https://github.com/kixel-ai/rattle/pull/247)), covering pure-MIR export/bootstrap/bundle-packaging of `rattle`, `antt`, and `antt-core` (`compiler.py`, `bootstrap-arm64.sh`, `stdlib.sh`) plus migrating remaining `extern "Rust"` blocks to `extern "C"` (or retiring `rattle/hosted/example` shims once `extern "Rust"` is dropped upstream, while leaving `rattle/native_crypto` deletion strictly to `m24`'s `moq-dev/moq#15166` gate) (rejected: keeping Rust `build-static.sh` / `libantt.a` / `cargo build` in `stdlib.sh` permanently; deleting `rattle/native_crypto` ahead of `moq-dev/moq#15166` and breaking `native_ffi`/`native_kuic_provider`/`native_moq`; implementing before native-Rattle AnTT crates exist upstream).

Verified baseline on `main`:
- [`rattle/hosted/compiler.py:139`](/rattle/hosted/compiler.py#L139) and [`rattle/hosted/compiler.py:163`](/rattle/hosted/compiler.py#L163) unconditionally generate `antt.shims`, hash it into `SHA256SUMS`, and copy `export/antt.shims` to `out/antt.shims`.
- [`rattle/bootstrap-arm64.sh:57-65`](/rattle/bootstrap-arm64.sh#L57-L65) unconditionally runs `rattle/remapped-rustc.sh` + `bootstrap/build-static.sh` (requiring `rustc`/`cargo`) to build `libantt.a`, links `libunwind.a` on Linux, and passes them to `mir2llvm --example hosted`.
- [`rattle/stdlib.sh:83-118`](/rattle/stdlib.sh#L83-L118) (`listings()`) runs `cargo build --manifest-path ../antt/Cargo.toml` on macOS and `build_antt` on Linux, and [`rattle/stdlib.sh:181-183`](/rattle/stdlib.sh#L181-L183) strips and installs that `rustc`-built `antt` binary into `$work/bundle/stdlib/` for [`snek/src/fmt.rs:342`](/snek/src/fmt.rs#L342) (documented at [`docs/proving.md`](/docs/proving.md#the-arm64-bundle), lines 135–137: *"Rust's compiler made each `antt`"*).
- Three remaining `extern "Rust"` sites in `rattle/`: [`rattle/hosted/example/src/main.rt:12`](/rattle/hosted/example/src/main.rt#L12) (tested via [`mir2llvm/tests/kit/shims.rs`](/mir2llvm/tests/kit/shims.rs), `mir2llvm/tests/shims/`, [`mir2llvm/tests/check.rs`](/mir2llvm/tests/check.rs), [`mir2llvm/tests/units.rs:16`](/mir2llvm/tests/units.rs#L16), [`rattle/hosted.sh`](/rattle/hosted.sh), and `just hosted`), [`rattle/native_bench/src/lib.rt:30`](/rattle/native_bench/src/lib.rt#L30) (used by [`rattle/native_bench.sh`](/rattle/native_bench.sh)), and [`rattle/native_crypto/src/foreign.rt:4`](/rattle/native_crypto/src/foreign.rt#L4) / [`foreign.rt:164`](/rattle/native_crypto/src/foreign.rt#L164) (still depended on by `native_ffi`, `native_kuic_provider`, and `native_moq` until `m24/retire-migrate-and-native-rust-shells.md` clears `moq-dev/moq#15166`).

Implementation steps:

1. **Pure-MIR export of `rattle`, `antt`, and `antt-core` ([`rattle/hosted/compiler.py`](/rattle/hosted/compiler.py)):**
   - Update `export_compiler` and `main` to export MIR packages and `SHA256SUMS` for `rattle`, `antt`, and `antt-core` with zero `antt.shims` generation or copy, keeping `snek fmt`'s bundled `antt` and `rattle_format` binaries intact.
2. **Zero-`rustc` pure-MIR bootstrap and stdlib bundle ([`rattle/bootstrap-arm64.sh`](/rattle/bootstrap-arm64.sh), [`rattle/stdlib.sh`](/rattle/stdlib.sh), [`docs/proving.md`](/docs/proving.md)):**
   - Remove `remapped-rustc.sh`, `bootstrap/build-static.sh`, `libantt.a`, and Linux `libunwind.a` from [`rattle/bootstrap-arm64.sh`](/rattle/bootstrap-arm64.sh) (coordinating with self-hosted `snek` if [`self-host-bootstrap-and-retire-rust-snek.md`](/quest/m24/self-host-bootstrap-and-retire-rust-snek.md) has already replaced `cargo build --release -p mir2llvm --example hosted`).
   - Update [`rattle/stdlib.sh`](/rattle/stdlib.sh) (`listings()` at lines 83–118 and packaging at lines 181–183) to build/package native-Rattle `antt` from MIR instead of `cargo build --manifest-path ../antt/Cargo.toml` / `build_antt`, remove stale `LICENSE-LIBUNWIND` bundling where no longer linked, and update [`docs/proving.md`](/docs/proving.md#the-arm64-bundle) (`"Rust's compiler made each antt"`).
   - Verify reproducible offline stage-1 == stage-2 hashes (`just self-host`) and record `mir2llvm` compile wall-clock time and peak RSS on `aarch64-linux` (`azure-arm`) and `aarch64-darwin`.
3. **Migrate or retire remaining `extern "Rust"` blocks cleanly:**
   - If `kixel-ai/rattle` removes `extern "Rust"` before [`retire-migrate-and-native-rust-shells.md`](/quest/m24/retire-migrate-and-native-rust-shells.md) clears `moq-dev/moq#15166`, migrate the `extern "Rust"` blocks in `rattle/native_crypto` and `rattle/native_bench` to `extern "C"` (leaving deletion of `rattle/native_crypto` strictly to `m24` once `moq-dev/moq#15166` owns the relay so `native_ffi`, `native_kuic_provider`, `native_moq`, and `rattle/native_bench.sh` do not break).
   - Once `extern "Rust"` is removed upstream, retire `rattle/hosted/example` together with its full shim harness: [`mir2llvm/tests/kit/shims.rs`](/mir2llvm/tests/kit/shims.rs), `mir2llvm/tests/shims/`, the `shims` part of [`mir2llvm/tests/check.rs`](/mir2llvm/tests/check.rs), [`mir2llvm/tests/units.rs:16`](/mir2llvm/tests/units.rs#L16), [`rattle/hosted.sh`](/rattle/hosted.sh), and the `just hosted` recipe.
4. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** Rattle MIR proofs produced by the pure-MIR `rattle` and `antt` binaries remain **proven** by AnTT, verified via byte-for-byte MIR parity against `x86_64-linux`.
   - **Tested only:** `compiler.py`, `bootstrap-arm64.sh`, `stdlib.sh`, `just self-host` reproducibility, compile-time/RSS measurements, `just test-fmt`, `just fix`, and `nix develop --command quest gate just ci`.

## Closes

- [Support pure-MIR (zero-libantt.a / zero-rustc) rattle and native-Rattle antt builds in compiler.py and bootstrap-arm64.sh](https://github.com/kixel-ai/snek/issues/943)

## Waiting

- kixel-ai/rattle: native-Rattle AnTT (`antt` and `antt-core` replacing Rust `libantt.a`) lands on `kixel-ai/rattle` `main`, tracked in [`kixel-ai/rattle#247`](https://github.com/kixel-ai/rattle/pull/247). Check `gh pr view 247 --repo kixel-ai/rattle --json state` and `kixel-ai/rattle` commits removing `bootstrap/build-static.sh`.

## Related

- [Retire migrate and native Rust shells](/quest/m24/retire-migrate-and-native-rust-shells.md) - owns deleting `rattle/native_crypto` once `moq-dev/moq#15166` owns the native QUIC+TLS relay (and note `rattle/native_bench` is not yet listed there)
- [Self-host bootstrap and retire Rust snek](/quest/m24/self-host-bootstrap-and-retire-rust-snek.md) - replaces `cargo build --release -p mir2llvm --example hosted` in bootstrap

## Hosts

- linux - exports pure-MIR packages, runs `bootstrap-arm64.sh`, `just self-host`, and `just ci`
- macos - builds and verifies `aarch64-darwin` pure-MIR `rattle` + `antt` bundle
- x86_64
- aarch64
