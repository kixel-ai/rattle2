# [M] Trim Cargo features, Nix flake inputs, snek rustix, and workspace dep pins

## Goal

Eliminate unused C and Rust default features, dead dependencies, duplicate host compilations, missing target guards, and redundant Nix flake inputs across `rattle2` (`flake.nix`/`flake.lock`, workspace `Cargo.toml`s/`Cargo.lock`, and `parity/crypto`), cutting `flake.lock` from 27 to 11 nodes, removing 40.7% of `zstd-sys`'s `-O3` C compilation, and eliminating the duplicate `rustix`+`linux-raw-sys` (552k LOC) and `serde_json`+`memchr` (33k LOC) host compilations.

Non-goals: replacing `syn` in `rattle-ir/fixtures`, isolating `migrate`, modifying `loom` in `fanout`/`lock_free`, or editing the 29 `moq`/`kodecs` `parity/*` harnesses scheduled for collapse in [`parity-single-pin`](/quest/m9/parity-single-pin.md).

## Plan

Decided 2026-12-25:
- ✅ Wire `.follows` on both `swole` (including `quest`, `flake-utils`, `rust-overlay`) and `rust2` (`flake-utils`, `rust-overlay`, `swole`) in [`flake.nix`](/flake.nix), since `rattle2`'s `quest/nixpkgs` already ships `valgrind 3.27.1` matching `swole`'s `throwIfNot` and `devShells.bench` already installs `pkgs.valgrind` alongside `swole` (rejected: adding `.follows` only on `rust2` while keeping `swole`'s separate `quest`/`nixpkgs` tree).
- ✅ Replace the 5 Unix `rustix` calls in `snek` with a ~25-line documented `unsafe` `libc` shim (`libc` is already in `snek`'s Unix graph via `signal-hook`/`errno`) so `rustix` (73k LOC) and `linux-raw-sys` (480k LOC) no longer compile twice against `tempfile`'s `rustix[fs]` (rejected: keeping `rustix` in `snek` solely to avoid a tiny isolated `unsafe` Unix shim).

Implementation:

- **Collapse duplicate Nix inputs ([`flake.nix`](/flake.nix), [`flake.lock`](/flake.lock)):**
  - On `swole`, add `inputs.quest.follows = "quest"`, `inputs.flake-utils.follows = "quest/flake-utils"`, and `inputs.rust-overlay.follows = "quest/rust-overlay"`; update the stale Valgrind comment to note that `swole` asserts its Valgrind version loudly if `quest/nixpkgs` moves it.
  - On `rust2`, add `inputs.flake-utils.follows = "quest/flake-utils"`, `inputs.rust-overlay.follows = "quest/rust-overlay"`, and `inputs.swole.follows = "swole"`.
  - Run `nix flake lock` and verify `flake.lock` drops from 27 to 11 nodes and `nix develop .#bench --command swole --version` still evaluates cleanly.
- **Trim `zstd` C `-O3` code and delete `rattle-ir`'s `zstd` dev-dep ([`snek/Cargo.toml`](/snek/Cargo.toml), [`rattle-ir/Cargo.toml`](/rattle-ir/Cargo.toml), [`rattle-ir/tests/reads.rs`](/rattle-ir/tests/reads.rs)):**
  - In `snek/Cargo.toml`, set `zstd = { version = "0.14", default-features = false }` (drops `legacy` [7 C files / 25.9k LOC] and `zdict_builder` [4 C files / 5.4k LOC], 40.7% of `zstd-sys` compiled at `-O3`).
  - Delete `zstd = "0.14"` from `rattle-ir/Cargo.toml` `[dev-dependencies]` and replace the two `zstd::encode_all` calls in `rattle-ir/tests/reads.rs` with a small helper emitting valid RFC 8878 §3.1.1 uncompressed `Raw_Block` zstd frames (4-byte magic `0xFD2FB528`, 1-byte FHD, 3-byte block headers chunked to ≤128 KiB) so `cargo test -p rattle-ir` needs no C compiler.
- **Trim `clap`, `toml`, `wasm-encoder`, and dead `snek-ffi` `toml` dep:**
  - Delete unused `toml = { workspace = true }` from [`snek-ffi/Cargo.toml`](/snek-ffi/Cargo.toml).
  - In root [`Cargo.toml`](/Cargo.toml), set `toml = { version = "1", default-features = false, features = ["std", "serde", "parse"] }` (drops `toml_writer` across all 8 crates and all 54 `generated/*/build.rs`).
  - In [`snek/Cargo.toml`](/snek/Cargo.toml), set `clap = { version = "4", default-features = false, features = ["std", "derive", "env", "help", "usage", "error-context"] }` (drops `color` and `suggestions`: 8 crates — `anstream`, `anstyle-parse`, `anstyle-query`, `anstyle-wincon`, `colorchoice`, `is_terminal_polyfill`, `utf8parse`, `strsim`).
  - In [`mir2wasmgc/Cargo.toml`](/mir2wasmgc/Cargo.toml), set `wasm-encoder = { version = "0.264", default-features = false, features = ["std"] }` (drops 3.4k LOC / 18.2% unused `component-model` code).
- **Replace `snek`'s 5 `rustix` calls with a documented `libc` shim ([`snek/Cargo.toml`](/snek/Cargo.toml), [`snek/src/sandbox.rs`](/snek/src/sandbox.rs), [`snek/src/tester/process.rs`](/snek/src/tester/process.rs), [`snek/src/tester/miri.rs`](/snek/src/tester/miri.rs), [`snek/src/tester/test.rs`](/snek/src/tester/test.rs)):**
  - Replace `rustix = { version = "1.1", features = ["process"] }` with `libc = "0.2"` under `[target.'cfg(unix)'.dependencies]` and add a small `snek/src/unix.rs` module wrapping `geteuid`, `getegid`, `setrlimit(RLIMIT_CORE)`, `kill(-pgid, sig)`, `kill(pid, sig)` (with `SAFETY:` comments satisfying `undocumented_unsafe_blocks = "deny"`), and `Signal` constants (`KILL`, `TERM`, `XCPU`).
- **Fix target guards and unify workspace pins:**
  - In [`model/Cargo.toml`](/model/Cargo.toml), split unconditional `getrandom = { workspace = true, features = ["wasm_js"] }` into plain `getrandom = { workspace = true }` plus `[target.'cfg(all(target_arch = "wasm32", target_os = "unknown"))'.dependencies]` with `features = ["wasm_js"]`, and align [`priority/Cargo.toml`](/priority/Cargo.toml)'s target cfg to `target_arch = "wasm32"` to match [`stand-ins/Cargo.toml`](/stand-ins/Cargo.toml).
  - In [`generated/moq_relay/Cargo.toml`](/generated/moq_relay/Cargo.toml), move `klaw` under `[target.'cfg(target_pointer_width = "64")'.dev-dependencies]` and add `#![cfg(target_pointer_width = "64")]` to [`generated/moq_relay/tests/handoff.rs`](/generated/moq_relay/tests/handoff.rs), matching the other 5 `klaw`-tested generated crates.
  - Centralize repeated inline pins across root workspace members (`serde_json`, `swole`, `klaw`, `rand`, `rand_pcg`, `bytes`, `loom`, `rcgen`, `rind-rcgen`, `rind-rustls`, `rustls`) into root `[workspace.dependencies]`. Unify workspace `serde_json` features (`features = ["float_roundtrip", "unbounded_depth"]`) so Cargo stops compiling both `serde_json` (19k LOC) and `memchr` (15k LOC) twice across build-deps and target-deps. Use `rand = { workspace = true }` with `default-features = false` on the three PCG-only root workspace members ([`ffi/Cargo.toml`](/ffi/Cargo.toml), [`generated/flate/Cargo.toml`](/generated/flate/Cargo.toml), and [`parity/Cargo.toml`](/parity/Cargo.toml) — the root workspace member in `Cargo.toml`, not the standalone `parity/*` sub-workspaces).
- **Trim standalone [`parity/crypto/Cargo.toml`](/parity/crypto/Cargo.toml) (its own `[workspace]`, kept separate by [`parity-single-pin`](/quest/m9/parity-single-pin.md), so its pins stay local rather than inheriting from root `[workspace.dependencies]`):**
  - Set `rind = { version = "0.5", default-features = false, features = ["ml-dsa"] }` (drops unused `slh-dsa`) and `rind-rustls = { version = "0.23.5", default-features = false, features = ["std"] }` (drops unused `tls12`), matching [`native/Cargo.toml`](/native/Cargo.toml).
  - Delete `hex = "0.4"` and replace it with ~10-line stdlib `encode_hex`/`decode_hex` helpers in [`parity/crypto/src/driver.rs`](/parity/crypto/src/driver.rs) (keeping `driver::hex`'s `"-"` sentinel for empty input while preserving `""` for the direct `hex::encode` calls at [`parity/crypto/src/random.rs`](/parity/crypto/src/random.rs) lines 59 and 86, and replacing the direct `hex::decode` call at [`parity/crypto/src/handshake.rs`](/parity/crypto/src/handshake.rs) line 28).
- **Verification (tested, not proven):**
  - Run `cargo tree --locked -d -f '{p} [{f}]'` to confirm `rustix`, `linux-raw-sys`, `serde_json`, `memchr`, and `getrandom` no longer double-compile on host, run `cargo tree --locked` (unfiltered) to confirm `toml_writer` and the 8 `clap` color/suggestion crates are absent, and confirm `flake.lock` has 11 nodes.
  - Run `just ci`, `cargo check --manifest-path parity/crypto/Cargo.toml --all-targets`, and `nix develop .#bench --command swole --version`.

## Hosts

- linux - verifies Unix `snek` `libc` shim, `bwrap`/`rattle-root`, `devShells.bench` Valgrind check, and `just ci`
- x86_64

## Related

- [kio: drop nix dependency (50k LOC + libc double-compile) and trim rand default features](https://github.com/moq-dev/moq/issues/14037) - remaining host `libc` duplicate lives upstream in `kio`
- [Migrate wait and generated model tests from klaw 0.6 to klaw 0.7](/quest/m9/migrate-klaw-0-7.md) - updates centralized workspace `klaw` pin cleanly once `0.7.0` publishes
