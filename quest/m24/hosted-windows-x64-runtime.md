# [M] Add Windows x86-64 hosted runtime to mir2llvm

## Goal

Enable `NativeTarget::WindowsX64` in [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs) with a clean Win32 hosted runtime (`mir2llvm/src/hosted_win.c`) backing Rattle's portable `std::fs`, `std::env`, `std::path`, `std::thread`, `std::time`, `std::signal`, and `std::process::Command` hooks so self-hosted Rattle executables — including `snek.exe` — compile, link, and pass end-to-end tests natively on `x86_64-pc-windows-msvc`.

Non-goals: Windows ARM64 (`aarch64-windows`) release support (out of `snek`'s 4-target matrix), Windows native AnTT proving, or Linux-specific `io_uring`/Landlock/`SCM_RIGHTS` syscalls (refuse those fail-closed at translation time on `WindowsX64`).

## Plan

Verified baseline on `main`:
- [`mir2llvm/src/hosted.rs#L95-L103`](/mir2llvm/src/hosted.rs#L95-L103) currently accepts only `LinuxX64`, `LinuxArm64`, and `MacArm64`, returning `"no hosted runtime for windows-x64 (x86_64-pc-windows-msvc)"`.
- [`mir2llvm/src/windows.c`](/mir2llvm/src/windows.c) already handles `_fltused`, COFF `.tls` / `_tls_used`, and `__chkstk` for Windows shared/static libraries, and `mir2llvm/src/runtime.c` already handles Windows allocation/futex (`WakeByAddressAll`/`WaitOnAddress`).

Implementation steps once `Waiting` and `Required` clear:

1. **Accept `NativeTarget::WindowsX64` in [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs):**
   - Route `WindowsX64` to the portable hosted hooks while failing closed at translation time on Linux-only syscalls (`io_uring`, `prctl_set_no_new_privs`, `SCM_RIGHTS`, etc.), naming the refused syscall.
   - Generate and check prototypes via `hosted::header()` (`hosted.h`) so `hosted_win.c` cannot drift from LLVM declarations.
   - Support Windows PE/COFF linking (`lld-link` / `clang --target=x86_64-pc-windows-msvc`, `kernel32.lib`, `bcrypt.lib`, `ws2_32.lib` as needed) and `hosted::save_runtime` / `hosted::objects` for `WindowsX64`.
2. **Implement `mir2llvm/src/hosted_win.c`:**
   - **Process entry, args & env:** convert `GetCommandLineW` / `GetEnvironmentStringsW` to UTF-8 `mir2llvm_inputs` matching Rattle `std::env`, set `SetConsoleCtrlHandler` for portable Ctrl-C signals, and invoke `mir2llvm_destroy_locals` via `atexit`.
   - **Memory & threads:** `VirtualAlloc`/`VirtualFree` for `map_pages`/`unmap_pages`/`remap_pages`, `CreateThread` for `mir2llvm_spawn`, `GetSystemInfo` for `available_parallelism`, `BCryptGenRandom` for `getrandom`, `QueryPerformanceCounter`/`GetSystemTimePreciseAsFileTime` for clocks.
   - **Filesystem:** Win32 UTF-8 → UTF-16 (`CreateFileW`, `ReadFile`, `WriteFile`, `GetFileInformationByHandle`, `FindFirstFileW`/`FindNextFileW`, `MoveFileExW(MOVEFILE_REPLACE_EXISTING)`, `DeleteFileW`/`RemoveDirectoryW`, `CreateDirectoryW`, `CreateHardLinkW`, `LockFileEx`/`UnlockFileEx`, `SetFileAttributesW` for read-only freeze/thaw, `GetCurrentDirectoryW`/`SetCurrentDirectoryW`, `GetModuleFileNameW` for `current_exe`), translating Win32 errors to exact Linux errno values fail-closed.
   - **Child processes:** `CreateProcessW` with inherited/piped/`NUL` handles, `lpCurrentDirectory`, Win32 Job Objects (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`) for process-tree teardown on timeout/kill, `WaitForSingleObject` with timeout, `GetProcessTimes` for child CPU `rusage`, and `TerminateJobObject` for `kill_child`.
3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged.
   - **Tested only:**
     - Add `WindowsX64` IR translation and Linux-only-syscall refusal tests in [`mir2llvm/tests/hosted/translate.rs`](/mir2llvm/tests/hosted/translate.rs).
     - Compile and run the hosted C runtime test suite and end-to-end hosted Rattle fixture (`std::fs`, `std::env`, `std::path`, `std::thread`, `std::process::Command` with `current_dir`, pipes, timeout, job-object kill, `current_exe`, host identity `"windows"`/`"x86_64"`/`".exe"`) on a real `x86_64-windows` host (and cross-compile check in Linux CI).

## Required

- [Expand mir2llvm hosted runtime syscall parity and portable Command on Linux and macOS](/quest/m24/hosted-syscall-parity-and-portable-command.md) - establishes the exact portable hook ABI in `hosted.rs` and `hosted.h`

## Waiting

- kixel-ai/rattle: [`#236`](https://github.com/kixel-ai/rattle/issues/236) (cross-platform host identity, portable `std::path` Windows separators/prefixes, `current_exe`, Ctrl-C signals) and [`#237`](https://github.com/kixel-ai/rattle/issues/237) (portable opaque `Command` handle + `current_dir` + `wait_timeout` + `rusage`) land on `kixel-ai/rattle` `main`. Check `gh issue view 236 237 --repo kixel-ai/rattle --json state`.

## Related

- [Verify stage-1 == stage-2 self-hosting bootstrap and retire Rust snek](/quest/m24/self-host-bootstrap-and-retire-rust-snek.md) - uses `WindowsX64` hosted runtime to ship self-hosted `snek.exe`
- [Wire Darwin networking hooks into mir2llvm hosted runtime](/quest/m21/hosted-darwin-networking.md) - Darwin counterpart for `kixel-ai/rattle#252`; Windows Winsock2/IOCP/UDP GSO+GRO (`#961`) will follow in `m24` once `hosted_win.c` lands here
- [mir2llvm hosted parity for swole: Windows x86-64, macOS IPC/child processes, and Linux perf/affinity/sandbox syscalls](https://github.com/kixel-ai/snek/issues/940) - consumer of base `WindowsX64` hosted runtime
- [mir2llvm hosted runtime: add Windows target support and UDP offload/ECN/PKTINFO + SO_ATTACH_REUSEPORT_CBPF shims](https://github.com/kixel-ai/snek/issues/961) - consumer of base `WindowsX64` hosted runtime (Winsock2/IOCP/UDP GSO+GRO follows once `hosted_win.c` exists)

## Hosts

- linux - verifies `WindowsX64` IR translation and refusal tests in `just ci`
- windows - compiles, links, and runs `hosted_win.c` and end-to-end hosted Rattle binaries on `x86_64-windows`
- x86_64
