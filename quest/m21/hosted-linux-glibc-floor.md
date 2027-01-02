# [M] Add explicit minimum-glibc ABI floor for dynamic hosted Linux mir2llvm executables

## Goal

Add an explicit minimum-glibc ABI floor option (`--glibc <ver>` CLI flag and non-colliding top-level `hosted-libc = "glibc-2.31"` manifest option) for dynamic `x86_64-linux` and `aarch64-linux` hosted `mir2llvm` executables that preserves `[foreign.hosted]` linking and runtime `dlopen`/`dlsym` of host GPU/codec libraries — ensuring `[foreign.hosted]` C sources and archives inherit the same floor, mechanically gating every output binary via `llvm-readobj` ELF `VERNEED` verification, verifying live execution on glibc 2.31, and failing closed when combined with `--static` ([`#971`](https://github.com/kixel-ai/snek/issues/971)) or non-Linux targets.

Non-goals: using static musl for `dlopen` executables (musl cannot `dlopen` host glibc GPU drivers; static musl is [`hosted-linux-static-musl.md`](/quest/m21/hosted-linux-static-musl.md)), requiring legacy Ubuntu 20.04 build containers (breaks hermetic Nix builds and dual-arch CI), changing default dynamic host-glibc linking when `--glibc` is unset, or supporting glibc floors on macOS/Windows.

## Plan

Verified baseline on `main`:
- [`snek/src/hosted_llvm.rs#L475-L501`](/snek/src/hosted_llvm.rs#L475-L501) links hosted Linux binaries against the build host's glibc (`clang -pie -pthread -lm ...`), stamping `GLIBC_2.38+` symbol requirements that fail to launch on older targets (Ubuntu 20.04/22.04, JetPack 5 / glibc 2.31).
- [`snek/src/hosted_llvm.rs#L376-L406`](/snek/src/hosted_llvm.rs#L376-L406) builds the hosted content-addressed cache key in `Builder::build_with`.
- [`mir2llvm/src/tools.rs#L23-L30`](/mir2llvm/src/tools.rs#L23-L30) (`BUNDLED`) already includes `llvm-readobj`, which can mechanically verify ELF `VERNEED` `GLIBC_*` version ceilings with zero extra tools.

- [`snek-manifest/src/lib.rs#L394`](/snek-manifest/src/lib.rs#L394) defines top-level `hosted: bool` and [`snek-manifest/src/test.rs#L137-L150`](/snek-manifest/src/test.rs#L137-L150) refuses `[hosted]` tables, so manifest configuration uses top-level `hosted-libc = "glibc-<major>.<minor>"` (mutually exclusive with `hosted-libc = "musl"` by construction).

Implementation steps once `Required` lands:

1. **Settle and wire the hermetic glibc-floor toolchain & CLI/manifest contract:**
   - Parse and validate `--glibc <major.minor>` / `hosted-libc = "glibc-<major>.<minor>"` (requiring `hosted = true` when set in `snek.toml`) in [`snek-manifest/src/lib.rs`](/snek-manifest/src/lib.rs), [`snek/src/manifest.rs`](/snek/src/manifest.rs), and [`snek/src/main.rs`](/snek/src/main.rs): fail closed on malformed versions, unsupported floors, non-Linux targets (`MacArm64`, Windows), or CLI combination with `--static` ([`hosted-linux-static-musl.md`](/quest/m21/hosted-linux-static-musl.md)).
   - Pick and pin one hermetic toolchain path in Nix & off-Nix bundles (evaluating `zig cc --target=<arch>-linux-gnu.<ver>` vs a pinned glibc 2.31 sysroot against both C compilation and `[foreign.hosted]` archive linking, with fail-closed refusal when the required toolchain is absent).
   - Hash the requested glibc floor and exact toolchain/sysroot digest into `Builder::build_with`'s cache key ([`snek/src/hosted_llvm.rs#L376-L406`](/snek/src/hosted_llvm.rs#L376-L406)) so glibc-floored and host-glibc builds never collide.

2. **Preserve glibc `<= 2.33` ABI across `hosted.c`, `runtime.c`, and `[foreign.hosted]`:**
   - Ensure `runtime.c`, `hosted.c`, and `[foreign.hosted]` C sources compile and link against the requested glibc floor without pulling `GLIBC_2.34+` `__libc_start_main`, `pthread_*`, or `dlopen` versioned symbols — explicitly preserving `-ldl` and `-lpthread` linkage for glibc `<= 2.33` where `libdl.so.2` and `libpthread.so.0` are separate from `libc.so.6`.
   - Propagate the glibc floor into `[foreign.hosted]` Rust `staticlib` drivers (via matching linker/sysroot or `cargo-zigbuild`-equivalent wrapper) so a foreign archive cannot silently stamp a higher `GLIBC_*` requirement onto the final binary.

3. **Enforce a fail-closed ELF `VERNEED` gate on every `--glibc` build:**
   - After linking any `--glibc <ver>` binary, inspect its ELF `VERNEED` entries via bundled `llvm-readobj` ([`mir2llvm/src/tools.rs#L30`](/mir2llvm/src/tools.rs#L30)) and fail the build loudly (naming every offending symbol and version) if any `GLIBC_*` dependency exceeds `<ver>`.

4. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged (`Claim::Conditional` when paired with `[foreign.hosted]`).
   - **Tested only:**
     - Build hosted Rattle executables (pure Rattle + `[foreign.hosted]` `dlopen`/`dlsym` seam from [`hosted-linux-dlopen-seams.md`](/quest/m21/hosted-linux-dlopen-seams.md) + staticlib archive) with `--glibc 2.31` on both `x86_64-linux` and `aarch64-linux`.
     - Verify `llvm-readobj` reports max `GLIBC_* <= 2.31` on every output binary, and add a negative control confirming the `VERNEED` gate rejects an object referencing a `GLIBC_2.34+` symbol.
     - Run a live glibc-2.31 runtime smoke check (e.g. pinned glibc-2.31 root/loader in `bwrap`) exercising both absent-driver and loaded-library `dlopen` paths.
     - Negative controls for `--glibc` + `--static`, `--glibc` on macOS, invalid version strings, and cache-key isolation.
     - Pass `just fix` and `nix develop --command quest gate just ci` on `x86_64-linux` and `aarch64-linux`.

## Required

- [Support declared [foreign] linking and conditional axioms in hosted mir2llvm builds](/quest/m21/hosted-llvm-foreign-linking.md) - establishes `[foreign.hosted]` C sources, archives, and link flags that must inherit the glibc floor
- [Verify and harden capability-gated [foreign.hosted] dlopen/dlsym optional shared-library seams](/quest/m21/hosted-linux-dlopen-seams.md) - supplies the `dlopen`/`dlsym` fixture exercised under `--glibc 2.31`

## Closes

- [mir2llvm hosted Linux binaries: support minimum glibc version floor (e.g. glibc 2.31) alongside dynamic dlopen for portable release executables](https://github.com/kixel-ai/snek/issues/976)

## Related

- [Add explicit static musl Linux linking for hosted mir2llvm executables](/quest/m21/hosted-linux-static-musl.md) - mutually exclusive fail-closed with `--glibc`

## Hosts

- linux
- x86_64 - verifies `--glibc 2.31` linking, `llvm-readobj` `VERNEED` gate, and glibc-2.31 execution on x86-64 Linux
- aarch64 - verifies `--glibc 2.31` linking, `llvm-readobj` `VERNEED` gate, and glibc-2.31 execution on ARM64 Linux (JetPack / Ubuntu 20.04 floor)
