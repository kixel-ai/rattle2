# [M] Support OS-hosted [c] / snek c libraries and non-Rust C/system-library linking

## Goal

Share [`hosted-llvm-foreign-linking.md`](/quest/m21/hosted-llvm-foreign-linking.md)'s `[foreign.hosted]` C-source, archive, link-argument, and `imports.axioms` contract with `[c]` / `snek c` (`mir2llvm::library`) libraries (eliminating the Cargo `staticlib` requirement for C/system libraries such as `-lvulkan` and `-ldl`), and split [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c) out of `main()` so opt-in OS-hosted `[c]` libraries (`std::thread`, `Instant`, `Mutex`/`Condvar`, `openat`, sockets — pulled directly by `moq-dev/demos`' `libgpu_bridge.a`) compile and link cleanly on `x86_64-linux` and `aarch64-linux` while preserving pure no-OS FFI libraries as the default.

Non-goals: expanding `snek-ffi` v2's seven-language async binding generation frozen in [`/quest/m18/README.md`](/quest/m18/README.md) behind `moq-dev/moq#15067` (this quest is strictly `mir2llvm::library` / `snek c` C-library linking and OS-hosted runtime splitting), enabling OS-hosted syscalls by default on pure FFI libraries (pure no-OS libraries stay the default with strict symbol allowlists), wiring missing `std::os::linux` syscalls like `listen`/`accept`/`shutdown`/`flock`/`fcntl` (wired independently in [`hosted-posix-fs-lock-entropy-and-exit.md`](/quest/m21/hosted-posix-fs-lock-entropy-and-exit.md) and [`hosted-sockets-events-timers-and-signals.md`](/quest/m21/hosted-sockets-events-timers-and-signals.md)), implementing C-ABI plugin descriptors or `extern "C"` callbacks (tracked in [`c-abi-plugin-exports-and-callbacks.md`](/quest/m21/c-abi-plugin-exports-and-callbacks.md)), replacing host `malloc` in default FFI libraries, or claiming Rattle MIR proofs cover `hosted.c` or linked C/system libraries.

## Plan

Verified baseline on `main`:
- [`mir2llvm/src/emit.rs#L267`](/mir2llvm/src/emit.rs#L267), [`#L348`](/mir2llvm/src/emit.rs#L348), and [`#L395`](/mir2llvm/src/emit.rs#L395) restrict hosted OS declarations (`mir2llvm_spawn`, `mir2llvm_sys_*`, `mir2llvm_map_pages`) to `Image::Executable`. Separately, [`mir2llvm/src/emit.rs#L324-L334`](/mir2llvm/src/emit.rs#L324-L334) (`check_whole`) explicitly refuses `DROPPED_AT_EXIT` (thread locals with destructors) in `Image::Library` because a foreign C/C++ thread would never run the drop — and [`mir2llvm/src/hosted.c#L730-L740`](/mir2llvm/src/hosted.c#L730-L740) currently arms `pthread_setspecific(exit_key, &exit_key)` only inside `run()` for threads spawned by `mir2llvm_spawn`.
- [`mir2llvm/src/library.rs#L84`](/mir2llvm/src/library.rs#L84), [`#L207-L220`](/mir2llvm/src/library.rs#L207-L220), and [`mir2llvm/src/library/drivers.rs#L93-L175`](/mir2llvm/src/library/drivers.rs#L93-L175) compile only `runtime.c` for libraries and hardcode `cargo` + `crate_types == ["staticlib"]` for `[c].drivers`, while [`mir2llvm/src/library.rs#L517-L567`](/mir2llvm/src/library.rs#L517-L567) (`check_calls`) refuses external system libraries (`-lvulkan`, `-ldl`) and non-allowlisted OS calls.
- [`mir2llvm/src/hosted.c#L892-L898`](/mir2llvm/src/hosted.c#L892-L898) couples the hosted OS runtime to executable `int main(int argc, char **argv, char **envp)`, initializing `exit_key` via `pthread_key_create`, registering `atexit(mir2llvm_destroy_locals)`, snapshotting `argv`/`envp` into `mir2llvm_inputs`, and checking `mir2llvm_features`.

Implementation steps once `Required` lands:

1. **Share `[foreign.hosted]` C/archive/link-arg/axiom schema with `[c]` / `snek c` (`mir2llvm::library`):**
   - Reuse the single source of truth from [`hosted-llvm-foreign-linking.md`](/quest/m21/hosted-llvm-foreign-linking.md) in [`snek/src/manifest.rs`](/snek/src/manifest.rs), [`mir2llvm/src/library.rs`](/mir2llvm/src/library.rs), and `snek c` so `[c]` libraries can declare non-Rust C sources, static archives, explicit link libraries/flags (e.g., `-lvulkan`, `-ldl`, `-lpthread`), and verified `imports.axioms` without requiring a Cargo `staticlib` crate in `[c].drivers`.
   - Keep `check_calls` ([`mir2llvm/src/library.rs#L517-L567`](/mir2llvm/src/library.rs#L517-L567)) fail-closed for pure libraries while allowing declared foreign C/system symbols only when explicitly declared and verified against `imports.axioms` (reporting `Claim::Conditional` naming exact axioms).

2. **Split [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c) out of `main()` and add opt-in OS-hosted `[c]` library mode:**
   - Separate executable startup (`main()`, `inputs(argc, argv, envp)`, executable `atexit`, startup CPU-feature `require()`) from the reusable OS-hosted runtime library unit (`mir2llvm_spawn`, `mir2llvm_map_pages`/`unmap_pages`/`remap_pages`, `mir2llvm_sys_*`, thread-local `exit_key`).
   - Make `exit_key` creation lazy and thread-safe via `pthread_once` in library mode, never define `main` in static/shared libraries, and establish an explicit fail-closed library contract for:
     - **Thread locals with destructors (`DROPPED_AT_EXIT`):** preserve [`mir2llvm/src/emit.rs#L324-L334`](/mir2llvm/src/emit.rs#L324-L334)'s `check_whole` refusal in OS-hosted library mode by default so a foreign C/C++ thread can never silently leak a drop-bearing thread local — OR, if a consumer needs drop-bearing thread locals in library mode, arm `pthread_setspecific(exit_key, &exit_key)` on every exported C entry (after `pthread_once`) and add an explicit test calling that export from a foreign C++ `std::thread` and asserting the destructor runs on thread exit. Never drop the `check_whole` guard without arming `exit_key` on foreign threads!
     - `std::env` / `mir2llvm_inputs`: refuse at translation time in OS-hosted libraries unless explicitly configured (a library embedded in a C++ host has no `argv`/`envp` snapshot).
     - TLS teardown & `dlclose` safety: enforce `-z nodelete` on shared OS-hosted libraries (matching [`mir2llvm/src/library.rs#L497-L500`](/mir2llvm/src/library.rs#L497-L500)) so threads cannot outlive `dlclose` and call unloaded destructors; document static-archive (`lib*.a`) teardown expectations clearly.
     - CPU feature checks: keep library CPU-feature gating explicit (never silently emitting unprobed instructions without matching host requirements).
   - Add an explicit opt-in flag/manifest setting (e.g., `[c] hosted = true`) that allows `mir2llvm/src/emit.rs` and `mir2llvm/src/library.rs` to lower hosted OS calls into static (`lib*.a`) and shared (`lib*.so`) libraries on `x86_64-linux` and `aarch64-linux`, refusing unsupported targets or unimplemented syscalls fail-closed by name while keeping pure no-OS libraries untouched by default.

3. **Enforce `llvm-nm` symbol hygiene and dual-artifact verification:**
   - Verify [`mir2llvm/src/library.rs#L572-L586`](/mir2llvm/src/library.rs#L572-L586) (`check_names`) and `llvm-nm` readback on both static (`lib*.a`, e.g., `libgpu_bridge.a`-style C++ embedding) and shared (`lib*.so`) OS-hosted libraries: zero `main` symbol, zero leaked internal `mir2llvm_*` / `hosted.c` globals outside the contracted symbol boundary, and zero accidental Rust runtime symbols.

4. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR, conditional):** library Rattle MIR proves conditionally on declared `imports.axioms` (`Claim::Conditional`).
   - **Tested only:**
     - Add unit & integration tests in `mir2llvm` and `snek c` building both a static archive (`lib*.a`) and shared library (`lib*.so`) with opt-in OS-hosted mode + non-Rust C source + system library link args (zero Cargo/`rustc`), linked and executed from a C/C++ host exercising `std::thread`, `Instant`, `Mutex`/`Condvar`, `openat`, and `socket`/`sendmsg`/`recvmsg` on `x86_64-linux` and `aarch64-linux`.
     - Add `llvm-nm` symbol-hygiene assertions (no `main`, no unintended exports, `-z nodelete` present on `.so`).
     - Add negative controls: pure `[c]` library calling `std::thread` or `openat` without opt-in is refused; OS-hosted library calling `std::env`, touching `DROPPED_AT_EXIT` (unless foreign-thread `exit_key` arming is implemented and verified on a foreign `std::thread`), or targeting an unsupported target/syscall is refused; missing `imports.axioms` or undeclared system symbol is refused.
     - Pass `just fix` and `nix develop --command quest gate just ci` on `x86_64-linux` and `aarch64-linux`.

## Required

- [Support declared [foreign] linking and conditional axioms in hosted mir2llvm builds](/quest/m21/hosted-llvm-foreign-linking.md) - establishes the `[foreign.hosted]` C-source, link-arg, and `imports.axioms` schema shared by hosted executables and `[c]` libraries

## Closes

- [Support OS-hosted [c] / snek ffi libraries (std::thread, UnixListener, flock) and non-Rust C/system-library linking](https://github.com/kixel-ai/snek/issues/929)

## Related

- [Wire pinned POSIX/Linux filesystem, locking, fcntl/dup, entropy, exit, accounting, and Landlock syscalls into mir2llvm hosted runtime](/quest/m21/hosted-posix-fs-lock-entropy-and-exit.md) - adds `flock` and `fcntl_*` to the shared hosted syscall table
- [Wire pinned sockets, sockopts, poll/epoll, timers, signals, and Darwin BSD socket translation into mir2llvm hosted runtime](/quest/m21/hosted-sockets-events-timers-and-signals.md) - adds `listen`/`accept`/`shutdown` (`UnixListener`) to the shared hosted syscall table
- [Lower C-ABI plugin descriptor exports and extern "C" callbacks in mir2llvm and snek c](/quest/m21/c-abi-plugin-exports-and-callbacks.md) - builds on this quest for host-registered C-ABI plugins (`#962`)

## Hosts

- linux
- x86_64 - verifies OS-hosted static/shared `[c]` libraries, `llvm-nm` hygiene, and C/C++ host linking on x86-64 Linux
- aarch64 - verifies OS-hosted static/shared `[c]` libraries, `llvm-nm` hygiene, and C/C++ host linking on ARM64 Linux
