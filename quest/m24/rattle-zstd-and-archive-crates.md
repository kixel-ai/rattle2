# [M] Implement proven native-Rattle snek_zstd and snek_archive crates

## Goal

Write two permanent, zero-syscall, panic-free native-Rattle foundation crates replacing `snek`'s remaining Rust codec, archive, hashing, XML, and version dependencies:
1. `rattle/snek_zstd`: pure-Rattle RFC 8878 zstd decoder and encoder with strict decompression-bomb output bounds (replacing `ruzstd` and `zstd` for `.rpkg.zst`, `stdlib-*.tar.zst`, and `tools-*.tar.zst`, with an empirical 450 MB bundle benchmark deciding whether bundle packing/unpacking stays 100% pure Rattle or allows optional `[foreign.hosted]` `libzstd` acceleration).
2. `rattle/snek_archive`: gzip/zlib framing over already-proven [`rattle/flate`](/rattle/flate) (or a lean permanent DEFLATE core once `rattle/flate` graduates), path-traversal-safe `tar` and `zip` readers/writers, RFC 4648 `base64`, FIPS 180-4 `sha1` (pairing with proven [`rattle/sha256`](/rattle/sha256)), minimal Maven metadata XML reader (replacing `roxmltree`), and SemVer 2.0 parser/comparator (replacing `semver`).

Non-goals: supporting arbitrary XML schemas beyond Maven `maven-metadata.xml` / POM files used by `snek ffi publish`, adding non-deterministic zip/tar timestamps, or modifying existing Rust crates yet.

## Plan

Verified baseline on `main`:
- Auditing `Cargo.toml` across all toolchain crates shows these exact utility dependencies outside JSON/TOML/CLI: `ruzstd`/`zstd`, `flate2`, `tar`, `zip`, `base64`, `sha1`, `roxmltree`, and `semver` (plus `regex-lite` in a single file `snek/src/ffi/pack/native.rs`, trivially replaced inline without a regex engine).
- `rattle/sha256` and `rattle/flate` are already proven in-tree; `rattle/snek_zstd` and `rattle/snek_archive` have zero external waits and can land immediately.

Implementation steps:

1. **`rattle/snek_zstd` (RFC 8878 zstd):**
   - Implement a proven panic-free streaming zstd decoder (FSE, Huffman, RLE/raw/compressed blocks, content checksum via xxHash64, strict `max_output_bytes` bomb cap) and valid zstd encoder (supporting level 1–3 fast compression for `.rpkg.zst` and tarballs).
   - Add `specs/Allows.antt` banning all syscalls and panics.
   - Benchmark pure-Rattle `snek_zstd` decompression/compression on a real `.rpkg.zst` (~160 MB uncompressed `compiler/cli/rattle`) and a 450 MB `stdlib-*.tar.zst` bundle against `ruzstd` and C `zstd`, recording the measured numbers in `rattle/snek_zstd/README.md` (if pure-Rattle decompression of 450 MB bundles stays within 2x of C `zstd`, keep 100% pure Rattle with zero C `libzstd` dependency).
2. **`rattle/snek_archive` (gzip, tar, zip, base64, sha1, maven_xml, semver):**
   - **gzip/zlib:** wrap proven DEFLATE (keeping a permanent local DEFLATE module decoupled from any shadow-port evacuation of `rattle/flate`) with CRC-32 / Adler-32 and gzip/zlib headers + strict decompression output limits.
   - **tar & zip:** deterministic POSIX ustar/PAX tar reader/writer and STORE/DEFLATE zip reader/writer that fail closed on `..`, absolute paths, symlink escapes, duplicate entries, and zip/tar bombs.
   - **base64, sha1, maven_xml, semver:** standard/URL-safe base64, SHA-1 (used only for git blob/tree hashing & Maven checksums, never security proofs), strict minimal XML reader for Maven `maven-metadata.xml`/POM, and SemVer 2.0 `Version` + `VersionReq` parser/comparator.
   - Add `specs/Allows.antt` banning all syscalls and panics.
3. **Differential verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** `rattle/snek_zstd` and `rattle/snek_archive` prove panic-free, memory-safe, and syscall-free via `just mir --upload snek_zstd snek_archive`.
   - **Tested only:**
     - Differential roundtrip tests against Rust `zstd`/`ruzstd`, `flate2`, `tar`, `zip`, `base64`, `sha1`, `roxmltree`, and `semver` on real `.rpkg.zst`, `.crate` tarballs, `.whl`/`.aar` zips, and Maven XML fixtures.
     - Explicit negative controls verifying fail-closed rejection of decompression bombs, corrupt xxHash64/CRC-32 checksums, `../` and absolute tar/zip paths, truncated headers, and invalid SemVer strings.
     - Run `just fix`, `just docs`, and `nix develop --command quest gate just ci`.

## Related

- [Port rattle-ir and fixtures to proven native Rattle](/quest/m24/rattle-ir-and-fixtures.md) - consumer of `rattle/snek_zstd`
- [Port snek-release and snek ffi publish to native Rattle](/quest/m24/rattle-snek-release.md) - consumer of `rattle/snek_archive`
- [Build native-Rattle snek CLI core (proving, store, toolchain, sandbox)](/quest/m24/rattle-snek-cli-proving-and-store.md) - consumer of `rattle/snek_zstd` and `rattle/snek_archive`

## Hosts

- linux - proves `rattle/snek_zstd` and `rattle/snek_archive`, runs differential/benchmark checks, and runs `just ci`
- x86_64
- aarch64
