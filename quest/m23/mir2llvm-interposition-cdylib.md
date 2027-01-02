# [M] Add opt-in no-libc-malloc interposition cdylib mode in mir2llvm

## Goal

Add an explicit opt-in `no-libc-malloc` / custom-allocator `cdylib` mode plus C interposition and constructor glue (ELF `LD_PRELOAD` symbol interposition on Linux and Mach-O `__DATA,__interpose` + `__DATA,__mod_init_func` on macOS) in [`mir2llvm/src/library.rs`](/mir2llvm/src/library.rs) so Rattle `cdylib`s can interpose host libc symbols (such as `malloc`/`calloc`/`realloc`/`free`) without fatally recursing into host `malloc`, while keeping default FFI shared libraries on host `malloc`.

This is a strictly scoped opt-in exception to [`quest/m21/README.md:7`](/quest/m21/README.md)'s non-goal (*"replacing host `malloc` inside shared FFI libraries"*), applying exclusively when a library explicitly opts into interposition / `no-libc-malloc` mode.

Non-goals: replacing host `malloc` in default FFI `cdylib`s, implementing `include_bytes!` asset staging (`#941` Part 2, waiting on `kixel-ai/rattle#210`), or extending `snek-release` / `snek rs materialize` for `[[bin]]`/`[foreign]` publishing (`#941` Part 3, consolidated with `#945` behind `m20`'s freeze).

## Plan

Verified baseline on `main`:
- [`mir2llvm/src/library.rs:206-255`](/mir2llvm/src/library.rs#L206-L255) unconditionally compiles and links [`mir2llvm/src/runtime.c:12-62`](/mir2llvm/src/runtime.c#L12-L62), whose `mir2llvm_allocate` / `mir2llvm_allocate_zeroed` / deallocation paths call host libc `malloc`/`calloc`/`realloc`/`free`/`posix_memalign`.
- [`mir2llvm/src/library.rs:249-250`](/mir2llvm/src/library.rs#L249-L250) internalizes every symbol not in `self.exports`, and `check_names` enforces exact exported symbol sets without a mechanism for interposition descriptors (`__DATA,__interpose`), constructor sections (`__DATA,__mod_init_func` / `.init_array`), or custom non-libc backing allocators.

Implementation steps:

1. **Add opt-in `no-libc-malloc` / custom-allocator runtime mode in `mir2llvm::library`:**
   - Expose an explicit typed option on `mir2llvm::library` / `[c]` manifest configuration (defaulting strictly to the existing host-`malloc` `runtime.c` so ordinary FFI `cdylib`s never change).
   - When opted in, omit libc `malloc`/`calloc`/`realloc`/`free`/`posix_memalign` references from the runtime object (using either a declared custom allocator symbol set or direct `mmap`/bootstrap backing in a dedicated freestanding interposition runtime) and verify via `llvm-nm` undefined-symbol inspection that zero unintended references to `malloc`/`calloc`/`realloc`/`free` leak into the linked `cdylib` (fail-closed build gate!).
2. **Support explicit C interposition and constructor glue on Linux ELF and macOS Mach-O:**
   - Allow opt-in interposition `cdylib`s to preserve declared C interposition shims and constructor hooks:
     - **Linux ELF (`LD_PRELOAD`):** preserve `.init_array` constructors and exported interposed symbols with clean visibility and `dlsym(RTLD_NEXT, ...)` forwarding support without stripping constructor references during `whole::link` internalization.
     - **macOS Mach-O (`DYLD_INSERT_LIBRARIES`):** preserve `__DATA,__interpose` entries and `__DATA,__mod_init_func` constructors cleanly through `ld64.lld` / `llvm-lto2` without dead-stripping them.
   - Fail closed by name on unsupported targets (e.g., `wasm32`, or Windows until an explicit Windows hook contract exists).
3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** Rattle proves the crate's 64-bit MIR; `mir2llvm` custom-allocator/interposition linking and OS preload behavior are **tested only**.
   - **Tested only:**
     - Add an end-to-end `LD_PRELOAD` test on Linux (x86-64 and ARM64) and a `DYLD_INSERT_LIBRARIES` test on macOS (Apple Silicon) running a small C test binary with an opt-in Rattle interposition `cdylib` that intercepts `malloc`/`free` (including constructor init and re-entrancy safety) without recursing.
     - Add `llvm-nm` readback assertions confirming (a) opt-in `no-libc-malloc` `cdylib`s have zero undefined `malloc`/`free` imports and (b) default FFI `cdylib`s remain completely unchanged on host `malloc`.
     - Negative control: confirm a `no-libc-malloc` library that accidentally references host `malloc` fails the build closed.
     - Run `just fix` and `nix develop --command quest gate just ci`.

## Related

- [Support interposition cdylibs (LD_PRELOAD/DYLD), include_bytes! asset staging, and binary/foreign crates.io publishing](https://github.com/kixel-ai/snek/issues/941) - Part 1 of `#941` (other parts tracked separately)
- [m21 mir2llvm LLVM-first backend convergence](/quest/m21/README.md) - scoped opt-in exception to line 7's default shared-FFI host-`malloc` non-goal
- [Port mir2llvm tool, ThinLTO, and hosted build driver to native Rattle](/quest/m24/rattle-mir2llvm-driver.md) - native Rattle `mir2llvm` driver carries forward the opt-in interposition mode

## Hosts

- linux - verifies ELF `LD_PRELOAD` interposition, `llvm-nm` no-`malloc` readback, and `just ci`
- macos - verifies Mach-O `__DATA,__interpose` + `__DATA,__mod_init_func` with `DYLD_INSERT_LIBRARIES`
- x86_64
- aarch64
