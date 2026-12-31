# snek questline

## Goal

Make `snek` the painless toolchain (non-Bazel driver, pre-checked stdlib bundle, Ubuntu sandbox) and the backends from its MIR (`mir2rs` for Rust, `mir2llvm` for native bindings) to migrate MoQ to native Rattle crate-by-crate, replacing [rust2](https://github.com/kixel-ai/rust2) in stages.

**We want to be Rattle-native eventually. Any Rust tools, `mir2rs` and `snek` included, are for bootstrapping.** If Rattle is too slow to use in CI, we fix it, rather than hiding behind committed MIR indefinitely.

Non-goals: readable generated Rust, a source-text `rt2rs` translator, a verified ARM64 processor model/backend inside Rattle, or a big-bang rewrite. (Reversing the earlier non-goal against Rattle surface-language improvements per [VISION.md](/VISION.md): we own `kixel-ai/rattle` and fix language, stdlib, prover, or AnTT ceilings whenever they pay off.)

## Plan

Rules for every port:

- **Native Rattle, not its Rust dialect.** Code that needs `cfg`, a procedural macro, or OS/async runtime glue stays in thin Rust files around it.
- **One backend for each kind of caller.** `mir2rs` writes unsafe Rust for Rust callers, `mir2llvm` targets native bindings ([m13](/quest/m13/README.md)) and replaced the former WebAssembly GC backend ([m14](/quest/m14/README.md)) for the web. Our own servers on x86-64 Linux use Rattle's compiler. Translating Rattle MIR directly avoids Rattle↔Rust semantic drift while matching hand-written unchecked AVX2 assembly; we do not care about readable generated Rust.
- **No new shadow ports in `snek`; graduating crates own their `.rt` + `proofs/`.** New Rust-to-Rattle ports for `moq` and `kodecs` go directly into their owning repositories now that [`snek-v0.2.0`](https://github.com/kixel-ai/snek/releases/tag/snek-v0.2.0) unblocks ARM64 proving. Existing shadow ports here stay frozen until evacuated in waves (deleting non-graduating harnesses like `kongest` directly, without chasing upstream drift). Graduated crates run with `snek` pinned externally, committed MIR hashes fetched over unauthenticated HTTPS from `mir.moq.dev`, and plain `.rs` materialized into published `crates.io` tarballs, flowing to `moq-dev/moq.pro` through its `moq` gitlink. Each graduation cutover migrates unique regression vectors and deletes the crate's shadow port, `parity/` harness, and drift pin here.
- **No bounds checks inside on 64-bit.** Inputs are checked once at the crate boundary by Rattle-proved newtypes (`below!` macro with `TryFrom`/`Into`); on 64-bit, `mir2rs` lowers MIR's `.strict` arithmetic and divisors to `unchecked_*` and `assert_unchecked` (checked by Rust `ub_checks` under `debug_assertions`), and ported crates run their tests under ASan or Miri to catch raw-pointer offset bugs.
- **Safe 32-bit fallback.** On 32-bit targets including i686 Linux and Android, `wasm32` and `armv7`, `mir2rs` keeps `.strict` arithmetic checked (aborting on overflow) since Rattle's `core`/`alloc` proof is 64-bit only.
- **MoQ's public API may change** where a newtype or the `Wait` API says what a function needs; caller panics inside callbacks abort the process since Rattle has no unwinding.
- **Rust callers get every platform through `rustc`,** and native bindings through [`mir2llvm`](/docs/mir2llvm.md#straight-to-llvm) (`snek-ffi` no longer depends on `mir2rs`; see [m13](/quest/m13/README.md)). For Rust callers, `mir2rs` selects [one of three layouts](/docs/mir2rs.md#target-layouts) at compile time by pointer width and `u64` alignment, and supports both byte orders on 32-bit and 64-bit targets. [Miri](/docs/testing.md#which-tests-run-on-32-bits) tests four-byte alignment on i686 and big-endian execution on s390x. This does not extend the MIR proof or the targets of `mir2llvm` or `snek ffi`.
- **Test a theorem before proving it**, by brute force on the real code, and test stand-in contracts differentially against the real Rust crates they model.
- **Keep the trust base explicit:** prove with our pinned Rattle commit (`kixel-ai/rattle`, forked from `anthropics/rattle` `3237c149`) and its per-arch pre-checked stdlib bundle, and start every step without AnTT's cache.


### Completed milestones (m0–m8, m10–m11, m15, m17)

- **m0–m2** established the C spike, local proving/migration toolchain, native `Wait` core, and the first wire, path and sans-IO ports.
- **m3–m5** expanded `mir2rs` to portable layouts and data-carrying enums, added route/model ports, and proved the first QUIC, authorization, archive, media and lock-free cores.
- **m6–m8** tested 32-bit and SIMD limits, measured the Track Engine, explored MIR-to-WASM and native relay designs, and audited foreign TLS and cryptography contracts.
- **m10–m11** completed sans-IO QUIC, sessions, media packaging, JSON, relay, WebRTC and codec work, while moving unstarted session work to the owning repository.
- **m15** audited low-level Rattle features and recorded them in [the feature reference](/.agents/skills/rattle/references/features.md).
- **m17** retired the empty deferred MIR-to-WASM compiler experiment.

### Active milestones (m9, m12–m14, m16, m18–m22)

- **m9** continues soundness fixes, opaque export work, multi-root support, helper concurrency fixes and repository hygiene. See the open quests in [`quest/m9/`](/quest/m9/README.md).
- **m12** hardens catalog and quest-path gates, MIR-to-LLVM boundary validation, runner sealing and differential fuzz coverage. See [`quest/m12/`](/quest/m12/README.md).
- **m13** bounds the FFI runtime and fixes generated C, Python, Kotlin, Node and package regressions. See [`quest/m13/`](/quest/m13/README.md).
- **m14** retires remaining shadow ports and finishes the web-backend follow-up work. See [`quest/m14/`](/quest/m14/README.md).
- **m16** evaluates the native QUIC relay and remaining Wave 2 feasibility work. See [`native-quic-relay`](/quest/m16/native-quic-relay.md).

- **m18** adds `snek ffi` v2 (foreign `extern "C"` Rust `staticlib` drivers behind proven Rattle FFI facades, plus async task/cancellation dispatch, runtime shutdown, and Python post-`fork` safety) so `moq`'s `moq-ffi` cuts directly from UniFFI to `snek ffi` without ever adopting `rust2-ffi`.
- **m19** maintains our fork of frozen `anthropics/rattle` (`3237c149`) in [`kixel-ai/rattle`](https://github.com/kixel-ai/rattle), compiles full `compiler/cli/rattle` (+ `mirtext`, `interpret`, `lines`) to native `aarch64-linux` and `aarch64-darwin` via `mir2llvm` + Cargo-built `antt-facade` (running bwrap-free in staged temp directories with zero Nix `rattle-root`), makes `mir2llvm` `snek`'s automatic hosted executable backend on non-x86-64 hosts, publishes multi-arch `snek` releases (`v0.2.0` unblocking `kodecs` and `moq` on `azure-arm` in parallel, `v0.3.0` for macOS proving), exposes `sha256_rounds`/`sha256_schedule` (plus bit/carryless ops) in `core` + `mir2rs`/`mir2llvm` to accelerate `rattle/sha256` and `snek_runner`, and tracks fork-side `io_uring`/UDP GSO/`sendmmsg` ([`#10`](https://github.com/kixel-ai/rattle/issues/10)), 32-bit `core`/`alloc`/`std` proofs ([`#11`](https://github.com/kixel-ai/rattle/issues/11)), and AnTT's 3,000-function crate ceiling ([`#12`](https://github.com/kixel-ai/rattle/issues/12)).
- **m20** adds fast, semver-phase-gated releasing and publishing to `snek` (`snek release {plan, bump, publish}` and `snek ffi publish`, configured under `[release]` in root `snek.toml`): porting the lean core of [`kixel-ai/rust2`'s `rust2-release`](https://github.com/kixel-ai/rust2/tree/6bfe7876d5de3c84f6455bcf120d5c0799dafa82/release) (dropping its PR bot for now), enforcing `fix`/`additive`/`breaking` phase ceilings across both millisecond Rattle `.rpkg.zst` `Interface` diffs and cached parallel `cargo-semver-checks` / `api.json` locks, and publishing materialized Rust crates and packed FFI packages via each ecosystem's platform CLI.
- **m21** converges `mir2llvm` as the LLVM-first optimizing backend for FFI (`snek ffi`), web (`snek js`/`wasm32`), non-x86-64 hosted executables (`snek`), and opt-in hosted binaries (keeping Rattle's verified native x86-64 backend default on `x86_64-linux` per `m19`), tracking [`kixel-ai/rattle#27`](https://github.com/kixel-ai/rattle/pull/27): closing measured runtime gaps against Rattle `-O3` (whole-program benchmark attribution, post-link optimization over bitcode `runtime.c`, standalone PIE/non-PIC codegen, `x86-64-v3` SIMD diagnosis, ThinLTO + opt-in standalone hosted allocators, and additive proved MIR optimization metadata), lowering new fork MIR ops, and reaching hosted Linux syscall parity.
- **m22** makes `snek` effortless to install and run on other people's computers without Nix across `x86_64-linux`, `aarch64-linux`, `aarch64-darwin`, and `x86_64-windows`: adding standalone `snek toolchain` + `snek init`, auto-managed stripped LLVM 23 + Binaryen 133 bundles, native `.deb`/`.rpm`/`.zip` packaging and `kixel-ai/homebrew-tap` + `winget` publishing, signed `snek.kixel.me/apt`, `snek.kixel.me/rpm`, and `snek.kixel.me/mir` R2 routes on the existing Cloudflare Worker, `install.sh`/`install.ps1` installers, live install-check CI, `snek-v0.4.0`, and download links + getting-started docs on `snek.kixel.me`, `README.md`, and `llms.txt`.
