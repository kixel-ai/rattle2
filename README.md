# snek

The LLM-first proving, compiler, FFI, web and release toolchain for native Rattle. `mir2llvm` compiles proven MIR directly to native libraries and WebAssembly, while `mir2rs` serves Rust callers without making Rust the source language.

Rattle's proofs cover 64-bit MIR (`std`'s OS syscall layer, whole-program verdicts, and Rattle's built-in verified machine-code backend `x86-model` target x86-64 Linux). Because that MIR is small and structured, `snek` runs Rattle proving natively on x86-64 Linux, ARM64 Linux, and ARM64 macOS and compiles portable 64-bit MIR across platforms without `rustc`: [`mir2llvm`](docs/mir2llvm.md) builds native libraries ([10 Linux, Apple, Android, and Windows targets](docs/mir2llvm.md#every-platform)), [hosted executables](docs/proving.md#executable-backends), and WebAssembly ([`snek js`](docs/mir2llvm.md#for-the-web), with runtime 32-bit overflow checks since Rattle's proof is 64-bit); [`snek ffi`](docs/snek-ffi.md#language-bindings) generates bindings for C, C++, Go, Swift, Python, Kotlin, and Node; and [`mir2rs`](docs/mir2rs.md) translates MIR to `unsafe` Rust with safe wrappers for Rust callers. Unsupported MIR is refused by name.

| Stage | Platforms | Verification tier |
|---|---|---|
| **Proving** (`snek prove`; fast trial via `snek check`) | x86-64 Linux, ARM64 Linux, ARM64 macOS ([ARM64 compilers built by `mir2llvm`](docs/proving.md#the-arm64-bundle)) | `snek prove` proves 64-bit MIR (Rattle/AnTT; whole-program verdicts/attestations and `std`'s OS layer remain tied to the 64-bit Linux model); `snek check` is a trial on the same hosts that proves nothing |
| **Compilation** (`mir2llvm`, `snek ffi`, `snek js`, `mir2rs`) | Native FFI libraries for Linux, macOS, Android, Windows (x64/ARM64) and iOS (ARM64 device & simulator); hosted executables on x86-64/ARM64 Linux & ARM64 macOS; `wasm32` (runtime 32-bit overflow checks; not covered by a 32-bit verdict); Rust crates via `mir2rs` | SMT-validates pre-`opt` LLVM IR for [covered crates/targets](docs/mir2llvm.md#each-function-against-its-mir); lowering, hosted runtime, `mir2rs`, and bindings are tested |
| **Rattle's built-in verified backend** (`x86-model`) | x86-64 Linux only (also `asm fn` and native `[foreign]` images) | Verified to x86-64 Linux machine code for pure Rattle programs (with compiler binary trusted); `[foreign]` images produce `conditional` MIR verdicts naming their axioms (linked executable, libc, and foreign code remain trusted) |

[`boundary`'s `hash`](rattle/boundary/src/owned.rt) is Rattle, and so is what CPython calls to get to it, with [no Rust between](docs/snek-ffi.md#python):

```python
import boundary
boundary.hash(boundary.Bytes.view(b"rattle"))  # 9569401199
```

**Proven production libraries** include [`rattle/kongest`](rattle/kongest) ([moq](https://github.com/moq-dev/moq)'s BBR3/CUBIC congestion control, used by the [QUIC connection](rattle/kuic_connection/README.md) and [WebRTC rate controller](rattle/webrtc_rate)), moq's [wire codecs](rattle/moq_wire/README.md#wire-codecs), [media parsers](rattle/moq_mux_core/README.md#media-parsers), and [authorization rules](rattle/moq_auth/README.md#authorization) (a token never grants more than its key's scope), plus kodecs' [H.264 parser](rattle/kodecs_h264/README.md#h264). Kodecs' [H.265 parser](https://github.com/moq-dev/kodecs/tree/main/rattle/kodecs_h265) and shared [`rbsp`](https://github.com/moq-dev/kodecs/tree/main/rattle/rbsp) bit reader started here and now live in kodecs, [pinned in `snek.toml`](snek.toml).

The website, <https://snek.kixel.me>, is in [`site/`](site/public/index.html). This is an unofficial experiment, not affiliated with Anthropic. Direction is in [VISION.md](VISION.md), plans in [quest/](quest/README.md), and every proven vs. tested claim in [docs/catalog.md](docs/catalog.md).

## Quickstart

```bash
nix develop --command just ci   # run diff-scoped gate checks (proves changed crates on x86-64/ARM64 Linux and ARM64 macOS)
nix develop --command just ci --all # run the full gate sweep
just toolchain                  # fetch pinned Rattle + proven stdlib, bootstrap native runner
just check moq_wire             # fast trial of proofs in seconds (proves nothing)
just prove moq_wire             # prove a crate and its dependencies
just rs spike                   # emit generated Rust to .tmp/generated/spike
just test slab                  # test generated Rust across runnable targets
just docs                       # regenerate docs/catalog.md + index below and check links
```

x86-64 Linux, ARM64 Linux and ARM64 macOS run Rattle ([the ARM64 compilers are built by `mir2llvm`](docs/proving.md#the-arm64-bundle)). Other hosts fetch the proven MIR by its committed hash (`just fetch`) and test the generated code. See [Proving a crate](docs/proving.md), [Writing native Rattle](rattle/GUIDE.md), and [Developing snek](docs/development.md#development) for all commands.

Trusted proof steps run the pinned compiler in fresh relative staging directories with read-only copies of declared inputs, fixed read-only toolchain links, and a cleared environment. This prevents accidental relative reads and store mutation; it is not an OS mount namespace (deliberate absolute host reads and network access are outside this boundary). Untrusted third-party corpora use networkless `bwrap` in [`rattle/sandbox.sh`](rattle/sandbox.sh).

## Where to read

- **Proving & CLI:** [Proving a crate](docs/proving.md) (`snek` commands, caching, `snek.toml`, ARM64 bundle, external crates, `snek release`)
- **Writing Rattle:** [Writing native Rattle](rattle/GUIDE.md) (primitives, memory, locks, performance patterns, pitfalls)
- **Backends:** [mir2rs](docs/mir2rs.md) (Rust), [mir2llvm](docs/mir2llvm.md) (native LLVM, `mir2llvm-tv`, debug info, `snek js` wasm32), [SIMD kernels](docs/simd.md)
- **Bindings:** [Language bindings](docs/snek-ffi.md) (C, C++, Go, Swift, Python, Kotlin, Node, packaging) and [WebAssembly and TypeScript](docs/rust2.md)
- **Verification & commands:** [What is tested](docs/testing.md), [Proven catalog](docs/catalog.md), [Developing snek](docs/development.md)

## Pages

<!-- index: `just docs` writes this -->
- **Topics:** [Developing snek](docs/development.md), [Direct `mir2llvm` FFI trampoline spike](docs/direct-mir2llvm-ffi-spike.md), [mir2llvm-ir spike report](docs/mir2llvm-ir-spike.md), [Straight to LLVM](docs/mir2llvm.md), [H.264 decode after the Rattle ports](docs/mir2rs-h264-decode.md), [mir2rs, from Rattle to Rust](docs/mir2rs.md), [Proving a crate](docs/proving.md), [Other languages](docs/rust2.md), [Kernels on vectors](docs/simd.md), [Language bindings](docs/snek-ffi.md), [What is tested](docs/testing.md)
- **Crates:** [`av1_sequence`](rattle/av1_sequence/README.md), [`bit_loops`](rattle/bit_loops/README.md), [`c_abi`](rattle/c_abi/README.md), [`cancellation`](rattle/cancellation/README.md), [`corpus`](rattle/corpus/README.md), [`courier`](rattle/courier/README.md), [`cpython_bytes`](rattle/cpython_bytes/README.md), [`doorbell`](rattle/doorbell/README.md), [`fanout`](rattle/fanout/README.md), [`ffi_runtime`](rattle/ffi_runtime/README.md), [`fir`](rattle/fir/README.md), [`flate`](rattle/flate/README.md), [`ietf_namespaces`](rattle/ietf_namespaces/README.md), [`ietf_publish`](rattle/ietf_publish/README.md), [`klaw`](rattle/klaw/README.md), [`kodecs_h264`](rattle/kodecs_h264/README.md), [`kongest`](rattle/kongest/README.md), [`kuic_base`](rattle/kuic_base/README.md), [`kuic_buffer`](rattle/kuic_buffer/README.md), [`kuic_conn`](rattle/kuic_conn/README.md), [`kuic_connection`](rattle/kuic_connection/README.md), [`kuic_endpoint`](rattle/kuic_endpoint/README.md), [`kuic_ids`](rattle/kuic_ids/README.md), [`kuic_keys`](rattle/kuic_keys/README.md), [`kuic_packets_in`](rattle/kuic_packets_in/README.md), [`kuic_packets_out`](rattle/kuic_packets_out/README.md), [`kuic_recovery`](rattle/kuic_recovery/README.md), [`kuic_seal`](rattle/kuic_seal/README.md), [`kuic_streams`](rattle/kuic_streams/README.md), [`kuic_wire`](rattle/kuic_wire/README.md), [`lock_free`](rattle/lock_free/README.md), [`lockdown`](rattle/lockdown/README.md), [`loudness`](rattle/loudness/README.md), [`mir2llvm_wasm_rt`](rattle/mir2llvm_wasm_rt/README.md), [`mir2llvm_wide`](rattle/mir2llvm_wide/README.md), [`mir2rs_portability`](rattle/mir2rs_portability/README.md), [`moq_archive`](rattle/moq_archive/README.md), [`moq_auth`](rattle/moq_auth/README.md), [`moq_front`](rattle/moq_front/README.md), [`moq_ietf_session`](rattle/moq_ietf_session/README.md), [`moq_jitter`](rattle/moq_jitter/README.md), [`moq_json`](rattle/moq_json/README.md), [`moq_model`](rattle/moq_model/README.md), [`moq_msf`](rattle/moq_msf/README.md), [`moq_mux_core`](rattle/moq_mux_core/README.md), [`moq_mux_fmp4`](rattle/moq_mux_fmp4/README.md), [`moq_origin`](rattle/moq_origin/README.md), [`moq_priority`](rattle/moq_priority/README.md), [`moq_quic`](rattle/moq_quic/README.md), [`moq_reconnect`](rattle/moq_reconnect/README.md), [`moq_relay`](rattle/moq_relay/README.md), [`moq_route`](rattle/moq_route/README.md), [`moq_session`](rattle/moq_session/README.md), [`moq_track`](rattle/moq_track/README.md), [`moq_webrtc`](rattle/moq_webrtc/README.md), [`moq_wire`](rattle/moq_wire/README.md), [`native_ffi`](rattle/native_ffi/README.md), [`native_klaw_handoff`](rattle/native_klaw_handoff/README.md), [`native_klaw_lifecycle`](rattle/native_klaw_lifecycle/README.md), [`native_moq`](rattle/native_moq/README.md), [`native_relay`](rattle/native_relay/README.md), [`qmux`](rattle/qmux/README.md), [`rattle_fixtures`](rattle/rattle_fixtures/README.md), [`rattle_ir`](rattle/rattle_ir/README.md), [`sha256`](rattle/sha256/README.md), [`slab`](rattle/slab/README.md), [`snek_archive`](rattle/snek_archive/README.md), [`snek_json`](rattle/snek_json/README.md), [`snek_ledger`](rattle/snek_ledger/README.md), [`snek_plan`](rattle/snek_plan/README.md), [`snek_runner`](rattle/snek_runner/README.md), [`snek_schedule`](rattle/snek_schedule/README.md), [`snek_standing`](rattle/snek_standing/README.md), [`snek_toml`](rattle/snek_toml/README.md), [`snek_zstd`](rattle/snek_zstd/README.md), [`track_resume`](rattle/track_resume/README.md), [`varint`](rattle/varint/README.md), [`views`](rattle/views/README.md), [`wait`](rattle/wait/README.md), [`worker`](rattle/worker/README.md)
<!-- /index -->

## What is proven, and what is only tested

**Rattle's proof ends at its MIR**, and is about a 64-bit `core` and `alloc`. Everything after that, `mir2rs`, `mir2llvm`, the safe functions, the stand-ins, `rustc` and LLVM, is only tested, but for one step: SMT solvers [check what `mir2llvm` writes](docs/mir2llvm.md#each-function-against-its-mir) against the MIR before LLVM optimizes it, for reachable functions in the covered native, wasm32, SIMD and split builds. On 32-bit machines there is no whole proof, so there arithmetic that Rattle proved can't overflow is still checked, and aborts if it does. [What stands in the way](docs/proving.md#the-standard-library-at-32-bits) is 31 functions of `core`, and that Rattle has no 32-bit host.
