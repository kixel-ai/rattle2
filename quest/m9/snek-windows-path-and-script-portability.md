# [S] Fix Windows path/shell assumptions and GNU-only script flags in snek and CI helpers

## Goal

Fix hardcoded POSIX `/` path splitting, `/dev/null` git hooks, `.cargo/bin` `PATH` stripping, and missing `.dll` filtering across `snek` and `ffi/library.sh` so `snek` subcommands work reliably on Windows hosts, and replace GNU-only `cp`/`sort`/`xargs`/`sed`/`nproc` flags in [`just/format.sh`](/just/format.sh) and [`quest.toml`](/quest.toml) so contributors running stock macOS/BSD userland outside Nix don't hit silent tool failures.

Non-goals: porting `snek test` (`snek/src/tester/`) to Windows (owned separately by [`snek-test-windows-host-support.md`](/quest/m9/snek-test-windows-host-support.md)), or porting Rattle's Linux-only `bwrap` proof sandbox (`snek/src/sandbox.rs`, already properly gated behind `can_prove()`).

## Plan

### Verified defects

1. **Hardcoded `/` path parsing in `snek` breaks on Windows `\` paths:**
   - [`snek/src/repo.rs`](/snek/src/repo.rs) (lines 195–196 `inside()`, 264–268 `read()`, 307–308 `brought()`, 438–448 `is_ours()`): `folder.strip_prefix(&self.root)` returns a `\`-separated path on Windows (e.g., `rattle\slab`), so `inside()` (`path.strip_prefix(&self.crates_dir)?.strip_prefix('/')`) returns `None`, breaking bundled crate discovery and crate status/records.
   - [`snek/src/testing/workspace.rs`](/snek/src/testing/workspace.rs) (lines 122–123, 342): `strip_prefix(&metadata.workspace_root).and_then(|it| it.strip_prefix('/')?.strip_suffix("/Cargo.toml"))` unconditionally fails on Windows `cargo metadata` paths.
   - [`snek/src/testing/cargo.rs`](/snek/src/testing/cargo.rs) (line 198) and [`snek/src/rs/inspect.rs`](/snek/src/rs/inspect.rs) (lines 265 `const RUST = "/out/mir.rs:"`, 332 `.split('/')`): fail to parse Cargo build-script output paths and depfiles on Windows.
2. **`without_snek` breaks `snek rs verify-package` on Windows:**
   - [`snek/src/rs/package.rs`](/snek/src/rs/package.rs) (lines 193–220): under `#[cfg(not(unix))]`, `without_snek()` drops the entire `PATH` directory containing `snek.exe` instead of hiding only `snek`. When `snek.exe` is installed in `%USERPROFILE%\.cargo\bin`, this strips `cargo.exe` and `rustc.exe` from `PATH`, breaking `snek rs verify-package`.
3. **Hardcoded POSIX `/dev/null` and `chmod`/`rm` in `snek/src/external.rs`:**
   - [`snek/src/external.rs`](/snek/src/external.rs) (line 151) passes `-c core.hooksPath=/dev/null` (unlike [`snek/src/http.rs`](/snek/src/http.rs), which uses `NUL` on Windows), and line 119 tells users to run `chmod -R u+w {folder} && rm -r {folder}`.
4. **Missing `.dll` filter in `ffi/library.sh`:**
   - [`ffi/library.sh`](/ffi/library.sh) (line 10) filters Cargo `cdylib` artifacts only for `.so`, `.dylib`, and `.wasm`, dropping `.dll` outputs on Windows.
5. **GNU-only shell flags breaking stock macOS/BSD userland:**
   - [`just/format.sh`](/just/format.sh) (line 30) and [`quest.toml`](/quest.toml) (line 100): use GNU-only `cp -P --parents -t "$copy"`, `sort -zu`, and `xargs -r` (also line 76).
   - [`quest.toml`](/quest.toml) (line 733): uses Linux-only `nproc` and GNU `xargs -r`.
   - [`quest.toml`](/quest.toml) (line 793): uses GNU `sed 's/\.rs$//;1i --lib'` (BSD `sed` requires a newline after `1i\`) and GNU `xargs -P 0` (BSD `xargs` rejects `0` as maxprocs).

### Implementation

- **Normalize repo-relative paths to forward slashes in `snek`:**
  - Add a shared helper (e.g., `repo::slash(path: &Path) -> Result<String>`) converting `Path::components()` into `/`-joined canonical relative strings, and use it in [`snek/src/repo.rs`](/snek/src/repo.rs) (`read`, `inside`, `record_path`, `find`), [`snek/src/testing/workspace.rs`](/snek/src/testing/workspace.rs), [`snek/src/testing/cargo.rs`](/snek/src/testing/cargo.rs), and [`snek/src/rs/inspect.rs`](/snek/src/rs/inspect.rs) (replacing `.split('/')` with `Path::components()` or normalized slashes and matching `out/mir.rs:` component-wise).
- **Fix `without_snek` on Windows ([`snek/src/rs/package.rs`](/snek/src/rs/package.rs)):**
  - Mirror the Unix symlink-shadowing approach on Windows: create a temp directory containing symlinks/hardlinks (or tiny `.cmd` shims) for the other executables in the directory that held `snek.exe` (excluding `snek.exe`), or shadow `snek.exe` with a failing stub earlier on `PATH` so `cargo.exe`/`rustc.exe` remain reachable.
- **Portable git hooks and `.dll` filter ([`snek/src/external.rs`](/snek/src/external.rs), [`ffi/library.sh`](/ffi/library.sh)):**
  - Point `core.hooksPath` to an empty directory (works identically on Linux, macOS, and Windows without `/dev/null` vs `NUL` quirks) and make the error message in `external.rs` (line 119) platform-appropriate.
  - Add `or endswith(".dll")` to [`ffi/library.sh`](/ffi/library.sh) (line 10).
- **Portable POSIX/macOS shell commands ([`just/format.sh`](/just/format.sh), [`quest.toml`](/quest.toml)):**
  - Replace `sort -zu | xargs -0 cp -P --parents -t "$copy"` in `just/format.sh` and `quest.toml` (line 100) with a tiny `python3` (or `tar -cf - --null -T - | tar -xf - -C "$copy"` / portable loop) copy helper that preserves relative paths without GNU `cp --parents -t` or `sort -zu`.
  - Replace `nproc` with `$(nproc 2>/dev/null || sysctl -n hw.ncpu 2>/dev/null || echo 4)`, avoid `xargs -r` (guard empty input explicitly or use `python3`/bash loop), replace `sed 's/\.rs$//;1i --lib'` with `{ printf '%s\n' --lib; for f in mir2wasmgc/tests/*.rs; do printf -- '--test=%s\n' "$(basename "$f" .rs)"; done; }`, and replace `xargs -P 0` with `-P "$(nproc 2>/dev/null || sysctl -n hw.ncpu 2>/dev/null || echo 4)"`.
- **Tests:**
  - Add unit tests in `snek` feeding Windows-style backslash paths (`rattle\slab`, `C:\repo\generated\foo\Cargo.toml`, `C:\repo\target\debug\build\foo-123\out\mir.rs:42`) into path-normalization, `workspace`, `cargo::lists_of`, and `rs::inspect` parsers so regressions are caught on Linux and macOS too.
  - Verify `just/format.sh` and `quest.toml` shell snippets pass `shellcheck` and run cleanly on macOS (`mini`) without GNU coreutils on `PATH`.
- **Proven vs tested:** Rattle proves 64-bit MIR; `snek` path handling, packaging, and shell helpers are **tested** only.

## Related

- [Enable snek test on Windows hosts for native and wasm32 targets](/quest/m9/snek-test-windows-host-support.md) - builds on these Windows path fixes to enable `snek test` on Windows

## Hosts

- linux - runs `snek` unit tests (including Windows-path parser fixtures), `shellcheck`, and `just ci`
- macos - `mini`, verifies BSD/macOS userland compatibility of `just/format.sh` and `quest.toml` commands
- windows - verifies native `snek` path resolution and `snek rs verify-package`
