# Self-host `snek` in native Rattle and exit Rust

## Goal

Rewrite the entire `snek` host CLI, compiler/IR/lowering/codegen/translation-validation/FFI/release/fuzzing toolchain in native Rattle, bootstrap `snek` self-hosted across all four shipped release platforms (`x86_64-linux`, `aarch64-linux`, `aarch64-darwin`, `x86_64-windows`), and delete all non-fixture Rust crates in `kixel-ai/snek` — getting off Rust completely across all org repositories except `kixel-ai/rind` while keeping `crates.io` crate materialization and publication via `snek`/`mir2rs` 100% intact.

Non-goals:
- Dropping `crates.io` crate publication (`mir2rs` in Rattle continues emitting `.rs` + `mir2rs-rt` templates, and `snek release` continues publishing via `cargo` / `cargo-semver-checks`).
- Adding Windows native AnTT proving (Windows stays a hosted `mir2llvm` `snek.exe` runtime target for `fetch`, `rs`, `c`, `js`, `ffi`, `release`, `status`, `explain`, matching today's Windows `snek.exe`).
- Linking `libLLVM` or `libz3` via C++ FFI (verified: `mir2llvm` emits LLVM IR text for `clang`/`opt`/`llc`/`lld`/`wasm-opt` subprocesses, `mir2llvm-tv` emits SMT-LIB2 text for `z3`/`bitwuzla` subprocesses, and `snek` uses `curl`/`git`/`cargo` subprocesses).
- Big-bang rewrite or conflating verification tiers (each crate ports bottom-up with differential parity against the Rust implementation before cutover; Rattle proves 64-bit MIR, `mir2llvm-tv` SMT-validates pre-`opt` LLVM IR, and `mir2llvm` lowering, C hosted shims, external tools, and cross-platform binaries remain tested only).

## Plan

### Complete audit of all 1,066 `.rs` files (336,231 LOC) in `kixel-ai/snek`

Baseline audited on `main` (`81612a4f3`):

| Bucket / Crate | `.rs` files | Prod LOC | Test LOC | Disposition & owning milestone/quest |
|---|---:|---:|---:|---|
| **`snek-manifest`** | 5 | 1,296 | 330 | Rewrite in Rattle (`m24/rattle-snek-manifest-and-cli-core.md`), delete Rust in Wave 5 |
| **`rattle-ir` + `rattle-ir/fixtures`** | 33 | 8,001 | 1,706 | Rewrite in Rattle (`m24/rattle-ir-and-fixtures.md`), delete Rust in Wave 5 |
| **`rattle-lower`** | 18 | 6,860 | 1,525 | Rewrite in Rattle (`m24/rattle-lower.md`), delete Rust in Wave 5 |
| **`snek-ts`** | 2 | 736 | 349 | Rewrite in Rattle (`m24/rattle-snek-semver-and-ts.md`), delete Rust in Wave 5 |
| **`snek-semver`** | 2 | 1,464 | 1,781 | Rewrite in Rattle (`m24/rattle-snek-semver-and-ts.md`), delete Rust in Wave 5 |
| **`mir2rs`** | 24 | 7,807 | 8,108 | Rewrite in Rattle (`m24/rattle-mir2rs.md`), delete Rust in Wave 5 (`crates.io` emission intact) |
| **`mir2llvm` + `mir2llvm/bench`** | 69 | 18,306 | 12,638 | Rewrite in Rattle (`m24/rattle-mir2llvm-core.md` + `rattle-mir2llvm-driver.md`), delete Rust in Wave 5 |
| **`mir2llvm-tv`** | 38 | 18,911 | 4,024 | Rewrite in Rattle (`m24/rattle-mir2llvm-tv.md`), delete Rust in Wave 5 |
| **`snek-ffi`** | 51 | 22,348 | 3,527 | Rewrite in Rattle (`m24/rattle-snek-ffi-c-cpp-go-swift.md` + `rattle-snek-ffi-py-kt-node-pack.md`), delete Rust in Wave 5 |
| **`snek-release`** | 27 | 13,509 | 7,014 | Rewrite in Rattle (`m24/rattle-snek-release.md`), delete Rust in Wave 5 |
| **`snek`** (CLI + host driver) | 179 | 38,606 | 25,022 | Rewrite in Rattle (`m24/rattle-snek-cli-proving-and-store.md` + `rattle-snek-cli-backends-and-test.md`), keeping a separate `snek_runner` child process on all 3 proving hosts (verified `x86-model` on `x86_64-linux`, hosted `mir2llvm` on ARM64 Linux/macOS); delete Rust in Wave 5 |
| **`mir2llvm-fuzz` + `snek-ffi-fuzz`** | 23 | 10,118 | 542 | Rewrite in Rattle (`m24/rattle-fuzzers.md`), delete Rust in Wave 5 |
| **Shadow-port Rust wrappers** (`json`, `kuic_buffer`, `model`, `mux`, `priority`, `slab`, `track`, `wait`, `worker`, `ffi`) | 71 | ~13,200 | incl. | Retire with Wave 1/Wave 2 shadow evacuation in [`m14`](/quest/m14/README.md) (`retire-moq-json`, [Wave 2 shadow-port evacuation](/quest/m14/README.md#wave-2-shadow-port-evacuation)) |
| **`parity` + `parity/*`** (35 crates) | 283 | ~59,143 | incl. | Shadow parity harnesses retire in [`m14`](/quest/m14/README.md); `snek_{ledger,plan,schedule,standing}` parity retires in `m24/self-host-bootstrap-and-retire-rust-snek.md` |
| **`generated/*` shadow ports** (~43 crates) | ~130 | ~31,000 | incl. | Retire in [`m14`](/quest/m14/README.md) (`retire-kodecs-h264`, `retire-moq-auth`, `retire-wave1/`, Wave 2) |
| **`migrate`** (separate workspace, `ra_ap_syntax`) | 24 | 4,600 | incl. | Temporary org-wide Rust-to-Rattle migration tool; delete in `m24/retire-migrate-and-native-rust-shells.md` after org exit |
| **`native` + `native/{bench,image}`** (`rind`/`rustls`/UDP) | 20 | 3,223 | incl. | Retire/minimize in `m24/retire-migrate-and-native-rust-shells.md` once `moq-dev/moq#15166` owns native QUIC relay |
| **Minimal `crates.io` / FFI Rust-interop test assets** (`mir2rs-rt`, `record`, `record/marks`, trimmed `stand-ins`, `rattle/courier`, `snek/tests/consumer`, ~11 permanent `generated/*` fixtures) | ~55 | ~9,500 | incl. | **Retained strictly as emitted Rust templates & test-only fixtures** validating `mir2rs` `crates.io` output (64-bit/32-bit/Miri/ASan/i686/s390x/wasm32/armv7) and `snek ffi` foreign Rust `staticlib` interop; zero host toolchain Rust |

### Settled architectural decisions

Decided 2027-01-01 (maintainer + orchestrator, `/quest-plan` self-hosting `snek` in native Rattle):
- ✅ **Self-host `snek` in native Rattle and update [`VISION.md`](/VISION.md#replace) (maintainer):** exit Rust completely across all org repositories except `kixel-ai/rind`, while keeping `crates.io` publication via `snek`/`mir2rs` + `mir2rs-rt` templates 100% intact (rejected: keeping host CLI/compiler plumbing in Rust permanently; dropping `crates.io` publication).
- ✅ **Keep a separate `snek_runner` child process on all 3 proving hosts (maintainer):** `rattle/snek_bin` builds via hosted `mir2llvm` (required for `std::process::Command` across all 4 targets), ports the planner, store service, and runner transport protocol, and keeps delegating proof/status certificate verification to a separate [`rattle/snek_runner`](/rattle/snek_runner) child process on all three proving hosts (`x86_64-linux` via verified `x86-model`, `aarch64-linux` and `aarch64-darwin` via hosted `mir2llvm`, matching `m12` and preserving one uniform code path and process/fd boundary across all three proving hosts). On a cold runner cache (`~/.cache/snek/runners/` empty or key changed), `snek toolchain` (and explicit `--bootstrap-runner`, tested only, separate receipts, refusing `--write`/`--upload`) uses `snek_bin`'s in-process `snek_key..snek_standing` strictly to prove and link `snek_runner` (rejected: running certificate checking in-process on ARM64 Linux/macOS with a platform-divergent code path; silently downgrading `x86_64-linux` from `x86-model` to `mir2llvm`).
- ✅ **Bottom-up strangler-fig rewrite with differential parity and stage1 == stage2 self-hosting cutover** in 6 waves of landable `[S]`/`[M]` quests (rejected: big-bang rewrite).
- ✅ **Keep subprocess tool architecture (`clang`/`opt`/`llc`/`lld`/`wasm-opt`, `z3`/`bitwuzla`, `curl`, `git`, `cargo`):** avoids binding `libLLVM`/`libz3`/`libcurl` C++ ABIs into the `snek` binary, preserves crash/memory isolation, and keeps `snek` binaries small and portable across all 4 release targets.
- ✅ **Pure proven Rattle data-format foundation crates (`snek_json`, `snek_toml`, `snek_zstd`, `snek_archive`, `snek_cli`):** eliminates 13 third-party Rust dependencies (`serde_json`, `toml`, `toml_edit`, `ruzstd`/`zstd`, `flate2`, `tar`, `zip`, `base64`, `sha1`, `roxmltree`, `semver`, `regex-lite`, `clap`) and upgrades parsers/archive extractors to proven panic-free, bomb-safe, path-traversal-safe Rattle MIR (benchmarking pure-Rattle `snek_zstd` on 450 MB bundles before deciding whether optional `[foreign.hosted]` `libzstd` is needed for bundle compression).
- ✅ **Port test suites & negative controls alongside every backend/validator:** `mir2llvm`'s LLVM/web/refusal suites, `mir2llvm-tv`'s planted-bug controls (`controls.rs`/`terms.rs`), and permanent `generated/*` fixture builds (migrated off `mir2rs::build()` onto `snek rs emit` / materialized sources) move off Rust before the Rust crates are deleted so zero negative-control or `crates.io` test coverage is lost.
- ✅ **File verified upstream `kixel-ai/rattle` issues rather than working around stdlib/compiler ceilings locally:** filed [`kixel-ai/rattle#236`](https://github.com/kixel-ai/rattle/issues/236), [`#237`](https://github.com/kixel-ai/rattle/issues/237), [`#238`](https://github.com/kixel-ai/rattle/issues/238), and [`#239`](https://github.com/kixel-ai/rattle/issues/239), plus [`kixel-ai/snek#931`](https://github.com/kixel-ai/snek/issues/931).

### Staged execution waves

- **Wave 0 — Native workspace UX & cross-platform hosted runtime:**
  1. [`native-rattle-workspace-workflow.md`](/quest/m24/native-rattle-workspace-workflow.md) (`[M]`, ready) — `snek build`, `snek run`, and `snek test --native` for pure-Rattle workspaces (`moq`, `kodecs`, `metrics`, and `m24` crates).
  2. [`hosted-syscall-parity-and-portable-command.md`](/quest/m24/hosted-syscall-parity-and-portable-command.md) (`[M]`, `Waiting` on `kixel-ai/rattle#36`, `#236`, `#237`) — full `std::fs`/`std::env`/`std::signal` + portable `Command` + static musl linking on Linux & macOS.
  3. [`hosted-windows-x64-runtime.md`](/quest/m24/hosted-windows-x64-runtime.md) (`[M]`, `Waiting` on `kixel-ai/rattle#236`, `#237`) — `x86_64-windows` hosted runtime (`hosted_win.c`) for native `snek.exe`.
- **Wave 1 — Pure proven Rattle foundation crates (ready):**
  4. [`rattle-json-and-toml-crates.md`](/quest/m24/rattle-json-and-toml-crates.md) (`[M]`, ready)
  5. [`rattle-zstd-and-archive-crates.md`](/quest/m24/rattle-zstd-and-archive-crates.md) (`[M]`, ready)
  6. [`rattle-snek-manifest-and-cli-core.md`](/quest/m24/rattle-snek-manifest-and-cli-core.md) (`[S]`)
- **Wave 2 — Pure proven Rattle IR, lowering, semver, and TS:**
  7. [`rattle-ir-and-fixtures.md`](/quest/m24/rattle-ir-and-fixtures.md) (`[M]`)
  8. [`rattle-lower.md`](/quest/m24/rattle-lower.md) (`[M]`)
  9. [`rattle-snek-semver-and-ts.md`](/quest/m24/rattle-snek-semver-and-ts.md) (`[S]`)
- **Wave 3 — Backends, SMT translation validator, and FFI generators:**
  10. [`rattle-mir2rs.md`](/quest/m24/rattle-mir2rs.md) (`[M]`)
  11. [`rattle-mir2llvm-core.md`](/quest/m24/rattle-mir2llvm-core.md) (`[M]`)
  12. [`rattle-mir2llvm-driver.md`](/quest/m24/rattle-mir2llvm-driver.md) (`[M]`)
  13. [`rattle-mir2llvm-tv.md`](/quest/m24/rattle-mir2llvm-tv.md) (`[M]`)
  14. [`rattle-snek-ffi-c-cpp-go-swift.md`](/quest/m24/rattle-snek-ffi-c-cpp-go-swift.md) (`[M]`)
  15. [`rattle-snek-ffi-py-kt-node-pack.md`](/quest/m24/rattle-snek-ffi-py-kt-node-pack.md) (`[M]`)
- **Wave 4 — Host CLI, release toolchain, and fuzzers:**
  16. [`rattle-snek-release.md`](/quest/m24/rattle-snek-release.md) (`[M]`)
  17. [`rattle-snek-cli-proving-and-store.md`](/quest/m24/rattle-snek-cli-proving-and-store.md) (`[M]`)
  18. [`rattle-snek-cli-backends-and-test.md`](/quest/m24/rattle-snek-cli-backends-and-test.md) (`[M]`)
  19. [`rattle-fuzzers.md`](/quest/m24/rattle-fuzzers.md) (`[M]`)
- **Wave 5 — Self-hosting bootstrap, Rust deletion, and final cleanup:**
  20. [`self-host-bootstrap-and-retire-rust-snek.md`](/quest/m24/self-host-bootstrap-and-retire-rust-snek.md) (`[M]`)
  21. [`retire-migrate-and-native-rust-shells.md`](/quest/m24/retire-migrate-and-native-rust-shells.md) (`[S]`)

### Verification-tier boundaries (kept strictly separate)

- **Proven (64-bit Rattle MIR + `Allows.antt` / `Guarantee.antt`):** every pure Rattle library crate (`snek_json`, `snek_toml`, `snek_zstd`, `snek_archive`, `snek_manifest`, `snek_cli`, `rattle_ir`, `rattle_lower`, `snek_semver`, `snek_ts`, `mir2rs`, `mir2llvm_ir`, `snek_ffi_core`, `snek_key..snek_standing`) proves panic-freedom, memory safety, and zero-syscall confinement. On `x86_64-linux`, `rattle/snek_runner` continues compiling through Rattle's verified `x86-model` backend (preserving verified machine-code certificate checking conditional only on `snek_runner.verdict.axioms`). Hosted binaries (`rattle/snek_bin`, `rattle/mir2llvm_tv`, fuzzers) prove 64-bit MIR memory safety conditional on declared external runtime/process axioms (`verdict --mir`), while their `mir2llvm` hosted lowering is **tested only**.
- **SMT-validated (`mir2llvm-tv`):** `-O0` LLVM IR emitted for covered permanent crates and boundaries (never covering `opt`/`llc`/`lld` or C runtime shims).
- **Tested only:** `mir2llvm` lowering & LLVM passes (including hosted `rattle/snek_bin` executables), `hosted.c`/`hosted_win.c`/`runtime.c`, differential parity against Rust `snek`, stage-1 vs stage-2 self-hosting bootstrap equivalence, ported negative-control test harnesses, external tools (`clang`, `opt`, `llc`, `lld`, `wasm-opt`, `z3`, `bitwuzla`, `curl`, `git`, `cargo`), `crates.io` publication, and cross-platform release smoke tests.
