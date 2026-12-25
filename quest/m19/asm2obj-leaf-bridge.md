# [L] Build asm2obj verified-leaf extractor and CPUID bridge for mir2rs and mir2llvm

## Goal

Enable any `rattle2` crate shipped through `mir2rs` or `mir2llvm` to execute Rattle-proved AVX-512 `asm fn` machine code on SysV-native x86-64 targets (`linux-x64`, `mac-x64`, `android-x64`) behind runtime CPUID dispatch, while falling back to the proved Rattle MIR reference body on `windows-x64`, ARM64, WASM, and older x86-64 CPUs — without forking pinned Rattle (`3237c149`).

Non-goals: changing Rattle's compiler, supporting `asm fn` with negative-`rsp` stack frames or relocations, or `windows-x64` `sysv64` cross-ABI calling.

## Plan

Settled decisions:
- ✅ Extract zero-frame PIC leaf bytes from proved zero-foreign Rattle ELFs into both `mir2rs` and `mir2llvm` behind runtime CPUID dispatch, keeping the proved MIR body as fallback (rejected: `mir2rs` only, native Rattle binaries only — pinned Rattle refuses `asm fn` in `--mir` files at `proved.rt:86` and in foreign-code `conditional_verdict`s at `proofs.rt:582`).
- ✅ Enable extracted leaves on SysV-native x86-64 targets (`linux-x64`, `mac-x64`, `android-x64`) and fall back to proved MIR on `windows-x64` (rejected: `extern "sysv64"` / `x86_64_sysvcc` on `windows-x64` — avoids cross-ABI and Windows SEH/unwind risk while `windows-x64` still receives AVX-512 `Simd` from [avx512-simd-dispatch](/quest/m19/avx512-simd-dispatch.md)).

Architecture & safety invariants:
- **Zero-foreign leaf crate convention (`[asm]` in `snek.toml`):** a portable library crate keeps its proved Rattle reference implementation in MIR (so `just mir` / `mir2rs` / `mir2llvm` / `mir2js` continue to work unchanged). A companion zero-foreign leaf crate contains the `#[total] asm fn` for `"x86-64-v4+vbmi2+vnni+vpopcntdq"` whose contract matches the portable reference function (same signature, preconditions, and postconditions).
- **Extraction & mechanical checks (`asm2obj` in `snek`):**
  - `snek` proves the zero-foreign leaf crate with pinned Rattle (`--processor x86-64-v4+vbmi2+vnni+vpopcntdq`), producing a verified ELF executable.
  - Extract the target `asm fn`'s exact `.text` byte sequence by symbol from the verdict ELF (via LLVM `llvm-readobj`/`llvm-objdump` or ELF parser), verify the function ends in `ret`, contains **zero relocations and zero PC-relative external references** (pure PIC leaf), and **never reads or writes negative `rsp` offsets** (zero red-zone frame — required because Rattle's 1,024-byte red zone would be clobbered by Linux/macOS signal handlers in a hosted Rust/C process). Refuse any `asm fn` that violates these checks by name and instruction offset.
  - Record the extracted leaf's bytes (or content hash + upload alongside `mir/` on `mir.moq.dev`/releases) and bind its ABI signature against the reference crate's `interface.txt` (scalars ≤64 bits, slices as `(ptr, len)`, `&`/`&mut` pointers to `#[repr(C)]` arrays/structs — refusing any signature mismatch).
- **Backend integration:**
  - **`mir2rs`:** emit the verified bytes in an executable `.text` leaf via `core::arch::global_asm!` (on `all(target_arch = "x86_64", any(target_os = "linux", target_os = "macos", target_os = "android"), not(miri))`) and dispatch at the bound call site behind a cached `is_x86_feature_detected!` check for all features required by Rattle's `"x86-64-v4+vbmi2+vnni+vpopcntdq"` verdict (`avx512f`, `avx512bw`, `avx512vl`, `avx512dq`, `avx512cd`, `avx512vbmi`, `avx512vbmi2`, `avx512vnni`, `avx512vpopcntdq`). Elsewhere (including `windows-x64`, Miri, ARM64, WASM, and older x86-64) call the proved MIR reference function.
  - **`mir2llvm`:** emit the verified bytes as a private `.text` symbol via module-level inline asm (or linked `.o`) for `LinuxX64`, `MacX64`, and `AndroidX64`, guarded by a cached `cpuid` check matching the exact same feature set; fall back to the compiled MIR body on `WindowsX64` and non-x86-64 targets.
- **Verification & explicit trust base:**
  - State clearly in [`README.md`](/README.md): the x86-64 machine-code bytes are **proven** by Rattle against the function's contract; `asm2obj` extraction, zero-redzone/zero-relocation checking, ABI binding, and CPUID dispatch are **tested**.
  - Include a minimal smoke `asm fn` crate (e.g., byte-wise `vpternlogd` or `vpermb` transform) tested end-to-end through both `mir2rs` and `mir2llvm`: differential parity vs Rattle's interpreter on an AVX-512 host, ASan + Miri (fallback path), QEMU `no-avx512` / `no-vbmi2` / `no-vnni` tests verifying fallback triggers whenever *any* required bit is absent, and planted mistakes (corrupted leaf byte, negative-`rsp` store not caught, missing feature bit in CPUID check, swapped slice `(len, ptr)` args, relocation in leaf) — every planted mistake must fail CI.

## Related

- [Prove AVX-512 vpcompressb RBSP unescaper and 64-byte start-code scanner](/quest/m19/asm-rbsp-unescape.md) - first real super-kernel consumer
- [Wire Anthropic's proved AVX-512 put_wide Huffman packer into rattle/flate via asm2obj](/quest/m19/asm-flate-put-wide.md) - reuses already-proved zlib kernel
- [Port H.264 6-tap luma and bilinear chroma MC to Rattle with proved AVX-512 vpmaddubsw asm fn](/quest/m19/asm-h264-mc.md) - H.264 MC consumer

## Hosts

- linux - requires x86-64 Linux with AVX-512 VBMI2+VNNI+VPOPCNTDQ (e.g. `desktop` Ryzen 9 9950X) for proving and executing leaves, plus `qemu-user` for missing-feature tests
- x86_64
