# [M] Add explicit static musl Linux linking for hosted mir2llvm executables

## Goal

Promote the existing static musl Linux linking path (`MIR2LLVM_MUSL` + `mimalloc` in [`mir2llvm/examples/hosted.rs`](/mir2llvm/examples/hosted.rs) and [`nix/shells/llvm.nix`](/nix/shells/llvm.nix)) into [`snek/src/hosted_llvm.rs`](/snek/src/hosted_llvm.rs) behind an explicit `--static` CLI flag and non-colliding top-level `hosted-libc = "musl"` manifest option for `x86_64-linux` and `aarch64-linux` hosted `mir2llvm` executables (including static `[foreign.hosted]` C/Rust archives), cache-keyed on the musl sysroot/allocator digest, fail-closed when combined with `-ldl` or undefined `dlopen`/`dlsym` symbols ([`#959`](https://github.com/kixel-ai/snek/issues/959)) or `--glibc` ([`#976`](https://github.com/kixel-ai/snek/issues/976)) or non-Linux targets, and verified zero-glibc via `llvm-readobj`/`file`/`ldd` and scratch/distroless execution.

Non-goals: building a second diverging `pkgsStatic` musl toolchain or shipping musl's slow single-lock `malloc` by default ([`nix/shells/llvm.nix#L69`](/nix/shells/llvm.nix#L69) measured a 6× slowdown on threaded `core` contracts), appending `-static` to host glibc `clang`, supporting `dlopen`/`dlsym` of host glibc GPU/codec libraries in static musl binaries (handled by dynamic glibc floor in [`hosted-linux-glibc-floor.md`](/quest/m21/hosted-linux-glibc-floor.md)), changing the default dynamic host-clang linking mode when `--static` / `hosted-libc = "musl"` is unset, or waiting on upstream `kixel-ai/rattle#36`/`#236`/`#237` (extracted out of [`/quest/m24/hosted-syscall-parity-and-portable-command.md`](/quest/m24/hosted-syscall-parity-and-portable-command.md) specifically to unblock immediately).

## Plan

Verified baseline on `main`:
- **Existing static musl path to promote (do not duplicate):**
  - [`mir2llvm/examples/hosted.rs#L10-L12`](/mir2llvm/examples/hosted.rs#L10-L12), [`#L120-L137`](/mir2llvm/examples/hosted.rs#L120-L137), and [`#L182-L193`](/mir2llvm/examples/hosted.rs#L182-L193) already implement `--musl ROOT` and `static_link(root, &options)` (linking `crt1.o`/`crti.o`, `lib/malloc.o` via `Allocator::Mimalloc`, `libc.a`, `libclang_rt.builtins.a`, and `crtn.o` with `-nostdlib -static -fuse-ld=lld`).
  - [`nix/shells/llvm.nix#L63-L75`](/nix/shells/llvm.nix#L63-L75) already builds the pinned `MIR2LLVM_MUSL` sysroot (`include`, `crt1.o`/`crti.o`/`crtn.o`/`libc.a`, `libclang_rt.builtins.a`, and `mimalloc` compiled as `lib/malloc.o` in place of musl's single-lock `malloc`, which made threaded `core` contracts take 6× as long).
  - [`rattle/bootstrap-arm64.sh#L28-L32`](/rattle/bootstrap-arm64.sh#L28-L32) and [`#L65-L71`](/rattle/bootstrap-arm64.sh#L65-L71) already build static musl ARM64 executables using `--musl "$MIR2LLVM_MUSL"` and verify them with `rattle/static.sh`.
- **Manifest schema constraint:** [`snek-manifest/src/lib.rs#L394`](/snek-manifest/src/lib.rs#L394) already defines `hosted: bool` as a top-level boolean key, and [`snek-manifest/src/test.rs#L137-L150`](/snek-manifest/src/test.rs#L137-L150) explicitly refuses a `[hosted]` table — so static musl and glibc-floor configuration must use a non-colliding top-level key (`hosted-libc = "musl"` / `hosted-libc = "glibc-<ver>"`), keeping `hosted = true` backward-compatible and making musl vs glibc mutually exclusive by construction in TOML.
- [`snek/src/hosted_llvm.rs#L475-L501`](/snek/src/hosted_llvm.rs#L475-L501) currently links Linux hosted executables dynamically against host glibc (`clang -pie -pthread -lm ...`), and [`snek/src/hosted_llvm.rs#L376-L406`](/snek/src/hosted_llvm.rs#L376-L406) constructs `Builder::build_with`'s cache key.

Implementation steps:

1. **Expose explicit static musl CLI/manifest contract (non-colliding with `hosted = true`):**
   - Add `--static` on hosted build/run commands in [`snek/src/main.rs`](/snek/src/main.rs) and top-level `hosted-libc = "musl"` in [`snek-manifest/src/lib.rs`](/snek-manifest/src/lib.rs) / [`snek/src/manifest.rs`](/snek/src/manifest.rs) (requiring `hosted = true` when set; reserving `"glibc-<major>.<minor>"` for [`hosted-linux-glibc-floor.md`](/quest/m21/hosted-linux-glibc-floor.md) so static musl and dynamic glibc-floor are mutually exclusive by construction in `snek.toml`, and rejecting `--static` + `--glibc` on the CLI).
   - Fail closed on non-Linux targets (`MacArm64`, Windows), `--asan` (matching `mir2llvm/examples/hosted.rs#L121`), or combination with dynamic-only `[foreign.hosted]` flags (`-ldl`, `-rdynamic`, `.so`). Also inspect compiled foreign `.o`/`.a` inputs with bundled `llvm-nm` ([`mir2llvm/src/tools.rs#L23-L30`](/mir2llvm/src/tools.rs#L23-L30)) and refuse `--static` if any foreign object has an undefined `dlopen`/`dlsym`/`dlclose`/`dlerror` reference (since musl's static `libc.a` defines a failing `dlopen` stub that would otherwise link silently!).

2. **Promote `mir2llvm/examples/hosted.rs`'s `static_link` + `MIR2LLVM_MUSL` (`mimalloc`) path into `mir2llvm` and `snek/src/hosted_llvm.rs`:**
   - Extract the shared static musl link helper out of [`mir2llvm/examples/hosted.rs#L120-L137,L182-L193`](/mir2llvm/examples/hosted.rs#L120-L137) into `mir2llvm/src/hosted.rs` (one source of truth used by both `examples/hosted.rs` and `snek/src/hosted_llvm.rs`), compiling `hosted.c` and any `[foreign.hosted]` C sources with `-target <arch>-unknown-linux-musl -nostdlibinc -isystem <root>/include` and linking `crt1.o`, `crti.o`, `lib/malloc.o` (`mimalloc` default to avoid musl's 6× single-lock `malloc` penalty, with explicit `--allocator` override preserved), `libc.a`, `libclang_rt.builtins.a`, and `crtn.o`.
   - Resolve the pinned `MIR2LLVM_MUSL` sysroot (failing closed with actionable hints if missing; never silently falling back to host glibc), and hash the static-musl mode, target triple, and musl sysroot + allocator object digest into `Builder::build_with`'s cache key ([`snek/src/hosted_llvm.rs#L376-L406`](/snek/src/hosted_llvm.rs#L376-L406)).
   - Audit [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c) under musl headers with `-std=c23 -Wall -Wextra -Werror` on both `x86_64` and `aarch64`, and coordinate with [`hosted-llvm-foreign-linking.md`](/quest/m21/hosted-llvm-foreign-linking.md) so static `[foreign.hosted]` Cargo `staticlib` drivers build for `*-unknown-linux-musl` when `--static` is active.

3. **Expose the existing `MIR2LLVM_MUSL` sysroot cleanly across Nix dev/CI shells (no second musl build):**
   - Reuse [`nix/shells/llvm.nix#L63-L75`](/nix/shells/llvm.nix#L63-L75)'s `MIR2LLVM_MUSL` derivation wherever `snek` static-musl tests run (and document the off-Nix bundle requirement for `m22`), keeping a single musl+mimalloc sysroot definition across the repo.

4. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged.
   - **Tested only:**
     - Compile and run hosted Rattle executables (including threads, TLS drops, `std::fs`, and a static `[foreign.hosted]` C fixture) with `--static` and `hosted-libc = "musl"` on both `x86_64-linux` and `aarch64-linux`.
     - Assert ELF static properties mechanically via `llvm-readobj` / `rattle/static.sh` / `file` / `ldd`: zero `PT_INTERP`, zero `DT_NEEDED`, zero `GLIBC_*` symbols.
     - Execute the resulting binary inside an empty/distroless root (`bwrap` with no `/lib`/`/usr/lib`) to verify true zero-glibc runtime independence.
     - Add negative controls: `--static` on macOS refused; `--static` combined with `-ldl` OR a foreign object calling `dlopen` without `-ldl` refused via `llvm-nm`; `hosted-libc = "musl"` without `hosted = true` refused; missing `MIR2LLVM_MUSL` sysroot refused without glibc fallback; cache-key isolation test confirming dynamic and static builds never collide.
     - Pass `just fix` and `nix develop --command quest gate just ci` on `x86_64-linux` and `aarch64-linux`.

## Closes

- [mir2llvm: support static Linux linking (musl / -static) for hosted executables](https://github.com/kixel-ai/snek/issues/971)

## Related

- [Expand mir2llvm hosted runtime syscall parity and portable Command on Linux and macOS](/quest/m24/hosted-syscall-parity-and-portable-command.md) - originally bundled static musl linking; now depends on this unblocked quest
- [Support declared [foreign] linking and conditional axioms in hosted mir2llvm builds](/quest/m21/hosted-llvm-foreign-linking.md) - static `[foreign.hosted]` archive and C-source linking contract
- [Verify and harden capability-gated [foreign.hosted] dlopen/dlsym optional shared-library seams](/quest/m21/hosted-linux-dlopen-seams.md) - mutually exclusive fail-closed with `--static`
- [Add explicit minimum-glibc ABI floor for dynamic hosted Linux mir2llvm executables](/quest/m21/hosted-linux-glibc-floor.md) - complementary dynamic glibc floor mode, mutually exclusive with `--static`

## Hosts

- linux
- x86_64 - verifies static `x86_64-unknown-linux-musl` linking, zero-glibc ELF checks, and empty-root execution
- aarch64 - verifies static `aarch64-unknown-linux-musl` linking, zero-glibc ELF checks, and empty-root execution
