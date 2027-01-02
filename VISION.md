# Vision

**Replace Rust and JavaScript/TypeScript with proven native Rattle across every repository we ship.** Write each core once in Rattle, compile its MIR straight to every native, web, and Rust target, and kill Rust↔JS divergence permanently. `snek` is the production LLM-first compiler, proving, FFI, web, and release toolchain making Rattle faster and safer to ship than Rust.

## Replace

- **Rust & JS/TS cores** (`moq`, `kodecs`, `snek` itself, and our services — exiting Rust across every repository we ship except `kixel-ai/rind`, while keeping `crates.io` publication via `snek`/`mir2rs` intact): protocols, codecs, parsers, routing, auth, state machines, and the `snek` compiler/CLI toolchain live in native Rattle; only thin C hosted/runtime shims, OS/async/GPU/driver/DOM shells, and minimal `mir2rs` `crates.io` test fixtures stay outside.
- **Bindings (UniFFI):** ship directly on `snek ffi` and `snek js`, zero `rustc_private`.
- **`release-plz`:** fast, fail-closed, semver-phase-gated `snek release` (Rattle `.rpkg` interfaces + materialized Rust) and `snek ffi publish`.
- **C/C++ codecs, Verus & mutants:** zero-`unsafe` proven `Simd` codecs (H.264/H.265/AAC/Opus/AEC/containers) matching AVX2/NEON/Wasm SIMD, retiring Verus, mutants, and redundant harnesses.
- **Unverified trust-base & Rust toolchain plumbing:** keep the small trusted certificate-checking kernel (`snek_runner` backed by `snek_key..snek_standing`, plus `ffi_runtime` and pure runtime helpers) isolated and proved in native Rattle, self-host the entire `snek` CLI/IR/lowering/codegen/TV/FFI/release/fuzzing toolchain in native Rattle backed by SMT validation, differential fuzzing, and stage-1 == stage-2 bootstrap checks (`quest/m24/`), and retire duplicate layers (duplicate Rust deciders, and generated `.rt` FFI boilerplate whenever direct `mir2llvm` + `mir2llvm-tv` trampolines beat it).

## Bold bets

- **Own `kixel-ai/rattle` without artificial ceilings:** Upstream (`3237c149`) is frozen. Self-compile natively on x86-64/ARM64 Linux and macOS (zero `bwrap`/Nix for trusted builds), and aggressively fix language, stdlib, prover, and AnTT limits in our fork whenever they pay off — proving 32-bit `core`/`alloc`, exporting authenticated MIR + proved optimization metadata, and speeding up AnTT (the old `asm fn` crate ceiling in `kixel-ai/rattle#12` was resolved in `rattle#20`).
- **One clean backend per target, fewest intermediates:**
  - *x86-64 Linux servers:* Keep Rattle's verified `x86-model` backend as the verified default (self-hosting, Landlock, verified syscalls, OOM-abort freedom, zero Rust on the hot path), with an explicit opt-in hosted `mir2llvm` path (planned in `quest/m21/`, `kixel-ai/rattle#27`) for fork-added hardware ops and unmodeled syscalls (`io_uring`, `SCM_RIGHTS`, `std::process`) until `x86-model` or LLVM verification converges.
  - *FFI & non-x86-64 hosts:* `mir2llvm` straight to LLVM, skipping `rustc` (and C for Python/Kotlin/Node) with typed Rattle contracts, zero hidden copies, and link/load-time ABI handshakes.
  - *Web:* `snek js` compiles straight via `mir2llvm -> wasm32` into one shared module per app over zero-copy WebTransport/WebCodecs/WebGPU.
  - *Rust & `crates.io`:* `mir2rs` emits unchecked `unsafe` Rust on 64-bit (checked once at boundaries via newtypes; checked-overflow fallback on 32-bit until 32-bit stdlib proofs land) with zero-`build-dep` `.rs` materialization.
- **Prove as much as possible; make mistakes inconsequential:** Spend compute freely on verification and wall-clock speed, never pinch safety. Keep **Proven** (Rattle MIR + `Allows.antt` + `Guarantee.antt`), **SMT-validated** (`mir2llvm-tv` pre-`opt` across all permanent crates, 64-bit targets, `wasm32`, multi-CGU splits, and C/web wrappers), and **Tested** (continuous multi-tier differential fuzzing across MIR/Rattle/FFI, ASan/UBSan/Miri, release proof canaries) strictly separated and mechanically enforced. Turn every prose invariant into a proof, typestate, or fail-closed gate.
- **Rethink code for Rattle:** Kill `Arc<Mutex<T>>` soup and brittle `async` Rust via single-owner sans-IO engines, linear obligations (sealing keys, wake tickets), lock-free rings, `specs/Allows.antt` confinement, and native-Rattle `klaw` liveness.
- **Constantly prune & rewrite:** Graduate shadow ports out to owning repos and delete them (`rattle/`, `parity/`, `generated/`, `ffi/`) aggressively. Replace weak foundations (raw-text IR patching, hand-maintained 2,000-line gate globs) with clean rewrites rather than bolting on patches.
- **LLM-first & wall-clock-first:** Expose Rattle types across bindings (zero hidden copies); optimize for parallel wall-clock iteration speed and machine-readable diagnostics (`--json`); benchmark native Rattle apart from LLVM/`rustc`.

## Anti-goals

- **No shadow monorepo:** Owning repos (`moq`, `kodecs`, etc.) own their `.rt` crates directly; no new shadow ports here, and delete graduated/dead ports and `parity/` immediately.
- **No Rust dialect, `rt2rs`, or human-readable generated output:** Native `.rt` → MIR only.
- **No second verified CPU model inside Rattle:** Use `mir2llvm` + `mir2llvm-tv` + continuous differential fuzzing off x86-64 instead of maintaining a verified ARM64 ISA model.
- **No unpulled targets or compatibility shims:** Ship only targets with active consumers (park `mir2wgsl`/`mir2ebpf` until pulled; delete dropped backends completely).
- **No hiding slow proofs behind committed MIR:** Fix compiler, AnTT, and cache speed so CI proves directly.
