# [M] Expand mir2llvm hosted runtime syscall parity and portable Command on Linux and macOS

## Goal

Extend [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs) and [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c) with the upstream-modeled portable `std::env` (`getcwd`, `chdir`, `current_exe`, host target identity), `utimensat`/`getpid`, `std::signal` (Ctrl-C), and portable `std::process::Command` (Linux + Darwin `posix_spawn`) runtime hooks required to run self-hosted `snek` (and cross-platform org CLIs/services) natively on `x86_64-linux`, `aarch64-linux`, and `aarch64-darwin` — superseding Linux-only draft PR [`#603`](https://github.com/kixel-ai/snek/pull/603).

Non-goals: already-pinned POSIX/Linux filesystem, locking, entropy, socket, and `poll`/`epoll` syscalls (extracted into immediately unblocked [`/quest/m21/hosted-posix-fs-lock-entropy-and-exit.md`](/quest/m21/hosted-posix-fs-lock-entropy-and-exit.md) and [`/quest/m21/hosted-sockets-events-timers-and-signals.md`](/quest/m21/hosted-sockets-events-timers-and-signals.md)), static musl Linux hosted linking (extracted into immediately unblocked [`/quest/m21/hosted-linux-static-musl.md`](/quest/m21/hosted-linux-static-musl.md)), re-implementing `pipe2` on macOS (already implemented at [`mir2llvm/src/hosted.c#L121-L133`](/mir2llvm/src/hosted.c#L121-L133)), Windows hosted runtime support (split into [`hosted-windows-x64-runtime.md`](/quest/m24/hosted-windows-x64-runtime.md)), Linux `io_uring` (tracked in [`/quest/m21/hosted-linux-io-uring.md`](/quest/m21/hosted-linux-io-uring.md)), or claiming Rattle MIR proofs cover `mir2llvm` lowering or `hosted.c`.

## Plan

Verified baseline on `main`:
- [`mir2llvm/src/hosted.rs#L272-L306`](/mir2llvm/src/hosted.rs#L272-L306) (`CALLS`) implements 33 raw Linux syscalls (`openat`, `read`, `write`, `statx`, `getdents64`, `renameat2`, `unlinkat`, `mkdir`, `pipe2` — which already works on `MacArm64` at [`mir2llvm/src/hosted.c#L121-L133`](/mir2llvm/src/hosted.c#L121-L133) — sockets, etc.). Already-pinned `flock`, `fchmod`/`chmod`/`fchmodat`, `readlink`/`readlinkat`, `linkat`, `symlink`/`symlinkat`, `getrandom`, `poll`, and sockets are unbundled into `m21` so they do not wait on `kixel-ai/rattle#36`/`#236`/`#237`; static musl linking is likewise unbundled into [`/quest/m21/hosted-linux-static-musl.md`](/quest/m21/hosted-linux-static-musl.md).
- Draft PR [`#603`](https://github.com/kixel-ai/snek/pull/603) implemented Linux-only `spawn_child`/`wait_child`/`kill_child`/`poll` and refused macOS because `kixel-ai/rattle#36` tied child handles to Linux `pidfd`.

Implementation steps once `Required` and `Waiting` clear:

1. **Bump `[rattle]` pin (if not already at or past the merged commits) and add host-identity, `current_exe`, and Ctrl-C signal hooks ([`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs), [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c), [`mir2llvm/src/hosted.h`](/mir2llvm/src/hosted.h)):**
   - Implement remaining portable `std::fs` / `std::env` / `std::os` hooks on Linux (`x86_64`, `aarch64`) and macOS (`aarch64-darwin`, translating Linux flags/errnos cleanly and rejecting unknown flags fail-closed): `getcwd`, `chdir`, `utimensat`, `getpid`, `current_exe` (`/proc/self/exe` on Linux, `_NSGetExecutablePath` on macOS — also satisfying [`#944`](https://github.com/kixel-ai/snek/issues/944)'s Darwin binary-cache identity), and the modeled host-target identity hook from [`kixel-ai/rattle#236`](https://github.com/kixel-ai/rattle/issues/236) (`x86_64-linux`, `aarch64-linux`, `aarch64-darwin`).
   - Implement portable termination/Ctrl-C signal subscription (`signalfd4` on Linux, self-pipe/`kqueue` `EVFILT_SIGNAL` on macOS) matching [`kixel-ai/rattle#236`](https://github.com/kixel-ai/rattle/issues/236).
2. **Implement portable `std::process::Command` runtime hooks on Linux and macOS (superseding [`#603`](https://github.com/kixel-ai/snek/pull/603)):**
   - Implement the opaque child-process hooks from `kixel-ai/rattle#36` + [`#237`](https://github.com/kixel-ai/rattle/issues/237): `spawn_child` (using `fork`/`exec` on Linux — matching [`rattle/snek_runner/process.c#L189-L202`](/rattle/snek_runner/process.c#L189-L202) — to apply `current_dir`, isolated process group `setpgid(0, 0)`, `RLIMIT_CORE=0`, `PR_SET_PDEATHSIG`, clean `SIGPIPE`/signal-mask reset, null stream, and exec-error pipe; and `posix_spawn` on Darwin with `POSIX_SPAWN_SETPGROUP`, `POSIX_SPAWN_CLOEXEC_DEFAULT`, `posix_spawn_file_actions_addchdir_np`, and signal reset — explicitly marking `PR_SET_PDEATHSIG` and per-child `RLIMIT_CORE=0` as Linux-only since `posix_spawn` cannot set them without mutating parent process limits), `wait_child` (blocking, non-blocking, timeout, and `rusage` CPU accounting via `wait4`/`waitid`), and `kill_child` / process-group teardown (verifying child ownership so a program can never signal itself or an unrelated PID).
   - Regenerate [`mir2llvm/src/hosted.h`](/mir2llvm/src/hosted.h) from `hosted::header()` so C prototypes stay mechanically synced.
3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** upstream `std` contracts in `kixel-ai/rattle` (conditional on hosted runtime axioms for `calls_with_children`).
   - **Tested only:**
     - Extend [`mir2llvm/tests/hosted/translate.rs`](/mir2llvm/tests/hosted/translate.rs) for every new hook across `LinuxX64`, `LinuxArm64`, and `MacArm64` (including operand-mismatch refusal).
     - Extend [`mir2llvm/tests/hosted/test.c`](/mir2llvm/tests/hosted/test.c) in C17, C23, and ASan/UBSan covering `getcwd`/`chdir`, `utimensat`, `getpid`, `current_exe` (including Darwin `_NSGetExecutablePath`), host identity, Ctrl-C signals, and `Command` (`current_dir`, piped stdout/stderr, `wait_timeout`, process-group kill, `rusage`, missing executable, no fd leaks, refusing self-signal).
     - Run an end-to-end hosted Rattle fixture exercising all new `std::env`, `std::signal`, and `std::process::Command` APIs on `x86_64-linux`, `aarch64-linux`, and `aarch64-darwin`, plus `just fix` and `nix develop --command quest gate just ci`.

## Required

- [Wire pinned POSIX/Linux filesystem, locking, fcntl/dup, entropy, exit, accounting, and Landlock syscalls into mir2llvm hosted runtime](/quest/m21/hosted-posix-fs-lock-entropy-and-exit.md) - already-pinned filesystem, `flock`, `chmod`, `symlink`/`readlink`, `linkat`, and `getrandom` syscalls extracted out of this quest
- [Wire pinned sockets, sockopts, poll/epoll, timers, signals, and Darwin BSD socket translation into mir2llvm hosted runtime](/quest/m21/hosted-sockets-events-timers-and-signals.md) - already-pinned `poll` and socket parity extracted out of this quest
- [Add explicit static musl Linux linking for hosted mir2llvm executables](/quest/m21/hosted-linux-static-musl.md) - static musl hosted linking extracted out of this quest

## Waiting

- kixel-ai/rattle: PR [`#36`](https://github.com/kixel-ai/rattle/pull/36) (`std::process::Command`), [`#236`](https://github.com/kixel-ai/rattle/issues/236) (cross-platform host identity, portable `current_exe`/`std::path`/`std::signal`), and [`#237`](https://github.com/kixel-ai/rattle/issues/237) (`Command` extensions: `current_dir`, opaque child handles, process-group teardown, `RLIMIT_CORE=0`, `wait_timeout`, `rusage`) land on `kixel-ai/rattle` `main`. Check `gh pr view 36 --repo kixel-ai/rattle --json state` and `gh issue view 236 237 --repo kixel-ai/rattle --json state`.

## Related

- [Run child processes in mir2llvm's hosted runtime](https://github.com/kixel-ai/snek/pull/603) - superseded Linux-only `Command` draft PR
- [Add Windows x86-64 hosted runtime to mir2llvm](/quest/m24/hosted-windows-x64-runtime.md) - sibling Windows hosted runtime implementing the same hooks
- [mir2llvm hosted parity for swole: Windows x86-64, macOS IPC/child processes, and Linux perf/affinity/sandbox syscalls](https://github.com/kixel-ai/snek/issues/940) - consumer of portable Linux/Darwin `Command` (closed by `/quest/m21/hosted-linux-perf-affinity-and-sandbox.md`)
- [mir2llvm hosted runtime: add exit_group, process-watcher primitives, and macOS memory telemetry for native-Rattle AnTT](https://github.com/kixel-ai/snek/issues/944) - consumer of Darwin `current_exe` (`_NSGetExecutablePath`) binary-cache identity
- [mir2llvm: support static Linux linking (musl / -static) for hosted executables](https://github.com/kixel-ai/snek/issues/971) - extracted into `/quest/m21/hosted-linux-static-musl.md`
- [`kixel-ai/rattle#236`](https://github.com/kixel-ai/rattle/issues/236) - upstream cross-platform `std::env`/`std::path`/`std::signal`
- [`kixel-ai/rattle#237`](https://github.com/kixel-ai/rattle/issues/237) - upstream `std::process::Command` extensions

## Hosts

- linux
- macos - verifies Darwin `hosted.c` shims (`_NSGetExecutablePath`, `kqueue` `EVFILT_SIGNAL`, `posix_spawn`) on Apple Silicon
- x86_64
- aarch64
