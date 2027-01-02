# Bounded archives and package metadata

<!-- proven -->
| Claim | How we know |
|---|---|
| `snek_archive` is memory-safe and panic-free, with no system calls, heap allocation, waits or wakes. Successful gzip and zlib decodes return at most the destination length. | **Proven** by Rattle for 64-bit MIR with [no allowances](specs/Allows.antt) and [no foreign contracts](proofs/Guarantee.antt) |
| The covered functions translate to equivalent pre-`opt` LLVM IR for all configured native targets and wasm32. | **Validated** by `mir2llvm-tv` with SMT, subject to the [coverage list](../../mir2llvm-tv/coverage.toml) |
| Formats, checksums, exact budgets, traversal refusal and interpreter agreement | **Tested** by [Rust comparisons](../../generated/snek_archive/tests/) and [interpreter cases](mir/cases.txt) |
<!-- /proven -->

## Reading and writing

All output storage belongs to the caller. Choose the limits from the application's budget before reading untrusted headers. On any error discard the entire result, including partially written bytes and entry slots. No operation opens a file.

- [gzip and zlib](src/framing.rt) use the destination length as the total expansion limit, including across concatenated gzip members. The [DEFLATE core](src/deflate.rt) handles stored, fixed and dynamic blocks, checks the window, and stops at the final block. The [MoQ frame codec](../flate/) expects a sync flush instead. Writers measure a greedy LZ77 parse with fixed Huffman codes and use stored blocks when smaller. Headers are deterministic. Preset dictionaries are unsupported.
- [tar](src/tar.rt) and [ZIP](src/zip.rt) readers copy each path followed by its contents into a shared byte slice. The returned count selects the live prefix of a separate [entry slice](src/entries.rt). Each `Entry` indexes `start..name_end` for the path and `data..end` for the contents. The `mode` field holds Unix permission bits. Bound both slices. ZIP also limits each inflater to the declared size and checks its actual length and CRC. Writers take the same layout and copy to a separate destination. Both directions sort the entry slots in place.
- Paths use printable portable ASCII and slash separators. Directories end in a slash and have empty bodies. Readers and writers reject absolute paths, dot components, empty components, drive prefixes, Windows devices, case-insensitive duplicates and files used as directories. Readers refuse symlinks and special files. A tar hard link must name an earlier ordinary file exactly and have the same mode. It shares its target’s byte range and counts at full size against the total budget. Copy the bytes to a regular file at extraction. No filesystem link is required. Filesystem safety still requires an empty private destination and exclusive, no-follow creation under its directory handle. Only materialize entries after the whole operation succeeds.
- tar supports ustar, GNU long names and link names, per-entry PAX paths and global PAX comments from Git. It rejects sparse files and unsupported PAX keys. For incremental decoding, `tar::Reader::entry` consumes one complete entry with any extended headers. Retain an incomplete entry from its start and cap this staging buffer separately. On a zero return, pass all remaining trailer bytes to `finish` to validate the complete directory. ZIP supports contiguous single-disk STORE and DEFLATE archives, including data descriptors. Local entries must agree with the directory in order, names, methods and sizes. No encryption, ZIP64, archive comment or alternate path extra fields. ZIP dates start at 1980-01-01 and tar timestamps at the Unix epoch.

## Metadata

[Base64](src/base64.rt) takes explicit URL-safe and padding flags and checks unused bits. [SHA-1](src/sha1.rt) is for Git object IDs and Maven compatibility only. [SemVer](src/semver.rt) borrows identifiers, uses unsigned 64-bit version numbers, ignores build metadata for precedence and supports Cargo requirements including prerelease filtering. `VersionReq::comparators` yields each operator, version and number of specified fields without allocating.

[Maven XML](src/maven_xml.rt) selects leaf text by a slash-delimited path such as `metadata/versioning/versions/version` or `project/version`. Each value ends with a NUL byte. A caller-supplied stack of offsets bounds nesting. This UTF-8 subset accepts comments, the five predefined entities, XML 1.0 declarations and Maven root attributes. It refuses DTDs, numeric references, CDATA, other document roots, arbitrary attributes, and comments or nested markup in selected leaves. It does no schema validation or entity resolution.

## Differential tests

Run `nix develop --command quest gate cargo test -p snek_archive`. The offline corpus check also compared semver 1.0.28 from crates.io, the moq_rs 0.22.0 wheel, and the imagepipeline-okhttp3 3.7.0 AAR and POM from Maven Central. Place them in `.tmp/fixtures` as `package.crate`, `package.whl`, `package.aar` and `package.pom`. Add a JAR made with OpenJDK's `jar --create --file=.tmp/fixtures/package.jar` and a small input file, including its default manifest. In the development shell run

```sh
test_bin=$(quest gate cargo test -p snek_archive --test containers --no-run --message-format=json |
  jq -r 'select(.executable != null) | .executable')
quest gate rattle/sandbox.sh --offline --empty-home --ro-bind "$PWD/.tmp/fixtures" /fixtures \
  --ro-bind "$test_bin" /containers /containers --ignored --exact external
```

The [pinned stdlib archive](../snek_zstd/README.md#reproduce) also exercises real GNU hard links and executable modes. After checking the compressed digest, run

```sh
quest gate zstd -dc .tmp/stdlib.tar.zst > .tmp/stdlib.tar
quest gate --memory 9G env SNEK_STDLIB_TAR="$PWD/.tmp/stdlib.tar" cargo test -p snek_archive --test containers -- --ignored --exact stdlib
```

The test budget includes 3,211,056,609 regular file bytes, 465,522 path bytes and 155,819,285 bytes referenced by 3,109 hard links. It checks all 8,389 entries and the permissions of the AnTT executable.
