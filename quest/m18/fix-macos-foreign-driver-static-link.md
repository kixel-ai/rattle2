# [S] Fix Mach-O foreign-driver static archive symbol filtering on ARM64 macOS

## Goal

Fix Mach-O foreign-driver archive filtering in [`mir2llvm/src/library/drivers.rs`](/mir2llvm/src/library/drivers.rs) so `libcourier_c.a` links cleanly with zero unresolved Rust runtime/unwind symbols (`_rust_eh_personality` from `__eh_frame` / unwind info) and passes `snek-ffi/drivers/test.sh` and `just ci --only ffi-release-consume` on ARM64 macOS while keeping Linux `snek-ffi/drivers/test.sh` green.

Non-goals: validating Windows MSVC or Android NDK SDK links (tracked in [`/quest/m18/ffi-foreign-drivers.md`](/quest/m18/ffi-foreign-drivers.md)), adding dummy `_rust_eh_personality` stubs, passing `-undefined dynamic_lookup`, or forcing `panic = "abort"` (which would break foreign drivers relying on `catch_unwind`).

## Plan

Decided 2026-12-31 (orchestrator, `/quest-import` for [`#865`](https://github.com/kixel-ai/snek/issues/865)):
- ✅ Split the active ARM64 macOS `just ci --only ffi-release-consume` regression out of multi-OS [`/quest/m18/ffi-foreign-drivers.md`](/quest/m18/ffi-foreign-drivers.md) so it lands immediately without waiting on Windows MSVC / Android NDK hosts, and fix Mach-O symbol hiding in `combine()` (preferring Apple `ld -r -exported_symbols_list public` over `llvm-objcopy --keep-global-symbols=public` on Mach-O after inspecting `libcourier_driver.a`, `combined.o`, and `filtered.o`) rather than adding dummy `_rust_eh_personality` stubs, `-undefined dynamic_lookup`, or forcing `panic = "abort"` (rejected: leaving the active macOS CI break bundled inside multi-OS `ffi-foreign-drivers.md`; adding dummy personality stubs or `-undefined dynamic_lookup`; forcing `panic = "abort"` globally).

Verified baseline on `main`:
- On ARM64 macOS, `nix develop --command quest gate --timeout 2h -- just ci --only ffi-release-consume` (`quest.toml#L2185-L2191` runs `ffi/release/consume.sh` followed by `snek-ffi/drivers/test.sh`) fails linking the packed C consumer (`snek-ffi/drivers/test.sh#L36-L62`) against `libcourier_c.a`:
  `Undefined symbols for architecture arm64: "_rust_eh_personality", referenced from: Dwarf Exception Unwind Info (__eh_frame) in libcourier_c.a(filtered.o)`.
- [`mir2llvm/src/library/drivers.rs#L179-L258`](/mir2llvm/src/library/drivers.rs#L179-L258) builds `combined.o` on Apple targets via `xcrun --sdk ... ld -r whole.o <drivers.archives> -o combined.o` and then runs `llvm-objcopy --keep-global-symbols=public --remove-section=__LLVM,__bitcode --remove-section=__LLVM,__cmdline combined.o filtered.o` to hide non-exported symbols.
- In contrast, the dylib link in `link_sdk()` ([`mir2llvm/src/library/drivers.rs#L314-L334`](/mir2llvm/src/library/drivers.rs#L314-L334)) uses Apple `ld` with `-Wl,-exported_symbols_list,work/public` directly.
- [`mir2llvm/src/library.rs#L278-L296`](/mir2llvm/src/library.rs#L278-L296) and [`#L338-L346`](/mir2llvm/src/library.rs#L338-L346) check `names(&filtered, "--defined-only")` and pack `filtered.o` into `libcourier_c.a`, but do not verify `filtered.o`'s undefined symbols against unresolved Rust runtime/unwind symbols.
- [`rattle/courier/Cargo.toml`](/rattle/courier/Cargo.toml) builds `courier-driver` as a standard `staticlib` (default unwind profile).

Implementation steps:

1. **Diagnose exact Mach-O symbol & unwind state on ARM64 macOS:**
   - Capture the work directory for `courier_c` on ARM64 macOS and inspect `libcourier_driver.a`, `combined.o`, and `filtered.o` with `llvm-nm` (`--defined-only` / `--undefined-only` / symbol visibility), `otool -Iv`, and `llvm-objdump --macho --unwind-info`.
   - Confirm whether `llvm-objcopy --keep-global-symbols=public` localized `_rust_eh_personality` (or altered Mach-O relocations / `__eh_frame` / `__compact_unwind` references) in a way Apple `ld` rejects when linking `libcourier_c.a`.

2. **Fix Mach-O symbol hiding cleanly in `mir2llvm/src/library/drivers.rs`:**
   - Update `combine()` ([`mir2llvm/src/library/drivers.rs#L179-L258`](/mir2llvm/src/library/drivers.rs#L179-L258), which runs tools with `current_dir(work)` and saves `work.join("public")`) for Apple Mach-O targets to use Apple `ld -r -exported_symbols_list public` (preserving internal unwind/personality relocations cleanly, matching `link_sdk()`'s export-list mechanism) while still stripping `__LLVM,__bitcode` and `__LLVM,__cmdline` sections (required so `cgo` accepts the archive) and `--strip-debug` when `!options.has_debug` — verifying that `llvm-objcopy`'s section-strip pass does not re-break `__eh_frame` / `_rust_eh_personality`.
   - Keep `panic = "unwind"` supported so foreign Rust drivers using `catch_unwind` continue to work cleanly, and never emit dummy stubs or `-undefined dynamic_lookup`.

3. **Fail closed on unresolved Rust runtime/unwind symbols in `filtered.o`:**
   - Require the check in [`mir2llvm/src/library.rs#L278-L296`](/mir2llvm/src/library.rs#L278-L296) (so every packed target — including cross-built `mac-x64`, `ios-arm64`, and `ios-simulator-arm64` archives packed via `snek-ffi/drivers/test.sh <targets>` without linking a local client — is verified automatically) asserting that `filtered.o` has zero unresolved Rust runtime/unwind symbols (such as `rust_eh_personality` / `_rust_eh_personality` or `__rust_*`) and that only the declared public exports remain externally defined.
   - Ensure `snek-ffi/drivers/test.sh` exercises linking and calling the packed `libcourier_c.a` driver on ARM64 macOS (as it already does on Linux via `calls.c` + `calls.mjs`).

4. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged (`rattle/courier` MIR proof remains conditional on [`rattle/courier/imports.axioms`](/rattle/courier/imports.axioms)).
   - **Tested only:**
     - On ARM64 macOS: verify `llvm-nm --undefined-only` on `filtered.o` has zero unresolved Rust runtime/unwind symbols, run `snek-ffi/drivers/test.sh` and `just ci --only ffi-release-consume` cleanly (linking and executing the packed `libcourier_c.a` driver).
     - On Linux (`x86_64` or `aarch64`): run `snek-ffi/drivers/test.sh` and `cargo test -p mir2llvm` to verify zero ELF regressions.

## Closes

- [Fix ARM64 macOS link of libcourier_c.a in ffi-release-consume](https://github.com/kixel-ai/snek/issues/865)

## Related

- [Verify Courier SDK links on Apple, Windows and Android](/quest/m18/ffi-foreign-drivers.md) - remaining multi-OS Apple cross-SDK, Windows MSVC, and Android NDK link checks
- [The thread and channel fixture](/rattle/courier/README.md) - foreign-driver test fixture

## Hosts

- macos - ARM64 macOS with Xcode / Apple `ld` to reproduce, fix, and run `snek-ffi/drivers/test.sh` and `just ci --only ffi-release-consume`
- aarch64
- linux - regression check for ELF `snek-ffi/drivers/test.sh`
