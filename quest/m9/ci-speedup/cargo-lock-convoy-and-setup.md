# [M] Break Cargo and snek-ffi lock convoys with prebuilt snek setup and per-task target dirs

## Goal

Eliminate the `target/.cargo-lock` and `.tmp/snek-ffi.lock` serialization convoy during concurrent `just ci` runs (where warm 6–20 s tasks hit 730–1,250 s p95 wall times on `azure-x64` with 4–6× wall/CPU blocking ratios), parallelize `[tests.emit]`, trim `[tests.format]`'s repo copy, combine duplicate `nix develop` invocations, and enable `[repo] ci = false` so CI runners and dev hosts share task-cache passes.

Non-goals: changing `quest.toml` path-glob scoping or task splits (owned by [`quest-paths-splits-and-loom`](/quest/m9/ci-speedup/quest-paths-splits-and-loom.md)), changing `snek prove --check` internals (owned by [`warm-prove-and-fetch`](/quest/m9/ci-speedup/warm-prove-and-fetch.md)), or altering `snek`'s Cargo dependencies.

## Plan

Decided 2026-12-25:
- ✅ Add `[setup.snek]` with explicit `inputs` building `snek` (`--bin snek`) and `snek-ffi` examples (`--example replay --example bind`) once into `.tmp/targets/setup`, teach [`rattle/snek.sh`](/rattle/snek.sh) and [`snek-ffi/example.sh`](/snek-ffi/example.sh) to exec prebuilt binaries via `SNEK_BIN` / `SNEK_FFI_REPLAY` / `SNEK_FFI_BIND` (failing loudly if set to a missing or non-executable path), and assign each independent Cargo gate task a persistent `CARGO_TARGET_DIR="$PWD/.tmp/targets/<task>"` (rejected: keeping a single shared `target/` that serializes 15 concurrent gate tasks behind `target/.cargo-lock`; rejected: throwaway `mktemp` target directories that discard Cargo fingerprints every run; rejected: giving `[setup.snek]` empty `inputs` or wiring `[setup.mir]` `after = ["snek"]`, which would either omit source keys or falsely invalidate `mir2js`/`mir2llvm` on `snek` edits).
- ✅ Set `[repo] ci = false` in [`quest.toml`](/quest.toml) (zero code in `*.rs`, `*.sh`, `*.mjs`, or `*.py` reads `CI`) so CI runners (`CI=true`) and local dev hosts share task-cache digests (rejected: leaving `CI` in every task key).
- ✅ Keep `[tests.format]` read-only on the working tree by copying only formattable files (not `.antt`/fixtures/docs) and keeping its own `git init -q && git add -Af` inside the `.tmp/` copy (or running `treefmt --walk filesystem` + `diff -r` against the originals) so `treefmt`'s Git walker does not skip files inside gitignored `.tmp/` (rejected: running `treefmt --fail-on-change` directly on the live working tree, which mutates unformatted files while concurrent tasks read them; rejected: dropping `git init`/`git add` without `--walk filesystem`).

Implementation:

- **Prebuilt `[setup.snek]` and lock-free `snek.sh` / `snek-ffi` helpers ([`quest.toml`](/quest.toml), [`rattle/snek.sh`](/rattle/snek.sh), [`snek-ffi/example.sh`](/snek-ffi/example.sh), [`snek-ffi/test.sh`](/snek-ffi/test.sh), [`snek-ffi/libraries.sh`](/snek-ffi/libraries.sh), [`snek-ffi/python/test.sh`](/snek-ffi/python/test.sh), [`snek-ffi/python/build.sh`](/snek-ffi/python/build.sh)):**
  - Add `[setup.snek]` in [`quest.toml`](/quest.toml) declaring explicit `inputs` covering `snek/**`, `snek-ffi/**`, `rattle-ir/**`, `rattle-lower/**` and `rattle-typed/**` (if already split by [`split-rattle-ir-layers`](/quest/m9/dag-and-conflicts/split-rattle-ir-layers.md)), `mir2rs/**`, `mir2rs-rt/**` (if already extracted by [`snek-test-caching-and-rt`](/quest/m9/ci-speedup/snek-test-caching-and-rt.md)), `mir2js/**`, `mir2llvm/**`, `Cargo.*`, `*/Cargo.toml`, `generated/*/Cargo.toml`, and `rust-toolchain.toml`, running `cargo build -q --target-dir .tmp/targets/setup -p snek --bin snek -p snek-ffi --example replay --example bind` (explicit `--bin snek` is required because passing `--example` disables Cargo's default binary selection).
  - Put `after = ["snek"]` on `[tests.prove]` (NOT `mir`, preserving x86-64 proof runs without fetching unuploaded MIR) and `after = ["snek", "mir"]` only on the tasks that actually execute `SNEK_BIN` or `SNEK_FFI_*` (`uploaded`, `emit`, `crates`, `snek-ffi-c`, `snek-ffi-libraries`, `snek-ffi-python`). Keep `[setup.mir]` independent of `after = ["snek"]` (having `[setup.mir]` build `--bin snek` into `.tmp/targets/setup` directly before running `snek fetch`, which completes before the main phase starts without adding `snek/**` to `mir2js`/`mir2wasmgc`/`mir2llvm`/`clippy`'s `after` cache digests).
  - In [`rattle/snek.sh`](/rattle/snek.sh), if `SNEK_BIN` is set (non-empty), verify `[ -x "$SNEK_BIN" ]` and `exec "$SNEK_BIN" "$@"` — **failing loudly** if `SNEK_BIN` is missing or not executable rather than silently falling back to `cargo run -q -p snek` (keep `cargo run` fallback only when `SNEK_BIN` is unset for interactive runs).
  - In [`snek-ffi/example.sh`](/snek-ffi/example.sh), fast-path `SNEK_FFI_REPLAY` / `SNEK_FFI_BIND` when set (copying or symlinking to `$out` without acquiring `.tmp/snek-ffi.lock` or invoking `cargo build`, and failing loudly if set to a non-executable path).
  - In [`snek-ffi/test.sh`](/snek-ffi/test.sh), if [`ffi-glue-c`](/quest/m13/ffi-glue-c.md) has not yet landed and `ffi-replay` / `.tmp/snek-ffi.lock` is still present, pass `--target-dir "$PWD/.tmp/targets/snek-ffi-c"` (or set `CARGO_TARGET_DIR`) to `rattle/snek.sh test --target asan -- build ...` and drop `.tmp/snek-ffi.lock` around `ffi-replay` so `snek-ffi-c`, `snek-ffi-libraries`, and `snek-ffi-python` never block one another (skip if `ffi-glue-c` has already deleted `ffi-replay` and `.tmp/snek-ffi.lock`).
- **Per-task persistent `CARGO_TARGET_DIR` and `[repo] ci = false` ([`quest.toml`](/quest.toml)):**
  - Set `ci = false` under `[repo]` in [`quest.toml`](/quest.toml).
  - Give each independent Cargo gate task (`clippy`, `tools`, `plans`, `mir2llvm`, `mir2llvm-tv`, `snek-ffi`, `emit`, `mir2js`, `mir2wasmgc`, `native`) its own persistent `CARGO_TARGET_DIR="$PWD/.tmp/targets/<task>"` inside `run` (keeping `run` static so `quest` cache keys stay checkout-independent, while `mbx` shares 100% of compiled units content-addressed across target dirs via `share_workspace_root = true`). Pass `SNEK_BIN`, `SNEK_FFI_REPLAY`, and `SNEK_FFI_BIND` to all gate tasks that run `snek.sh` or `snek-ffi/example.sh`.
- **Parallelize `[tests.emit]`, trim `[tests.format]`, and merge duplicate `nix develop` calls ([`quest.toml`](/quest.toml), [`snek-ffi/programs.sh`](/snek-ffi/programs.sh)):**
  - Parallelize `[tests.emit]`'s 55-crate `for` loop with `xargs -P"$(nproc)"` (or add multi-crate `snek rs emit CRATE...` in [`snek/src/rs.rs`](/snek/src/rs.rs)), dropping warm `emit` from ~20.7 s to ~2–4 s.
  - Narrow `[tests.format]`'s temporary copy to only the files matching `treefmt`'s configured inputs (plus `.editorconfig` and flake/treefmt config) while keeping the working tree 100% read-only, preserving its own `git init -q && git add -Af` inside `$copy` (or using `treefmt --walk filesystem --quiet --no-cache` + `diff -r` against the originals, since `.tmp/` is gitignored by the outer repo), and keeping the `cmp rattle/{moq_wire,moq_model}/src/script.rt` check.
  - Combine the two back-to-back `nix develop "$OLDPWD#go"` calls in [`snek-ffi/programs.sh`](/snek-ffi/programs.sh) (lines 91–92) into a single `nix develop` invocation, and combine the two back-to-back `nix develop .#tv` calls in [`quest.toml`](/quest.toml) (`[tests.mir2llvm-tv]`) into one.
- **Verification (tested, not proven):**
  - Benchmark `rattle/snek.sh pins` with/without `SNEK_BIN`, `[tests.emit]`, `[tests.format]`, and a full concurrent `just ci` via `quest gate` before and after, verifying zero `target/.cargo-lock` blocking messages, verifying an intentionally unformatted `.sh`/`.rs` file fails `[tests.format]`, verifying an invalid `SNEK_BIN` fails loudly, and confirming `quest test --explain-key` keys stay checkout-independent across two paths.
  - Run `just ci` end-to-end.

## Related

- [Split rattle-ir into core, rattle-typed, and rattle-lower crates](/quest/m9/dag-and-conflicts/split-rattle-ir-layers.md) - adds `rattle-lower/**` and `rattle-typed/**` to `[setup.snek]` `inputs` if landed first
- [Write the C functions of snek ffi in Rattle](/quest/m13/ffi-glue-c.md) - deletes `ffi-replay` and `.tmp/snek-ffi.lock` from `snek-ffi/test.sh`

## Hosts

- linux - verifies full gate concurrency, ASan/Go/Python scripts, and `mbx` cross-target-dir sharing
- x86_64
