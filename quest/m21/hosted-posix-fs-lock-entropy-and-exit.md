# [M] Wire pinned POSIX/Linux filesystem, locking, fcntl/dup, entropy, exit, accounting, and Landlock syscalls into mir2llvm hosted runtime

## Goal

Wire the already-proved, already-pinned (`kixel-ai/rattle` commit `02de178b`) POSIX/Linux filesystem, locking, descriptor-control, entropy, resource-limit/accounting, exit, and Landlock/capability syscalls into [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs), [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c), and [`mir2llvm/src/hosted.h`](/mir2llvm/src/hosted.h) across `x86_64-linux`, `aarch64-linux`, and `aarch64-darwin` with an explicit fail-closed target matrix — unblocking downstream native-Rattle services (`moq-dev/metrics`, `kixel-ai/kixel`, `kixel-ai/swole`, native-Rattle AnTT) immediately without waiting on upstream `kixel-ai/rattle` PRs.

Non-goals: fabricating `fcntl_setfl` (not present in pinned `02de178b` or `kixel-ai/rattle` `main`; non-blocking sockets use `ioctl_fionbio` in [`hosted-sockets-events-timers-and-signals.md`](/quest/m21/hosted-sockets-events-timers-and-signals.md)), re-implementing `pipe2` on macOS (already implemented at [`mir2llvm/src/hosted.c#L121-L133`](/mir2llvm/src/hosted.c#L121-L133)), wiring sockets/epoll/timers/signals (covered in [`hosted-sockets-events-timers-and-signals.md`](/quest/m21/hosted-sockets-events-timers-and-signals.md)), adding portable `Command`/`current_exe`/host-identity hooks (remain in [`/quest/m24/hosted-syscall-parity-and-portable-command.md`](/quest/m24/hosted-syscall-parity-and-portable-command.md)), or silently no-oping Linux-only security/sandbox controls (`capset`, `landlock_*`) on macOS.

## Plan

Verified baseline on `main`:
- [`snek.toml#L17`](/snek.toml#L17) pins `kixel-ai/rattle` at `02de178b9799f273b1f11f84d6f565fd8d326263`, whose proved `std::os::linux` already exports all of these syscalls (zero upstream `kixel-ai/rattle` wait).
- [`mir2llvm/src/hosted.rs#L272-L306`](/mir2llvm/src/hosted.rs#L272-L306) (`CALLS`) currently wires only 33 raw syscalls (`mkdir`, `renameat2`, `openat`, `read`, `write`, `statx`, etc.) and omits `mkdirat`, `renameat`, `linkat`, `symlink`, `symlinkat`, `readlink`, `readlinkat`, `fchmod`, `fchmodat`, `chmod`, `mknodat`, `statfs`, `getxattr`, `memfd_create`, `flock`, `fcntl_*`, `dup2`, `dup3`, `close_range_cloexec`, `getrandom`, `prlimit64`, `getrusage`, `uname`, `adjtimex`, `exit_group`, `getpgrp`, `capset`, `landlock_create_ruleset`, `landlock_add_rule_path_beneath`, and `landlock_restrict_self`.
- [`mir2llvm/src/hosted.rs#L378-L391`](/mir2llvm/src/hosted.rs#L378-L391) refuses Linux-only syscalls at translation time on `NativeTarget::MacArm64` (and does not refuse `pipe2`, which is already implemented for Darwin at [`mir2llvm/src/hosted.c#L121-L133`](/mir2llvm/src/hosted.c#L121-L133)).
- [`mir2llvm/src/hosted.c#L892-L898`](/mir2llvm/src/hosted.c#L892-L898) registers `atexit(mir2llvm_destroy_locals)` in `main()`.

Implementation steps:

1. **Extend `CALLS` and target refusal in [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs) and regenerate [`mir2llvm/src/hosted.h`](/mir2llvm/src/hosted.h):**
   - Add exact MIR syscall names and `Crossing` operand signatures matching pinned `02de178b`'s `std::os::linux` definitions for:
     - **Filesystem & metadata:** `mkdirat`, `renameat`, `linkat`, `symlink`, `symlinkat`, `readlink`, `readlinkat`, `fchmod`, `fchmodat`, `chmod`, `mknodat`, `statfs`, `getxattr`, `memfd_create`.
     - **Locking & descriptor control:** `flock`, pinned `fcntl_*` operations (explicitly excluding `fcntl_setfl`, which does not exist in `02de178b`), `dup2`, `dup3`, `close_range_cloexec`.
     - **Entropy, limits, accounting, identity, clock, & process exit:** `getrandom`, `prlimit64`, `getrusage`, `uname`, `adjtimex`, `exit_group`, `getpgrp`.
     - **Linux confinement / capabilities:** `capset`, `landlock_create_ruleset`, `landlock_add_rule_path_beneath`, `landlock_restrict_self`.
   - Refuse Linux-only syscalls (`memfd_create`, `adjtimex`, `capset`, `landlock_create_ruleset`, `landlock_add_rule_path_beneath`, `landlock_restrict_self`, and any `statfs`/`getxattr`/`mknodat`/`close_range_cloexec` variants without a faithful Darwin ABI translation) at translation time on `NativeTarget::MacArm64`, naming the refused syscall. Never no-op `capset` or `landlock_*` on macOS.
   - Regenerate [`mir2llvm/src/hosted.h`](/mir2llvm/src/hosted.h) from `hosted::header()` so C prototypes stay mechanically synchronized.

2. **Implement Linux (`x86_64` + `aarch64`) and Darwin (`aarch64-darwin`) shims in [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c):**
   - **Linux (`x86_64` + `aarch64`):** pass raw Linux syscall return values and negative errnos through `result(syscall(SYS_..., ...))`, handling aarch64 syscall-number differences cleanly (e.g. `SYS_mkdirat`/`SYS_linkat`/`SYS_symlinkat`/`SYS_readlinkat`/`SYS_fchmodat`/`SYS_dup3` where legacy `SYS_chmod`/`SYS_symlink`/`SYS_readlink`/`SYS_dup2` do not exist on `aarch64-linux`, and `getpgid(0)` / `SYS_getpgid` for `getpgrp` since `SYS_getpgrp` does not exist on `aarch64-linux`). Add `_Static_assert` ABI checks in [`mir2llvm/tests/hosted/test.c`](/mir2llvm/tests/hosted/test.c) for `rlimit64`, `rusage`, `utsname`, `timex`, `statfs`, and Landlock structs across both Linux architectures.
   - **Darwin (`aarch64-darwin`):** translate Linux flags, `AT_FDCWD` (`-100`), constants, and errnos fail-closed (rejecting unknown flag bits with `-EINVAL` before side effects):
     - `getrandom`: loop Darwin `getentropy()` in `<= 256`-byte chunks so buffers larger than 256 bytes succeed without silent truncation, and fail closed (`-EINVAL`) on unknown `GRND_*` flags.
     - `exit_group`: call `_exit(status)` (never `exit()`), so `atexit(mir2llvm_destroy_locals)` at [`mir2llvm/src/hosted.c#L896`](/mir2llvm/src/hosted.c#L896) cannot run on torn state after OOM or abnormal exit.
     - `prlimit64`: translate Linux `RLIMIT_*` resource numbers to Darwin `RLIMIT_*`, reject unknown resources or `pid != 0 && pid != getpid()` fail-closed (`-EINVAL`/`-EPERM`), and bridge via `getrlimit`/`setrlimit`.
     - `getrusage` / `uname`: translate Darwin struct fields (`struct rusage`, `struct utsname`) into the exact Linux layout expected by pinned `std::os::linux` — specifically converting Darwin `ru_maxrss` from bytes to Linux KiB (`ru_maxrss / 1024`) — and reject unsupported `who` flags fail-closed.
     - `flock`, `fcntl_*`, `dup2`/`dup3`, `mkdirat`, `renameat`, `linkat`, `symlink*`, `readlink*`, `fchmod*`/`chmod`, `getpgrp`: translate Linux `LOCK_*`/`O_CLOEXEC`/`AT_*` flags cleanly, failing closed on unsupported bits.

3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** upstream `std::os::linux` syscall contracts in pinned `kixel-ai/rattle` (`02de178b`). Keep MIR proofs strictly distinct from `mir2llvm` lowering and `hosted.c`.
   - **Tested only:**
     - Extend [`mir2llvm/tests/hosted/translate.rs`](/mir2llvm/tests/hosted/translate.rs) covering every added syscall on `LinuxX64`, `LinuxArm64`, and `MacArm64`, operand-mismatch refusal, and translation-time `MacArm64` refusal of `capset`/`landlock_*`/`memfd_create`/`adjtimex`.
     - Extend [`mir2llvm/tests/hosted/test.c`](/mir2llvm/tests/hosted/test.c) (C17, C23, and ASan/UBSan) covering `mkdirat`/`renameat`/`linkat`/`symlink*`/`readlink*`/`chmod*`, `flock` contention/nonblock, `fcntl_*`/`dup2`/`dup3`/`close_range_cloexec`, `getrandom` (`0`, `32`, and `> 256` bytes + unknown-flag negative control), `prlimit64` (including non-self PID refusal on Darwin), `getrusage` (including a plausibility check against a known allocation confirming Darwin `ru_maxrss` is reported in KiB, not raw bytes), `uname`, `getpgrp`, `exit_group` (verifying immediate exit without running `atexit` on Darwin), and Linux `memfd_create`/`statfs`/`getxattr`/`adjtimex`/`capset`/`landlock_*` (with `_Static_assert` struct-layout checks).
     - Add an end-to-end hosted Rattle fixture exercising the new filesystem/lock/entropy/exit syscalls on `x86_64-linux`, `aarch64-linux`, and `aarch64-darwin`, update [`mir2llvm/tests/hosted/README.md`](/mir2llvm/tests/hosted/README.md), and pass `just fix` + `nix develop --command quest gate just ci`.

## Related

- [mir2llvm: wire remaining proved Rattle std::os::linux syscalls (Unix/TCP sockets, flock, fcntl, poll/epoll, timerfd/eventfd, signalfd) into hosted.rs/hosted.c](https://github.com/kixel-ai/snek/issues/930) - shares `flock`, `fcntl_*`, `dup2`/`dup3`; closed by `hosted-sockets-events-timers-and-signals.md`
- [Add hosted mir2llvm/src/hosted.c syscall shims for storage, locking, entropy, epoll, and Landlock on ARM64 Linux and macOS](https://github.com/kixel-ai/snek/issues/938) - shares `mkdirat`, `renameat`, `linkat`, `flock`, `getrandom`, `prlimit64`, `capset`, `landlock_*`; closed by `hosted-sockets-events-timers-and-signals.md`
- [mir2llvm hosted parity for swole: Windows x86-64, macOS IPC/child processes, and Linux perf/affinity/sandbox syscalls](https://github.com/kixel-ai/snek/issues/940) - shares pinned `flock`, `getrusage`, `landlock_*`, `memfd_create`, `getxattr`, `close_range_cloexec`, `prlimit64`, `dup2`/`dup3`, `fcntl_*`, `statfs`
- [mir2llvm hosted runtime: add exit_group, process-watcher primitives, and macOS memory telemetry for native-Rattle AnTT](https://github.com/kixel-ai/snek/issues/944) - shares pinned `exit_group` and `getpgrp`
- [mir2llvm hosted.rs/hosted.c: wire proved symlink/readlink, UDP sendto/recvfrom, and Linux NETLINK_ROUTE syscalls](https://github.com/kixel-ai/snek/issues/951) - shares pinned `symlink`, `symlinkat`, `readlink`, `readlinkat`
- [Expand mir2llvm hosted Linux/macOS syscall parity (accept/listen/connect, epoll/kqueue, timerfd/eventfd/signalfd/inotify, flock, adjtimex, sockopts, getrusage)](https://github.com/kixel-ai/snek/issues/955) - umbrella sharing pinned filesystem/lock/clock/accounting/Landlock syscalls
- [Wire pinned sockets, sockopts, poll/epoll, timers, signals, and Darwin BSD socket translation into mir2llvm hosted runtime](/quest/m21/hosted-sockets-events-timers-and-signals.md) - sibling ready `m21` Slice A quest
- [Expand mir2llvm hosted runtime syscall parity and portable Command on Linux and macOS](/quest/m24/hosted-syscall-parity-and-portable-command.md) - depends on this quest for pinned filesystem/lock/entropy syscalls

## Hosts

- linux
- macos - verifies Darwin `getentropy` loop, `_exit`, `prlimit64`, `flock`, `fcntl`/`dup`, and fail-closed `capset`/`landlock_*` refusal on Apple Silicon
- x86_64
- aarch64
