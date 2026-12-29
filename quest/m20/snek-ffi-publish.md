# [M] Add snek ffi publish over platform CLIs

## Goal

Add `snek ffi publish CRATE` (sibling to [`snek ffi pack`](/docs/snek-ffi.md#packing-a-release)) to gate FFI releases against `[release].policy` in root `snek.toml` using both the Rattle input `Interface` diff (scoped to exported FFI items) and `snek-ffi`'s `api.json` lock, verify packed artifacts match the current commit, version, and MIR, and publish packages for the seven native languages plus web (`snek js`) by invoking each ecosystem's native platform CLI, with `--dry-run` and idempotent resume.

Non-goals: writing custom registry HTTP uploaders instead of invoking platform tools, building the packages themselves (owned by [`m13/ffi-release`](/docs/snek-ffi.md#packing-a-release)), or publishing Rust crates (owned by the Rust release command).

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan`): ✅ use an owned-domain Maven group for JARs and AARs — `ai.kixel` by default for `kixel-ai` libraries (matching existing `ai.kixel.*` Apple bundle identifiers in [`docs/mir2llvm.md`](/docs/mir2llvm.md#every-platform); `me.kixel` is also owned), configurable per library via `[release.ffi.<name>].maven_group` / `--maven-group` so external repositories like `moq-dev/moq` publish under `dev.moq` — replacing `snek.ffi` before the first upload (rejected: `io.github.kixel-ai`; keeping unpublishable `snek.ffi`).

- **CLI shape & tag namespace:** `snek ffi publish <CRATE_OR_LIBRARY> --version <VER> --lang <c,cpp,go,swift,python,kotlin,node,web> [--artifacts <DIR>] [--baseline <REV>] [--max <fix|additive|breaking>] [--first-release] [--dry-run] [--no-check]`.
  - Use a dedicated FFI tag prefix **`<name>-ffi-v<version>`** in the source repository (distinct from Rust's `<crate>-v<version>` so independent Rust and FFI version streams never collide or cross-compare).
  - Read the default phase from root `snek.toml` `[release].policy` using the same **tighten-only `--max`** rule as `snek release plan` (the stricter of `[release].policy` and `--max` wins; loosening requires editing `snek.toml` or passing `--no-check`).
- **Fail-closed baseline discovery:** never treat missing local tags (e.g., a shallow CI checkout) as a first release. Query remote tags (`git ls-remote --tags origin`) for `<name>-ffi-v*` and check target registries/releases for existing versions (excluding the target `--version` itself so an idempotent resume of a partially published version does not treat itself as an earlier release). Refuse loudly if an earlier version exists on `origin` or any requested registry but its baseline commit, `mir/rpkg.sha256`, or `api.json` cannot be loaded. Allow skipping baseline checks ONLY when neither `origin` nor the target registries have any prior version, OR when `--first-release` is passed AND no prior version exists.
- **Fail-fast semver gate (milliseconds):**
  1. Verify committed MIR freshness for every crate in the target (single crate or `library.toml` multi-crate library).
  2. Run [`snek-semver`](/snek-semver/src/lib.rs) against the baseline `<name>-ffi-v*` commit's `mir/rpkg.sha256` -> `.rpkg.zst`, filtered to items reachable from the library's FFI exports (reporting unexported internal `pub` changes as non-gating notes; handling `Baseline::OlderSchema` with a warning while still running `api.json` checks).
  3. Compare the current FFI surface against the baseline commit's `api.json` using [`snek-ffi/src/lock.rs`](/snek-ffi/src/lock.rs) whenever an `api.json` exists or C-family targets (`c`, `cpp`, `go`, `swift`) are requested (extending `Lock` to report compatible additions alongside breaks so `fix`, `additive`, and `breaking` phases are all enforced consistently under Cargo `0.x`/`1.x` version rules).
  4. Refuse to publish if either side exceeds the active `[release].policy` / `--max` ceiling (or if a breaking change does not advance a semver-incompatible version component), naming every offending item.
- **Artifact attestation check:** before invoking any uploader, verify the packed artifacts from `snek ffi pack` exist for every requested `--lang` and match the exact target version, source git commit, and committed `mir/rpkg.sha256` digests embedded by [`snek ffi pack`](/docs/snek-ffi.md#packing-a-release), refusing stale or mixed-commit archives loudly.
- **Platform-CLI dispatch (no custom registry clients):**
  - **Node and Web (`snek js`):** `npm publish` (`--provenance` under OIDC; `npm publish --dry-run` for `--dry-run`), checking the registry first to skip already-published versions idempotently.
  - **Python:** `uv publish` (or `twine upload`, supporting PyPI OIDC Trusted Publishing; `twine check` + dry validation for `--dry-run`).
  - **Kotlin / Java:** invoke the Gradle/Maven publish task (or Maven Central Portal CLI) on the packed JAR/AAR using the configured `[release.ffi.<name>].maven_group` (default `ai.kixel`, replacing `snek.ffi`; `--dry-run` verifies POM/metadata and groupId locally).
  - **Swift (SwiftPM):** upload the XCFramework archive to the source repo's `<name>-ffi-v<version>` GitHub Release (`gh release`), write the computed checksum + URL into the packed `Package.swift`, commit the packed SwiftPM tree to the configured destination repository (`[release.ffi.<name>].swift_repo` in `snek.toml` or `--swift-repo`), and push the plain semver tag (`<version>`) there that SwiftPM resolves. Refuse loudly if `--lang swift` is requested with no destination repo configured.
  - **Go (cgo module):** commit the packed Go module tree (including generated `.go`, headers, and prebuilt libraries) to the configured destination repository (`[release.ffi.<name>].go_repo` in `snek.toml` or `--go-repo`) and push the `v<version>` tag there that `go get` resolves (plus optional archive upload to `<name>-ffi-v<version>`). Refuse loudly if `--lang go` is requested with no destination repo configured.
  - **C / C++:** upload archives and `SHA256SUMS` to the `<name>-ffi-v<version>` GitHub Release via `gh release`.
  - **Source baseline tag (every `--lang`):** after uploading the requested targets (unless `--dry-run`), always push the `<name>-ffi-v<version>` tag at the attested source commit to `origin` (creating it if absent, refusing if it already points to another commit), whatever `--lang` subset was published, so the next release always finds its baseline tag.
  - Check required tool availability, destination repos, and credentials up front before uploading the first target, and resume cleanly if a partial run already published some ecosystems.
- **Tests:** offline integration tests using stubbed platform CLIs on `PATH` and local bare git remotes covering:
  - Fail-closed refusal on a shallow checkout lacking local tags when `origin` has an earlier `<name>-ffi-v*` tag (and refusal of `--first-release` when a prior version exists).
  - Separation of `<name>-ffi-v*` tags from Rust `<crate>-v*` tags, pushing `<name>-ffi-v<version>` even for npm/PyPI-only publishes (`--lang web,python`), and resuming a partially published version without treating itself as an earlier release.
  - Phase-gate refusal on an exported Rattle `Interface` break and an `api.json` C-ABI/shape break in `fix` and `additive` phases, while unexported internal `pub` changes only emit notes.
  - Refusal of stale or mismatched-commit/MIR packed artifacts.
  - `--dry-run` validation, idempotent skip of already-published versions, and exact CLI / destination-repo commits and tags per language target (`c`, `cpp`, `go`, `swift`, `python`, `kotlin`, `node`, `web`).
- **Before the first upload of each:** verify the Maven Central DNS TXT record for the library's domain (`kixel.ai` for `ai.kixel`, or the configured `maven_group` domain) and verify that an Android app loads the AAR. [No test loads the AAR yet](/docs/snek-ffi.md#packing-a-release).
- **Docs:** document `snek ffi publish` and `[release.ffi]` in [`docs/snek-ffi.md`](/docs/snek-ffi.md), stating clearly that Rattle's proof covers the MIR and that packaging, semver diffing, and publishing are **tested**.

## Related

- [Pack the bindings for every registry, reproducibly](/docs/snek-ffi.md#packing-a-release) - produces the packed FFI artifacts and embedded source-commit/version/MIR metadata that `snek ffi publish` verifies and uploads

