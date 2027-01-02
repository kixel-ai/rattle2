# [S] Wire upstream-modeled process-liveness, optional THP-disable, and macOS memory-telemetry hooks into mir2llvm hosted runtime

## Goal

Wire the upstream-modeled narrow process-liveness probe (`sig == 0` only, preserving Rattle's no-self-signal proof boundary), optional transparent-hugepage disable (`PR_SET_THP_DISABLE`), and typed macOS memory-telemetry runtime hooks (`proc_pid_rusage`, `hw.memsize`, `host_statistics64`) into [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs), [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c), and [`mir2llvm/src/hosted.h`](/mir2llvm/src/hosted.h) for native-Rattle AnTT — strictly honoring Rattle's typed stdlib contracts rather than faking `/proc` files in `hosted.c` or exposing unrestricted `kill(pid, sig)`.

Non-goals: already-pinned `exit_group` and `getpgrp` (wired immediately in [`hosted-posix-fs-lock-entropy-and-exit.md`](/quest/m21/hosted-posix-fs-lock-entropy-and-exit.md), using `_exit` on Darwin), Darwin executable-path hashing via `_NSGetExecutablePath` (already covered as portable `current_exe` in [`/quest/m24/hosted-syscall-parity-and-portable-command.md`](/quest/m24/hosted-syscall-parity-and-portable-command.md)), faking `/proc/self/status`, `/proc/meminfo`, or `/proc/self/exe` inside Darwin's `openat`/`read` shim (fragile string emulation violating `AGENTS.md`), or exposing arbitrary `kill(pid, sig)` (breaks Rattle's no-self-signal theorem).

## Plan

Verified baseline on `main` and upstream `kixel-ai/rattle`:
- [`mir2llvm/src/hosted.rs#L272-L306`](/mir2llvm/src/hosted.rs#L272-L306) wires `prctl_set_no_new_privs` only; `exit_group` and `getpgrp` are already proved in pinned `02de178b` and wired immediately in [`hosted-posix-fs-lock-entropy-and-exit.md`](/quest/m21/hosted-posix-fs-lock-entropy-and-exit.md).
- [`/quest/m24/hosted-syscall-parity-and-portable-command.md`](/quest/m24/hosted-syscall-parity-and-portable-command.md) already covers portable `current_exe` (`/proc/self/exe` on Linux, `_NSGetExecutablePath` on Darwin).
- Narrow process-liveness (`sig == 0`), optional `prctl(PR_SET_THP_DISABLE)`, and typed Darwin memory telemetry (`proc_pid_rusage(RUSAGE_INFO_V4)` / `sysctlbyname("hw.memsize")` / `host_statistics64(HOST_VM_INFO64)`) are tracked upstream in [`kixel-ai/rattle#272`](https://github.com/kixel-ai/rattle/issues/272).

Implementation steps once `Waiting` clears (bumping `[rattle].commit` and per-arch `stdlib` bundles if not already past the merged commit):

1. **Register upstream-modeled hooks in [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs) and regenerate [`mir2llvm/src/hosted.h`](/mir2llvm/src/hosted.h):**
   - Add exact MIR syscall/hook names and `Crossing` operand signatures matching the merged `kixel-ai/rattle` stdlib contracts for:
     - Narrow process-liveness check (`pid` probe with zero signal delivery — never arbitrary signal numbers).
     - Optional `prctl_set_thp_disable` (`PR_SET_THP_DISABLE` on Linux; explicit target refusal or documented contract behavior on macOS matching the upstream spec).
     - Typed process/host memory-telemetry hook(s) (backing RSS/footprint and physical/available memory queries cleanly without `/proc` string emulation on macOS).
   - Regenerate [`mir2llvm/src/hosted.h`](/mir2llvm/src/hosted.h) from `hosted::header()`.

2. **Implement Linux (`x86_64` + `aarch64`) and Darwin (`aarch64-darwin`) shims in [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c):**
   - **Process liveness:** call `kill(pid, 0)` (hardcoding signal `0` inside `hosted.c` so the C shim structurally cannot deliver any terminating signal, rejecting `pid <= 0` fail-closed with `-EINVAL` so callers cannot probe process groups or broadcast to all processes; `pid == 1` follows standard PID probing unless upstream specifies otherwise), returning `result(...)` (`0` alive, `-ESRCH` dead, `-EPERM` alive/unowned).
   - **THP disable (Linux):** call `result(syscall(SYS_prctl, PR_SET_THP_DISABLE, ...))` with raw kernel error passthrough; refuse fail-closed at translation time on `MacArm64` unless upstream explicitly defines a portable no-op contract.
   - **Darwin memory telemetry (`aarch64-darwin`):** query native Darwin APIs directly (`proc_pid_rusage(getpid(), RUSAGE_INFO_V4, ...)` for `ri_phys_footprint`/`ri_resident_size`, `sysctlbyname("hw.memsize", ...)` for total RAM, `host_statistics64(mach_host_self(), HOST_VM_INFO64, ...)` + `vm_page_size` for available/reclaimable memory), checking every return code fail-closed and populating the exact typed struct defined by `kixel-ai/rattle` (verified with `_Static_assert`).

3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** upstream `std` contracts in `kixel-ai/rattle`. Keep MIR proofs strictly distinct from `mir2llvm` lowering and `hosted.c`.
   - **Tested only:**
     - Extend [`mir2llvm/tests/hosted/translate.rs`](/mir2llvm/tests/hosted/translate.rs) covering `LinuxX64`, `LinuxArm64`, and `MacArm64` emission, operand checks, and target refusals.
     - Extend [`mir2llvm/tests/hosted/test.c`](/mir2llvm/tests/hosted/test.c) (C17, C23, ASan/UBSan) covering process-liveness on live self/child PID, exited child PID (`-ESRCH`), and negative control rejecting `pid <= 0` (`-EINVAL`); Linux `PR_SET_THP_DISABLE`; and Darwin memory telemetry returning non-zero plausible physical memory and process RSS/footprint (`phys_footprint <= hw.memsize`).
     - Run an end-to-end hosted Rattle fixture on `x86_64-linux`, `aarch64-linux`, and `aarch64-darwin`, update [`mir2llvm/tests/hosted/README.md`](/mir2llvm/tests/hosted/README.md), and pass `just fix` + `nix develop --command quest gate just ci`.

## Waiting

- kixel-ai/rattle: [`#272`](https://github.com/kixel-ai/rattle/issues/272) (narrow process-liveness `sig == 0`, optional `PR_SET_THP_DISABLE`, and typed Darwin memory telemetry `proc_pid_rusage`/`hw.memsize`/`host_statistics64`) lands on `kixel-ai/rattle` `main`. Check `gh issue view 272 --repo kixel-ai/rattle --json state`.

## Related

- [mir2llvm hosted runtime: add exit_group, process-watcher primitives, and macOS memory telemetry for native-Rattle AnTT](https://github.com/kixel-ai/snek/issues/944) - kept in `Related` (not `Closes`) because `#944` also depends on pinned `exit_group`/`getpgrp` and `m24` Darwin `current_exe` (`_NSGetExecutablePath`)
- [Wire pinned POSIX/Linux filesystem, locking, fcntl/dup, entropy, exit, accounting, and Landlock syscalls into mir2llvm hosted runtime](/quest/m21/hosted-posix-fs-lock-entropy-and-exit.md) - already-pinned `exit_group` (using `_exit` on Darwin) and `getpgrp` slice of `#944`
- [Expand mir2llvm hosted runtime syscall parity and portable Command on Linux and macOS](/quest/m24/hosted-syscall-parity-and-portable-command.md) - portable `current_exe` (`_NSGetExecutablePath`) slice of `#944`

## Hosts

- linux
- macos - verifies Darwin `proc_pid_rusage`/`hw.memsize`/`host_statistics64` memory telemetry and narrow `kill(pid, 0)` liveness probe on Apple Silicon
- x86_64
- aarch64
