# [M] Unify snek signal teardown, fix cache races, hosted LLVM key, and macOS external freeze

## Goal

Close verified concurrency, signal-handling, crash-safety, hosted-LLVM, and portability bugs across [`snek/src`](/snek/src) and [`mir2llvm`](/mir2llvm):

1. **Unify `snek`'s two competing `signal_hook` process managers ([`snek/src/sandbox/process.rs`](/snek/src/sandbox/process.rs#L41-L61), [`snek/src/tester/process.rs`](/snek/src/tester/process.rs#L45-L143)):**
   - When `snek test` runs `interp` followed by Rust targets (`main.rs:2396-2412`), `sandbox::process::watch()` and `tester::Processes::new()` register two competing `signal_hook` threads; if `sandbox::process::watch()` calls `std::process::exit` first, `Processes::stop()` and `scratch::remove()` never run, leaking child process groups and `.tmp/ci`.
   - In `tester::Processes::stop()`, sending `ends_with` once and waiting forever for `running.groups.is_empty()` while `run_until()` blocks in `output.read_to_end()` deadlocks permanently on `SIGINT`/`SIGTERM` whenever any child ignores `SIGTERM` or holds stdout/stderr pipes open in a grandchild.
   - Replace both with one unified signal/process-group manager that tears down all active process groups (escalating to `SIGKILL` after a short grace period and closing/draining pipes without deadlocking) before exiting.
2. **Fix `drive::run` `HeavySlots` cancellation and `EINTR` ([`snek/src/drive.rs`](/snek/src/drive.rs#L117-L201,L437), [`snek/src/heavy.rs`](/snek/src/heavy.rs#L187-L200)):**
   - Add a `Drop` cancellation guard on `HeavySlots` in `drive::run` (matching [`runner.rs`](/snek/src/runner.rs#L703-L720)) so early errors like `library.confirm()?` wake blocked threads instead of hanging `thread::scope` and writing post-error receipts; retry `libc::flock` on `EINTR` in `heavy::try_lock`.
3. **Fix hosted LLVM build races, cache key, duplicate `!llvm.module.flags`, and Darwin `hosted.c` bugs ([`snek/src/hosted_llvm.rs`](/snek/src/hosted_llvm.rs#L321-L348,L437-L446), [`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs#L365-L368), [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c#L100-L101,L212-L248)):**
   - Replace `.program.<pid>.tmp` with a unique `NamedTempFile` in `hosted_llvm::Builder::build_with` (fixing same-PID multi-thread `ENOENT` collisions), pin/touch hosted cache entries against `store/collect/extras.rs:94-103` eviction, and hash actual `clang`/`opt`/`llc`/`ld.lld` version output (or `tools_bundle` digest) rather than only the constant `LLVM_MAJOR` (`23`).
   - Merge `!llvm.module.flags` in `mir2llvm/src/emit.rs:365-368` when `Image::Executable` has `has_debug: true` (currently emits duplicate `!llvm.module.flags` definitions, invalid LLVM IR).
   - Handle `SEEK_CUR` on open `DIR *` streams in Darwin `mir2llvm_sys_lseek` (`hosted.c:231-248`) and reject `fd > INT_MAX` across fd-taking syscalls in `hosted.c`.
4. **Fix concurrent filesystem/cache races, macOS `external.rs` freeze order, and HTTP/zstd bounds:**
   - [`snek/src/runner/setup.rs`](/snek/src/runner/setup.rs#L84-L125,L212-L235): take the runner directory lock in `find()` (and clean up `.install.*` on error) so concurrent `snek` runs never observe the gap between `rename(dir, old)` and `rename(installed, dir)`.
   - [`snek/src/external.rs`](/snek/src/external.rs#L175-L199) & [`snek/src/store/collect/extras.rs`](/snek/src/store/collect/extras.rs): freeze children before `fs::rename(&new, folder)` and freeze root only *after* rename (fixing macOS `EACCES` renaming `0o555` directories), and add `~/.cache/snek/git/` pruning to `store/collect`.
   - [`snek/src/rs/cache.rs`](/snek/src/rs/cache.rs#L64-L120), [`snek/src/rs.rs`](/snek/src/rs.rs#L254-L263), [`snek/src/tester/scratch.rs`](/snek/src/tester/scratch.rs#L28-L36), [`snek/src/tester/passes.rs`](/snek/src/tester/passes.rs#L229-L255), [`snek/src/toolchain.rs`](/snek/src/toolchain.rs#L94-L121,L306-L319): protect `rs/cache` tempdirs from `collect`, lock `write_output`/`toolchain::fetch`/`Passes`, ignore `NotFound` in `Scratch::new`, thaw `work.*` on mid-freeze errors, and ensure `sandbox.rs:113` hashes `/proc/self/exe` on Linux matching `runner.rs:324`.
   - [`snek/src/http.rs`](/snek/src/http.rs#L34-L61,L125-L158) & [`snek/src/mir.rs`](/snek/src/mir.rs#L239-L246,L277-L285): add bounded `curl` timeouts/redirects/filesize caps, capture upload stderr on error, validate S3 `key`, and bound zstd decompression size in `mir::verify`/`mir::unpack` before SHA-256 verification.
   - Fix minor defaults/checks: `ToolsBundle::ready` (`tools_bundle.rs:51-55`) checking newly requested tools, `Plan::default` (`plan.rs:442-460`) initializing `hosted_allocator = "system"` and `hosted_cgus = 1`, `oracle::write_whole` creating parent dir, and locking `ffi/pack.rs:230-232`.

Non-goals: restructuring `snek/src/main.rs` or extracting `snek-ffi-publish` (separate consolidation quest [`/quest/m20/consolidate-snek-plumbing-and-extract-ffi-publish.md`](/quest/m20/consolidate-snek-plumbing-and-extract-ffi-publish.md)), or `snek_runner` `process.c` changes (separate `m12` quest).

## Plan

Decided 2026-12-31 (orchestrator, `/quest-plan` read-only bug hunt):
- ✅ Unify `sandbox/process.rs` and `tester/process.rs` under one signal/process-group manager with bounded `SIGKILL` escalation, and fix the `drive.rs`, `hosted_llvm.rs`, `emit.rs`, `hosted.c`, `external.rs`, `runner/setup.rs`, `rs/cache.rs`, `toolchain.rs`, and `http.rs`/`mir.rs` concurrency and integrity bugs in one focused pass (rejected: patching the two `signal_hook` threads separately while leaving the race architecture intact).

1. **Unified signal & process-group teardown + `HeavySlots` guard:**
   - Merge signal registration for `sandbox` and `tester` into a single process-group registry; on `SIGINT`/`SIGTERM`/`SIGHUP`, send the requested signal to all live groups, wait briefly (e.g. 2 s) for clean exit, escalate remaining groups to `SIGKILL`, clean up scratch dirs, and exit with `128 + sig`. Ensure `run_until` does not block teardown when grandchildren keep stdout/stderr open.
   - Add a `Drop` guard cancelling `HeavySlots` in `drive::run` and retry `flock` on `EINTR` in `heavy.rs`.
   - Add unit/integration tests for signal-ignoring child teardown and early-error `HeavySlots` cancellation.

2. **Hosted LLVM fixes (`hosted_llvm.rs`, `mir2llvm/src/emit.rs`, `mir2llvm/src/hosted.c`):**
   - Use `NamedTempFile::new_in(&folder)` in `build_with`, touch/pin cache entries on hit, and include probed tool version strings / `tools_bundle` digest in the cache key.
   - Combine `hosted::EXECUTABLE` and `Debug::text` flags into a single `!llvm.module.flags` node in `mir2llvm/src/emit.rs` and add a hosted debug translation test (`has_debug: true`) in `mir2llvm/tests/hosted/`.
   - Handle `SEEK_CUR` on open `DIR *` in Darwin `hosted.c` and reject `fd > INT_MAX` across fd syscalls.

3. **Cache locking, macOS `external.rs`, and `http.rs`/`mir.rs` bounds:**
   - Lock `runner/setup.rs::find` against `install`, freeze `external.rs` root after `fs::rename` and add `git/` eviction in `store/collect/extras.rs`, protect tempdirs in `rs/cache.rs`, lock `rs::write_output`/`toolchain::fetch`/`Passes`, thaw `work.*` on freeze error, and bound `http.rs` `curl` calls + `mir.rs` zstd decompression. Add unit tests for each race/failure mode.

## Related

- [`/quest/m20/consolidate-snek-plumbing-and-extract-ffi-publish.md`](/quest/m20/consolidate-snek-plumbing-and-extract-ffi-publish.md) - follow-on plumbing consolidation
- [`/quest/m12/harden-snek-runner-process-and-sealing.md`](/quest/m12/harden-snek-runner-process-and-sealing.md) - sibling `snek_runner` `process.c` fixes


## Hosts

- macos - required for the Darwin `hosted.c` and `external.rs` rename behavior.
