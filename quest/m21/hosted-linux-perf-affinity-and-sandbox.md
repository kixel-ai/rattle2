# [S] Wire Linux perf, CPU affinity, namespace-sandbox, and extended Command syscalls into mir2llvm hosted runtime

## Goal

Wire the Linux performance-counter (`perf_event_open`), CPU affinity (`sched_setaffinity` — owned exclusively here, not duplicated in [`hosted-linux-net-offload-and-netlink.md`](/quest/m21/hosted-linux-net-offload-and-netlink.md)), user/mount/network namespace-sandbox (`unshare`, `clone`/sandbox helpers), and extended `Command` process-group/extra-fd syscalls from [`kixel-ai/rattle#242`](https://github.com/kixel-ai/rattle/issues/242) into [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs), [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c), and [`mir2llvm/src/hosted.h`](/mir2llvm/src/hosted.h) on `x86_64-linux` and `aarch64-linux`, refusing every Linux-only perf/affinity/sandbox syscall fail-closed at translation time on macOS and Windows (never silently no-oping security or measurement controls).

Non-goals: base `WindowsX64` hosted runtime (covered by [`/quest/m24/hosted-windows-x64-runtime.md`](/quest/m24/hosted-windows-x64-runtime.md)), portable Linux/Darwin `Command` (covered by [`/quest/m24/hosted-syscall-parity-and-portable-command.md`](/quest/m24/hosted-syscall-parity-and-portable-command.md)), macOS `pipe2` (already implemented at [`mir2llvm/src/hosted.c#L121-L133`](/mir2llvm/src/hosted.c#L121-L133)), already-pinned `flock`/`getrusage`/`landlock_*`/`memfd_create`/`getxattr`/`statfs`/`close_range_cloexec`/`prlimit64`/`dup2`/`dup3`/`fcntl_*`/`epoll_*`/`eventfd2`/`signalfd4` (wired immediately in [`hosted-posix-fs-lock-entropy-and-exit.md`](/quest/m21/hosted-posix-fs-lock-entropy-and-exit.md) and [`hosted-sockets-events-timers-and-signals.md`](/quest/m21/hosted-sockets-events-timers-and-signals.md)), or silently faking perf counters/sandboxing on unsupported kernels or non-Linux targets.

## Plan

Verified baseline on `main`:
- [`mir2llvm/src/hosted.rs#L272-L306`](/mir2llvm/src/hosted.rs#L272-L306) wires `sched_getaffinity` and `prctl_set_no_new_privs`, but has no `perf_event_open`, `sched_setaffinity`, namespace-sandbox, or extended `Command` process-group/extra-fd hooks.
- [`mir2llvm/src/hosted.rs#L378-L391`](/mir2llvm/src/hosted.rs#L378-L391) enforces translation-time refusal of Linux-only syscalls on `NativeTarget::MacArm64` (and does not refuse `pipe2`, which already works on Darwin at [`mir2llvm/src/hosted.c#L121-L133`](/mir2llvm/src/hosted.c#L121-L133)).
- Upstream [`kixel-ai/rattle#242`](https://github.com/kixel-ai/rattle/issues/242) tracks the Linux perf, affinity, namespace-sandbox, and extended `Command` MIR syscalls.

Implementation steps once `Waiting` clears (bumping `[rattle].commit` and per-arch `stdlib` bundles if not already past the merged commit):

1. **Register `kixel-ai/rattle#242` syscalls in [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs) and regenerate [`mir2llvm/src/hosted.h`](/mir2llvm/src/hosted.h):**
   - Add exact MIR syscall names and `Crossing` operand signatures exported by merged `kixel-ai/rattle#242` for perf counters, CPU affinity, Linux namespace sandboxing, and extended `Command` process-group / inherited extra-fd hooks.
   - Refuse every Linux-only perf, affinity, and namespace-sandbox syscall at translation time on `NativeTarget::MacArm64` and `NativeTarget::WindowsX64` (never silently no-op isolation or measurement calls).
   - Regenerate [`mir2llvm/src/hosted.h`](/mir2llvm/src/hosted.h) from `hosted::header()`.

2. **Implement Linux (`x86_64` + `aarch64`) shims in [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c):**
   - Pass raw Linux kernel return values and negative errnos (`-EACCES`, `-EPERM`, `-ENOSYS`, `-EINVAL`, `-EOPNOTSUPP`) straight through `result(syscall(...))` so callers like `swole` see exact `perf_event_paranoid` / user-namespace restrictions without silent emulation.
   - Verify `struct perf_event_attr` and namespace/fd-passing ABI layouts across `x86_64-linux` and `aarch64-linux` with `_Static_assert` checks in [`mir2llvm/tests/hosted/test.c`](/mir2llvm/tests/hosted/test.c).
   - Ensure extended `Command` extra-fd passing preserves `O_CLOEXEC` hygiene on every non-requested descriptor and keeps process-group ownership checks intact so a child handle cannot signal an unrelated PID or self.

3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** upstream `std::os::linux` contracts in `kixel-ai/rattle#242`. Keep MIR proofs strictly distinct from `mir2llvm` lowering and `hosted.c`.
   - **Tested only:**
     - Extend [`mir2llvm/tests/hosted/translate.rs`](/mir2llvm/tests/hosted/translate.rs) covering `LinuxX64` and `LinuxArm64` emission, operand-mismatch refusal, and translation-time `MacArm64`/`WindowsX64` refusal.
     - Extend [`mir2llvm/tests/hosted/test.c`](/mir2llvm/tests/hosted/test.c) (C17, C23, ASan/UBSan) covering `_Static_assert` struct layouts, `sched_setaffinity` round-trip (restoring original mask), `perf_event_open` (exercising live counting when permitted and explicitly verifying raw `-EACCES`/`-EPERM` passthrough when restricted), namespace-sandbox flags, and extended `Command` extra-fd + process-group teardown with zero leaked fds.
     - Run an end-to-end hosted Rattle fixture on `x86_64-linux` and `aarch64-linux`, update [`mir2llvm/tests/hosted/README.md`](/mir2llvm/tests/hosted/README.md), and pass `just fix` + `nix develop --command quest gate just ci`.

## Waiting

- kixel-ai/rattle: [`#242`](https://github.com/kixel-ai/rattle/issues/242) (Linux perf, CPU affinity, namespace-sandbox, and extended `Command` process-group/extra-fd syscalls) lands on `kixel-ai/rattle` `main`. Check `gh issue view 242 --repo kixel-ai/rattle --json state`.

## Related

- [mir2llvm hosted parity for swole: Windows x86-64, macOS IPC/child processes, and Linux perf/affinity/sandbox syscalls](https://github.com/kixel-ai/snek/issues/940) - kept in `Related` (not `Closes`) because `#940` also tracks `m24` Windows hosted executables (`AGENTS.md`) and portable Darwin `Command`
- [Wire Linux UDP offload/ECN/PKTINFO/cBPF, multicast_if, and NETLINK_ROUTE syscalls into mir2llvm hosted runtime](/quest/m21/hosted-linux-net-offload-and-netlink.md) - sibling Linux networking quest (defers `sched_setaffinity` exclusively to this quest)
- [Wire pinned POSIX/Linux filesystem, locking, fcntl/dup, entropy, exit, accounting, and Landlock syscalls into mir2llvm hosted runtime](/quest/m21/hosted-posix-fs-lock-entropy-and-exit.md) - already-pinned Linux filesystem/lock/Landlock/rusage slice of `#940`
- [Wire pinned sockets, sockopts, poll/epoll, timers, signals, and Darwin BSD socket translation into mir2llvm hosted runtime](/quest/m21/hosted-sockets-events-timers-and-signals.md) - already-pinned `MacArm64` socket and Linux `epoll`/`eventfd`/`signalfd` slice of `#940`
- [Expand mir2llvm hosted runtime syscall parity and portable Command on Linux and macOS](/quest/m24/hosted-syscall-parity-and-portable-command.md) - portable Linux/Darwin `Command` base
- [Add Windows x86-64 hosted runtime to mir2llvm](/quest/m24/hosted-windows-x64-runtime.md) - base `WindowsX64` runtime slice of `#940`

## Hosts

- linux
- macos - verifies fail-closed translation-time refusal of Linux perf/affinity/sandbox syscalls on `MacArm64`
- x86_64
- aarch64
