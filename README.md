# rattle2

Experiments that take [Rattle](https://github.com/anthropics/rattle)'s proven MIR to other platforms and languages, through Rust.

Rattle proves a program, but only compiles it for x86-64 Linux. Its MIR is small and structured, so [`mir2rs`](mir2rs) translates it to `unsafe` Rust, which `rustc` takes to any platform, and [`snek ffi`](docs/snek-ffi.md#other-languages-without-rust2) and [rust2](https://github.com/kixel-ai/rust2) to other languages. Around that it writes a safe API, or refuses.

[`boundary`'s `hash`](rattle/boundary/src/owned.rt) is Rattle, and so is what CPython calls to get to it, with [no Rust between](docs/snek-ffi.md#python):

```python
import boundary
boundary.hash(boundary.Bytes.view(b"rattle"))  # 9569401199
```

**A real library is proven too.** [`rattle/kongest`](rattle/kongest) is [moq](https://github.com/moq-dev/moq)'s congestion control, BBR3, CUBIC, their pacers and delivery rates, [ported to Rattle](rattle/kongest/README.md#kongest). The [QUIC connection](rattle/kuic_connection/README.md) and [WebRTC rate controller](rattle/webrtc_rate) use it internally. moq's [message codecs](rattle/moq_wire/README.md#wire-codecs) and [media parsers](rattle/moq_mux_core/README.md#media-parsers) are ported too: no bytes from a peer make them panic, read out of bounds or run forever. So are kodecs' [H.264 parser and Opus's range decoder](rattle/kodecs_h264/README.md#h264-and-opus) and [H.265 and RTMP parsers](rattle/kodecs_h265/README.md#kodecs-parsers), and moq's [authorization decisions](rattle/moq_auth/README.md#authorization): a token never grants more than its key's scope.

This is an unofficial experiment, not affiliated with Anthropic. Plans are in [quest/](quest/README.md).

**[What is proven and what is only tested](docs/catalog.md)** lists the claims and their assumptions.

## Quickstart

```bash
nix develop --command just ci   # every check, which on x86-64 Linux proves with Rattle what changed
just toolchain                  # get the pinned Rattle and its proven standard library, then bootstrap the runner
just check moq_wire             # try the proofs of a crate in seconds, which proves nothing
just prove moq_wire             # prove a crate and all below it
just rs spike                   # write the Rust that a crate's build makes to .tmp/generated/spike, to read it
just test slab                  # test the Rust of a crate on each target that this host runs
just docs                       # write docs/catalog.md and the index below, and check every link
```

Only x86-64 Linux runs Rattle. Any other host gets the MIR and tests the rest. [Proving a crate](docs/proving.md) and [the guide](rattle/GUIDE.md) say how to write one, and [Development](docs/development.md#development) has all commands.

Trusted proof steps run the pinned Rattle compiler in fresh relative staging directories with copied read-only inputs, fixed read-only links to the shared toolchain and a cleared environment. This prevents accidental relative reads and store mutation. It is not an OS mount namespace, so deliberate absolute host reads and network access are outside this boundary. Proofs need neither `bwrap` nor Nix `rattle-root`. [Our scripts](rattle/sandbox.sh) keep networkless `bwrap` for untrusted third-party corpora and a separate Nix environment for builds.

## Pages

<!-- index: `just docs` writes this -->
- **Topics:** [Developing rattle2](docs/development.md), [Straight to TypeScript](docs/mir2js.md), [Straight to LLVM](docs/mir2llvm.md), [mir2rs, from Rattle to Rust](docs/mir2rs.md), [Straight to WebAssembly GC](docs/mir2wasmgc.md), [Proving a crate](docs/proving.md), [Other languages](docs/rust2.md), [Kernels on vectors](docs/simd.md), [Other languages without rust2](docs/snek-ffi.md), [What is tested](docs/testing.md)
- **Crates:** [`aac_bits_spike`](rattle/aac_bits_spike/README.md), [`av1_sequence`](rattle/av1_sequence/README.md), [`c_abi`](rattle/c_abi/README.md), [`cancellation`](rattle/cancellation/README.md), [`comb`](rattle/comb/README.md), [`corpus`](rattle/corpus/README.md), [`cpython_bytes`](rattle/cpython_bytes/README.md), [`doorbell`](rattle/doorbell/README.md), [`fallible_collections`](rattle/fallible_collections/README.md), [`fanout`](rattle/fanout/README.md), [`ffi_runtime`](rattle/ffi_runtime/README.md), [`flate`](rattle/flate/README.md), [`h264_mc_spike`](rattle/h264_mc_spike/README.md), [`hls`](rattle/hls/README.md), [`hls_export`](rattle/hls_export/README.md), [`ietf_namespaces`](rattle/ietf_namespaces/README.md), [`ietf_publish`](rattle/ietf_publish/README.md), [`kodecs_h264`](rattle/kodecs_h264/README.md), [`kodecs_h265`](rattle/kodecs_h265/README.md), [`kongest`](rattle/kongest/README.md), [`kuic_base`](rattle/kuic_base/README.md), [`kuic_buffer`](rattle/kuic_buffer/README.md), [`kuic_conn`](rattle/kuic_conn/README.md), [`kuic_connection`](rattle/kuic_connection/README.md), [`kuic_endpoint`](rattle/kuic_endpoint/README.md), [`kuic_ids`](rattle/kuic_ids/README.md), [`kuic_keys`](rattle/kuic_keys/README.md), [`kuic_packets_in`](rattle/kuic_packets_in/README.md), [`kuic_packets_out`](rattle/kuic_packets_out/README.md), [`kuic_recovery`](rattle/kuic_recovery/README.md), [`kuic_seal`](rattle/kuic_seal/README.md), [`kuic_streams`](rattle/kuic_streams/README.md), [`kuic_wire`](rattle/kuic_wire/README.md), [`lock_free`](rattle/lock_free/README.md), [`lockdown`](rattle/lockdown/README.md), [`mir2wasm`](rattle/mir2wasm/README.md), [`moq_archive`](rattle/moq_archive/README.md), [`moq_auth`](rattle/moq_auth/README.md), [`moq_front`](rattle/moq_front/README.md), [`moq_ietf_session`](rattle/moq_ietf_session/README.md), [`moq_jitter`](rattle/moq_jitter/README.md), [`moq_json`](rattle/moq_json/README.md), [`moq_model`](rattle/moq_model/README.md), [`moq_msf`](rattle/moq_msf/README.md), [`moq_mux_core`](rattle/moq_mux_core/README.md), [`moq_mux_fmp4`](rattle/moq_mux_fmp4/README.md), [`moq_origin`](rattle/moq_origin/README.md), [`moq_priority`](rattle/moq_priority/README.md), [`moq_quic`](rattle/moq_quic/README.md), [`moq_reconnect`](rattle/moq_reconnect/README.md), [`moq_relay`](rattle/moq_relay/README.md), [`moq_route`](rattle/moq_route/README.md), [`moq_session`](rattle/moq_session/README.md), [`moq_track`](rattle/moq_track/README.md), [`moq_webrtc`](rattle/moq_webrtc/README.md), [`moq_wire`](rattle/moq_wire/README.md), [`native_ffi`](rattle/native_ffi/README.md), [`native_klaw_handoff`](rattle/native_klaw_handoff/README.md), [`native_klaw_lifecycle`](rattle/native_klaw_lifecycle/README.md), [`native_moq`](rattle/native_moq/README.md), [`native_relay`](rattle/native_relay/README.md), [`paths`](rattle/paths/README.md), [`qmux`](rattle/qmux/README.md), [`rangemap`](rattle/rangemap/README.md), [`rbsp`](rattle/rbsp/README.md), [`sha256`](rattle/sha256/README.md), [`slab`](rattle/slab/README.md), [`snek_ledger`](rattle/snek_ledger/README.md), [`snek_plan`](rattle/snek_plan/README.md), [`snek_runner`](rattle/snek_runner/README.md), [`snek_schedule`](rattle/snek_schedule/README.md), [`snek_standing`](rattle/snek_standing/README.md), [`stdlib32`](rattle/stdlib32/README.md), [`track_resume`](rattle/track_resume/README.md), [`varint`](rattle/varint/README.md), [`wait`](rattle/wait/README.md), [`worker`](rattle/worker/README.md)
<!-- /index -->

## What is proven, and what is only tested

**Rattle's proof ends at its MIR**, and is about a 64-bit `core` and `alloc`. Everything after that, `mir2rs`, `mir2llvm`, `mir2wasmgc`, the safe functions, the stand-ins, `rustc` and LLVM, is only tested, but for one step: SMT solvers [check what `mir2llvm` writes](docs/mir2llvm.md#each-function-against-its-mir) for ten crates against the MIR. On 32-bit machines there is no whole proof, so there arithmetic that Rattle proved can't overflow is still checked, and aborts if it does. [What stands in the way](rattle/stdlib32) is 31 functions of `core`, and that Rattle has no 32-bit host.
