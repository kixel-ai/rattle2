# [S] Support Windows hosts in mir2llvm and fail closed on unsupported target TLS

## Goal

Make `mir2llvm` recognize Windows x64/ARM64 hosts in `Target::host()`, fix Windows host path/library assumptions in `tools.rs`, `library.rs`, and `mir2llvm/tests/kit/`, and fail closed at MIR translation time when lowering `thread_local!` for Windows or Android targets instead of emitting LLVM IR that fails later at link time.

Non-goals: implementing Windows/Android TLS destruction runtime support in `mir2llvm/src/runtime.c` (can be added alongside foreign drivers in [`ffi-foreign-drivers.md`](/quest/m18/ffi-foreign-drivers.md)), or running hardware verification on Windows ARM64 (owned by [`mir2llvm-ios-win-arm64-runs.md`](/quest/m13/mir2llvm-ios-win-arm64-runs.md)).

## Plan

### Verified defects

1. **`Target::host()` returns `None` on Windows hosts:**
   - [`mir2llvm/src/target.rs`](/mir2llvm/src/target.rs) (lines 134–142) only matches Linux and macOS, omitting `("windows", "x86_64") => Target::WindowsX64` and `("windows", "aarch64") => Target::WindowsArm64`.
   - As a result, `snek c CRATE` without `--target` fails on Windows (`snek/src/c.rs`), `mir2llvm/tests/kit/tools.rs` (line 21) panics on `Target::host().unwrap()`, and [`mir2llvm/src/tools.rs`](/mir2llvm/src/tools.rs) (lines 57–61) bypasses host `clang` detection.
2. **`tools::address_sanitizer()` assumes macOS `.dylib` on Windows:**
   - [`mir2llvm/src/tools.rs`](/mir2llvm/src/tools.rs) (lines 126–133) falls into `_ => "libclang_rt.asan_osx_dynamic.dylib"` for any non-Linux host, producing a broken macOS filename on Windows instead of returning a Windows ASan library name or a clear unsupported-on-Windows error.
3. **Debug `-ffile-prefix-map` separator mismatch on Windows hosts:**
   - [`mir2llvm/src/library.rs`](/mir2llvm/src/library.rs) (line 129) constructs `format!("-ffile-prefix-map={}/={to}", from.display())`, appending a POSIX `/` to a backslash-separated Windows path (`C:\...\work/`), which can fail to match source prefixes in Clang/PDB debug records and break [`mir2llvm/tests/kit/lines.rs`](/mir2llvm/tests/kit/lines.rs) (line 567, `is_private`).
4. **Hardcoded Unix test harness linking in `mir2llvm/tests/kit/tools.rs`:**
   - [`mir2llvm/tests/kit/tools.rs`](/mir2llvm/tests/kit/tools.rs) (lines 89–115) defines `LIBRARY` only for macOS (`.dylib`) vs Linux (`.so`), omitting Windows (`ours.dll`), and `link()` unconditionally passes `-shared -lm`.
5. **Silent invalid `thread_local!` IR on Windows and Android:**
   - [`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs) (lines 639–647, `thread_local_text`) unconditionally emits `internal thread_local global [N x i8] zeroinitializer` for every target, even though `mir2llvm/src/system.rs` lacks Windows/Android TLS runtime support (`__tls_index` / emutls / pthread TLS destructors). Currently this fails only at link time (worked around by skipping `local.mir` on Windows/Android in [`mir2llvm/tests/kit/platforms.rs`](/mir2llvm/tests/kit/platforms.rs), line 588), violating the repository invariant to refuse unsupported MIR constructs at translation time naming the construct.

### Implementation

- **Windows host recognition & tooling ([`mir2llvm/src/target.rs`](/mir2llvm/src/target.rs), [`mir2llvm/src/tools.rs`](/mir2llvm/src/tools.rs), [`mir2llvm/src/library.rs`](/mir2llvm/src/library.rs)):**
  - Add `("windows", "x86_64") => Target::WindowsX64` and `("windows", "aarch64") => Target::WindowsArm64` to `Target::host()`.
  - Make `tools::address_sanitizer()` match `Some(Target::MacX64 | Target::MacArm64)` explicitly for `libclang_rt.asan_osx_dynamic.dylib` and return an explicit error on Windows/unknown hosts (consistent with `library.rs`'s sanitizer support) until Windows ASan linking is implemented.
  - Normalize `from` in `library.rs` (line 129) using `std::path::MAIN_SEPARATOR` (or matching `/` and `\` prefixes via Clang's `-ffile-prefix-map`) so host paths never leak into `.pdb` files on Windows hosts; make `mir2llvm/tests/kit/lines.rs::is_private` check both native and slash-normalized forms of `root`.
- **Portable replay test linker ([`mir2llvm/tests/kit/tools.rs`](/mir2llvm/tests/kit/tools.rs)):**
  - Set `LIBRARY` to `"ours.dll"` under `cfg!(target_os = "windows")`, and dispatch `link()` on `host.is_windows()` to link with Windows flags (`/dll` / `lld-link` or `clang -shared` without `-lm`).
- **Fail-closed `thread_local!` refusal ([`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs), [`mir2llvm/tests/kit/platforms.rs`](/mir2llvm/tests/kit/platforms.rs)):**
  - In `Emitter::thread_local_text` (lines 639–647), refuse `thread_local` when `self.target.is_windows() || self.target.is_android()` with an error naming the construct and target (e.g., `"target {} does not yet support thread_local `{}`"`).
  - Add unit tests in `mir2llvm` asserting `local.mir` translates on Linux/macOS/iOS and returns the named refusal error on `WindowsX64`, `WindowsArm64`, `AndroidX64`, and `AndroidArm64`; update the skip comment in `platforms.rs` to reference the explicit refusal.
- **Proven vs tested:** Rattle proves 64-bit MIR; `mir2llvm`, host tooling, debug path sanitization, and refusal tests are **tested** only.

## Related

- [Run and verify mir2llvm libraries on real iOS ARM64 and Windows ARM64 hardware](/quest/m13/mir2llvm-ios-win-arm64-runs.md) - executes `mir2llvm` suites on Windows ARM64
- [Link foreign Rust staticlib drivers behind Rattle FFI facades in snek ffi](/quest/m18/ffi-foreign-drivers.md) - future work that may add Windows/Android TLS runtime support

## Hosts

- linux - runs `mir2llvm` unit/cross-target translation and refusal tests and `just ci`
- windows - verifies native `Target::host()`, replay linking, and `.pdb` prefix-map redaction on Windows x64/ARM64
