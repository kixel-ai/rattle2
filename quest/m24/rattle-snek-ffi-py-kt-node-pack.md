# [M] Port snek-ffi Python/Kotlin/Node generators and snek ffi pack to native Rattle

## Goal

Port the remaining half of [`snek-ffi`](/snek-ffi/src) (~11k prod LOC: Python, Kotlin/JNI, and Node/N-API binding generators, foreign `staticlib` driver build wiring, and `snek ffi pack` archive assembly & verification across all 7 native languages + web — replacing `regex-lite` in [`snek/src/ffi/pack/native.rs`](/snek/src/ffi/pack/native.rs) with exact string parsing) into native Rattle (`rattle/snek_ffi`), verified end-to-end across all target language smoke suites.

Non-goals: deleting Rust `snek-ffi` yet (kept until Wave 5 cutover) or changing `snek ffi publish` (ported in [`rattle-snek-release.md`](/quest/m24/rattle-snek-release.md)).

## Plan

Verified baseline on `main`:
- Python, Kotlin (including reserved-name handling and pack tool checks from PR [`#914`](https://github.com/kixel-ai/snek/pull/914)), and Node generators share `rattle/snek_ffi_core`, `rattle/snek_ts` (`native.mjs`), and `rattle/mir2llvm`.
- `snek ffi pack` (`snek/src/ffi/pack/`) builds wheels (`.whl`), Maven/Gradle `.aar`/`.jar` zips, npm tarballs, Go modules, Swift XCFrameworks, and C tarballs using `tar`/`gzip`/`zip`/`base64`/`sha256` (all now in `rattle/snek_archive` + `rattle/sha256`), plus `regex-lite` in a single file (`native.rs`) that is cleanly replaced by ~40 lines of exact parser code.

Implementation steps:

1. **Port Python/Kotlin/Node generators (`rattle/snek_ffi`):**
   - Port Python (CPython + free-threaded + post-`fork` guards), Kotlin/JNI, and Node/N-API code generators (embedding `native.mjs`), keeping the pure generator modules under zero-syscall `Allows.antt`.
2. **Port `snek ffi pack` & foreign-driver orchestration:**
   - Port `library.toml` parsing (one single-source-of-truth typed parser), foreign driver orchestration via `rattle/mir2llvm`, and deterministic archive packing/hashing for C/C++, Python `.whl`/sdist, Kotlin/Android `.aar`/`.jar`, Node `.tgz`, Go, Swift, and web using `rattle/snek_archive` and `rattle/sha256`.
   - Replace `regex-lite` in `pack/native.rs` with exact string matching/parsing (eliminating the regex dependency completely), and port `snek-ffi` / `snek/src/ffi/pack` refusal and negative-control tests into native Rattle `#[test]` suites so deleting Rust `snek-ffi/` loses zero test coverage.
3. **Differential & end-to-end verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** pure Python/Kotlin/Node generator modules prove panic-free, memory-safe, and syscall-free; the `snek ffi pack` driver proves conditional on `calls_with_children` external runtime axioms.
   - **Tested only:**
     - Assert byte-for-byte identical generated Python, Kotlin, and Node binding sources and deterministic archive contents against Rust `snek-ffi` / `snek ffi pack` across permanent fixtures (`boundary`, `courier`, `kept`).
     - Run native FFI language smoke suites (C, C++, Go, Python, Kotlin, Node, web) built by `rattle/snek_ffi`, plus `just fix`, `just docs`, and `nix develop --command quest gate just ci`.

## Required

- [Port snek-ffi core and C/C++/Go/Swift generators to proven native Rattle](/quest/m24/rattle-snek-ffi-c-cpp-go-swift.md) - provides `rattle/snek_ffi_core`
- [Port mir2llvm tool, ThinLTO, and hosted build driver to native Rattle](/quest/m24/rattle-mir2llvm-driver.md) - compiles FFI native/web binaries and foreign drivers
- [Implement proven native-Rattle snek_zstd and snek_archive crates](/quest/m24/rattle-zstd-and-archive-crates.md) - provides tar/gzip/zip/base64/semver for `snek ffi pack`

## Related

- [Wire rs, c, js, ffi, tv, release, build, run, and test into native-Rattle snek](/quest/m24/rattle-snek-cli-backends-and-test.md) - exposes `rattle/snek_ffi` through `snek ffi`

## Hosts

- linux - proves `rattle/snek_ffi`, verifies differential output + 7-language FFI smoke tests, and runs `just ci`
- macos - verifies Apple/Swift/Darwin FFI packing and smoke tests
- x86_64
- aarch64
