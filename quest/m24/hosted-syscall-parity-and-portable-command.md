# [M] Expand mir2llvm hosted runtime syscall parity and portable Command on Linux and macOS

## Goal

Extend [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs) and [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c) with the complete `std::fs`, `std::env`, `std::signal`, and portable `std::process::Command` runtime hooks required to run self-hosted `snek` (and cross-platform org CLIs/services) natively on `x86_64-linux`, `aarch64-linux`, and `aarch64-darwin` — closing the gap from today's 33 compiler-only syscalls and superseding Linux-only draft PR [`#603`](https://github.com/kixel-ai/snek/pull/603).

Non-goals: Windows hosted runtime support (split into [`hosted-windows-x64-runtime.md`](/quest/m24/hosted-windows-x64-runtime.md)), Linux `io_uring` (tracked in [`/quest/m21/hosted-linux-io-uring.md`](/quest/m21/hosted-linux-io-uring.md)), or claiming Rattle MIR proofs cover `mir2llvm` lowering or `hosted.c`.

## Plan

Verified baseline on `main`:
- [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs#L220-L254) (`CALLS`) implements 33 raw Linux syscalls (`openat`, `read`, `write`, `statx`, `getdents64`, `renameat2`, `unlinkat`, `mkdir`, `pipe2`, sockets, etc.), omitting `flock`, `fchmod`/`chmod`/`fchmodat`, `getcwd`, `chdir`, `readlink`/`readlinkat`, `linkat`, `symlink`/`symlinkat`, `utimensat`, `getpid`, `getrandom`, `poll`, `current_exe`, host target identity, signal subscription, and child process management.
- Draft PR [`#603`](https://github.com/kixel-ai/snek/pull/603) implemented Linux-only `spawn_child`/`wait_child`/`kill_child`/`poll` and refused macOS because `kixel-ai/rattle#36` tied child handles to Linux `pidfd`.

Implementation steps once `Waiting` clears:

1. **Bump `[rattle]` pin (if not already at or past the merged commits) and add host-identity & filesystem/signal hooks ([`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs), [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c), [`mir2llvm/src/hosted.h`](/mir2llvm/src/hosted.h)):**
   - Implement every `std::fs` / `std::env` / `std::os` syscall needed by `snek` on both Linux (`x86_64`, `aarch64`) and macOS (`aarch64-darwin`, translating Linux flags/errnos cleanly and rejecting unknown flags fail-closed): `flock`, `fchmod`/`chmod`/`fchmodat`, `getcwd`, `chdir`, `readlink`/`readlinkat`, `linkat`, `symlink`/`symlinkat`, `utimensat`, `getpid`, `getrandom` (`getrandom` / `arc4random_buf`), `poll`, `pipe2` (emulated safely on macOS with `pipe` + `O_CLOEXEC`/`O_NONBLOCK` under lock or `fcntl`), `current_exe` (`/proc/self/exe` on Linux, `_NSGetExecutablePath` on macOS), and the modeled host-target identity hook from [`kixel-ai/rattle#236`](https://github.com/kixel-ai/rattle/issues/236) (`x86_64-linux`, `aarch64-linux`, `aarch64-darwin`).
   - Implement portable termination/Ctrl-C signal subscription (`signalfd4` on Linux, self-pipe/`kqueue` `EVFILT_SIGNAL` on macOS) matching [`kixel-ai/rattle#236`](https://github.com/kixel-ai/rattle/issues/236).
2. **Implement portable `std::process::Command` runtime hooks on Linux and macOS (superseding [`#603`](https://github.com/kixel-ai/snek/pull/603)) and static musl Linux hosted linking:**
   - Implement the opaque child-process hooks from `kixel-ai/rattle#36` + [`#237`](https://github.com/kixel-ai/rattle/issues/237): `spawn_child` (with `current_dir`, isolated process group, `RLIMIT_CORE=0`, `PR_SET_PDEATHSIG` on Linux, clean `SIGPIPE`/signal-mask reset, null stream, and exec-error pipe), `wait_child` (blocking, non-blocking, timeout, and `rusage` CPU accounting via `wait4`/`waitid`), and `kill_child` / process-group teardown (verifying child ownership so a program can never signal itself or an unrelated PID).
   - Add static musl hosted linking support (`x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`, `-static`) to [`mir2llvm/src/target.rs`](/mir2llvm/src/target.rs), [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs), and [`snek/src/hosted_llvm.rs`](/snek/src/hosted_llvm.rs) so released Linux binaries (including self-hosted `snek`) remain fully static with no glibc dependency (preserving Alpine and older-distro portability promised by [`docs/proving.md`](/docs/proving.md)).
   - Regenerate [`mir2llvm/src/hosted.h`](/mir2llvm/src/hosted.h) from `hosted::header()` so C prototypes stay mechanically synced.
3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** upstream `std` contracts in `kixel-ai/rattle` (conditional on hosted runtime axioms for `calls_with_children`).
   - **Tested only:**
     - Extend [`mir2llvm/tests/hosted/translate.rs`](/mir2llvm/tests/hosted/translate.rs) for every new hook across `LinuxX64`, `LinuxArm64`, and `MacArm64` (including operand-mismatch refusal).
     - Extend [`mir2llvm/tests/hosted/test.c`](/mir2llvm/tests/hosted/test.c) in C17, C23, and ASan/UBSan covering `flock`, `chmod`, `symlink`/`readlink`/`hard_link`, `getcwd`/`chdir`, `current_exe`, host identity, Ctrl-C signals, `Command` (`current_dir`, piped stdout/stderr, `wait_timeout`, process-group kill, `rusage`, missing executable, no fd leaks, refusing self-signal).
     - Run an end-to-end hosted Rattle fixture exercising all new `std::fs`, `std::env`, `std::signal`, and `std::process::Command` APIs on `x86_64-linux`, `aarch64-linux`, and `aarch64-darwin`, plus `just fix` and `nix develop --command quest gate just ci`.

## Waiting

- kixel-ai/rattle: PR [`#36`](https://github.com/kixel-ai/rattle/pull/36) (`std::process::Command`), [`#236`](https://github.com/kixel-ai/rattle/issues/236) (cross-platform host identity, portable `current_exe`/`std::path`/`std::signal`), and [`#237`](https://github.com/kixel-ai/rattle/issues/237) (`Command` extensions: `current_dir`, opaque child handles, process-group teardown, `RLIMIT_CORE=0`, `wait_timeout`, `rusage`) land on `kixel-ai/rattle` `main`. Check `gh pr view 36 --repo kixel-ai/rattle --json state` and `gh issue view 236 237 --repo kixel-ai/rattle --json state`.

## Related

- [Run child processes in mir2llvm's hosted runtime](https://github.com/kixel-ai/snek/pull/603) - superseded Linux-only `Command` draft PR
- [Add Windows x86-64 hosted runtime to mir2llvm](/quest/m24/hosted-windows-x64-runtime.md) - sibling Windows hosted runtime implementing the same hooks
- [`kixel-ai/rattle#236`](https://github.com/kixel-ai/rattle/issues/236) - upstream cross-platform `std::env`/`std::path`/`std::signal`
- [`kixel-ai/rattle#237`](https://github.com/kixel-ai/rattle/issues/237) - upstream `std::process::Command` extensions

## Hosts

- linux
- macos - verifies Darwin `hosted.c` shims (`_NSGetExecutablePath`, `kqueue`, `posix_spawn`, `flock`, `chmod`, `symlink`) on Apple Silicon
- x86_64
- aarch64
