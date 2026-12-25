# [L] Build asm2obj verified-leaf extractor and CPUID bridge for mir2rs and mir2llvm

## Goal

Enable any `rattle2` crate (and its downstream Rattle consumers) shipped through `mir2rs` or `mir2llvm` to execute Rattle-proved AVX-512 `asm fn` machine code on SysV-native x86-64 targets (`linux-x64`, `mac-x64`, `android-x64`) behind runtime CPUID dispatch, while falling back to the proved Rattle MIR reference body on `windows-x64`, ARM64, WASM, and older x86-64 CPUs — without forking pinned Rattle (`3237c149`).

Non-goals: changing Rattle's compiler, supporting `asm fn` with negative-`rsp` stack frames or relocations, or `windows-x64` `sysv64` cross-ABI calling.

## Plan

Settled decisions:
- ✅ Extract zero-frame PIC leaf bytes from proved zero-foreign Rattle ELFs into both `mir2rs` and `mir2llvm` behind runtime CPUID dispatch, keeping the proved MIR body as fallback (rejected: `mir2rs` only, native Rattle binaries only — pinned Rattle refuses `asm fn` in `--mir` files at `proved.rt:86` and in foreign-code `conditional_verdict`s at `proofs.rt:582`).
- ✅ Enable extracted leaves on SysV-native x86-64 targets (`linux-x64`, `mac-x64`, `android-x64`) and fall back to proved MIR on `windows-x64` (rejected: `extern "sysv64"` / `x86_64_sysvcc` on `windows-x64` — avoids cross-ABI and Windows SEH/unwind risk while `windows-x64` still receives AVX-512 `Simd` from [avx512-simd-dispatch](/quest/m19/avx512-simd-dispatch.md)).
- ✅ Propagate a library crate's `[asm]` leaf bindings automatically by default into downstream consuming crates whose MIR reaches the bound function, with a per-crate opt-out in `snek.toml` (rejected: mandatory per-crate opt-in — unlike `Simd` multiversioning which duplicates whole MIR call graphs, each leaf adds only ~200–400 bytes of machine code with zero MIR duplication, preventing consumers like `kodecs_h264`/`kodecs_h265` from silently staying scalar).

Architecture & safety invariants:
- **Zero-foreign leaf crate convention (`[asm]` in `snek.toml`) & transitive propagation:**
  - A portable library crate keeps its proved Rattle reference implementation in MIR (so `just mir` / `mir2rs` / `mir2llvm` / `mir2js` continue to work unchanged). A companion zero-foreign leaf crate depends on the portable crate and defines the `#[total] asm fn` for `"x86-64-v4+vbmi2+vnni+vpopcntdq"`.
  - **Contract-parity proof (closing silent spec drift):** the leaf crate must prove its `asm fn` functionally equal to a shared AnTT specification/twin that the portable reference function is also proved against (never against a weak stub clause). In addition, `asm2obj` mechanically compares the `requires` and `ensures` clauses and parameter/result types of the portable function and the `asm fn` via `mirtext`/`interface.txt`, refusing any mismatch by name.
  - **Transitive propagation across dependencies (with per-crate opt-out):** when a library crate declares an `[asm]` leaf binding for an internal or public leaf-ABI function (for example `rbsp::escape::unescape_block`), `snek` propagates that binding automatically by default into every downstream consuming crate translated by `mir2rs` and `mir2llvm` (such as `kodecs_h264` and `kodecs_h265`) whose MIR reaches that function, unless the consuming crate sets an explicit opt-out (e.g. `asm = false`) in its `snek.toml`.
- **Extraction & mechanical checks (`asm2obj` in `snek`):**
  - `snek` proves the zero-foreign leaf crate with pinned Rattle (`--processor x86-64-v4+vbmi2+vnni+vpopcntdq`), producing a verified ELF executable.
  - Extract the target `asm fn`'s exact `.text` byte sequence by symbol from the verdict ELF (via LLVM `llvm-readobj`/`llvm-objdump` or ELF parser), verify the function ends in `ret`, contains **zero relocations and zero PC-relative external references** (pure PIC leaf), and **never reads or writes negative `rsp` offsets** (zero red-zone frame — required because Rattle's 1,024-byte red zone would be clobbered by Linux/macOS signal handlers in a hosted Rust/C process; read-only positive-offset stack-argument loads `[rsp + >=8]` remain allowed when matching the ABI). Refuse any `asm fn` that violates these checks by name and instruction offset.
  - Record the extracted leaf's bytes (content-addressed hash + upload alongside `mir/` on `mir.moq.dev`/releases) and bind its SysV AMD64 ABI signature (scalars ≤64 bits, slices as `(ptr, len)`, `&`/`&mut` pointers to `#[repr(C)]` arrays/structs — refusing any signature mismatch).
- **Backend integration:**
  - **`mir2rs`:** emit each verified leaf as a crate-mangled `#[unsafe(naked)]` function (preventing linker symbol collisions when two crate versions link together) under `all(target_arch = "x86_64", any(target_os = "linux", target_os = "macos", target_os = "android"), not(miri))`, dispatched behind a cached CPUID+XCR0 check for every feature required by Rattle's `"x86-64-v4+vbmi2+vnni+vpopcntdq"` verdict (`OSXSAVE`/XCR0 ZMM+opmask bits, `avx512f`, `avx512bw`, `avx512vl`, `avx512dq`, `avx512cd`, `avx512vbmi`, `avx512vbmi2`, `avx512vnni`, `avx512vpopcntdq`). Elsewhere (including `windows-x64`, Miri, ARM64, WASM, and older x86-64) call the proved MIR reference function.
  - **`mir2llvm`:** emit each verified leaf as a private `.text` symbol via module-level inline asm (or linked `.o`) for `LinuxX64`, `MacX64`, and `AndroidX64`, guarded by the same cached `cpuid` + `xgetbv` predicate; fall back to the compiled MIR body on `WindowsX64` and non-x86-64 targets.
- **Verification, CI caching & explicit trust base:**
  - State clearly in [`README.md`](/README.md): the x86-64 machine-code bytes are **proven** by Rattle against the function's contract; `asm2obj` extraction, zero-redzone/zero-relocation checking, contract/ABI binding, and CPUID dispatch are **tested**.
  - Run AVX-512 leaf execution and planted-bug checks under a dedicated `cache = false` `[tests.avx512]` gate in [`quest.toml`](/quest.toml) (shared with [avx512-simd-dispatch](/quest/m19/avx512-simd-dispatch.md) if landed, or added here) so a non-AVX-512 x86-64 host can never cache a pass that masks a broken leaf on `desktop` (`9950X`).
  - Include a minimal smoke `asm fn` crate (e.g., byte-wise `vpternlogd` or `vpermb` transform) tested end-to-end through both `mir2rs` and `mir2llvm`: differential parity vs Rattle's interpreter on an AVX-512 host, ASan + Miri (fallback path), **synthetic CPUID/XCR0 predicate unit tests** flipping one required feature/XCR0 bit off at a time (since `qemu-user` TCG lacks AVX-512 and cannot distinguish missing `avx512vbmi2`/`avx512vnni` from missing `avx512f`), plus QEMU `qemu64` end-to-end fallback execution.
  - Planted mistakes: corrupted leaf byte, negative-`rsp` store not caught, contract mismatch between portable twin and leaf, missing single feature bit (`avx512vbmi2`, `avx512vnni`, or XCR0) in CPUID predicate, swapped slice `(len, ptr)` args, and relocation in leaf — every planted mistake must fail CI.

## Related

- [Prove AVX-512 vpcompressb RBSP unescaper for kodecs_h264 and kodecs_h265](/quest/m19/asm-rbsp-unescape.md) - first real super-kernel consumer
- [Add opt-in AVX-512 3-tier SIMD runtime dispatch to mir2rs and mir2llvm](/quest/m19/avx512-simd-dispatch.md) - shares the `cache = false` `[tests.avx512]` gate in `quest.toml`

## Hosts

- linux - requires x86-64 Linux with AVX-512 VBMI2+VNNI+VPOPCNTDQ (e.g. `desktop` Ryzen 9 9950X) for proving and executing leaves, plus `qemu-user` for fallback tests
- x86_64
