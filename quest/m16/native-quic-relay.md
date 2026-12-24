# [XL] Build a native x86-64 Rattle QUIC relay

## Goal

Assemble a single x86-64 Linux Rattle-native relay binary combining `kuic`, `moq_track`, `moq_route`, `moq_auth`, `native_ffi` (`rustls`/`rind`/batched UDP), Landlock sandboxing, and `specs/Allows.antt` OOM-abort freedom so a stock `moq` client can publish and watch a live track through it, and measure its instructions per frame against `moq-relay`.

## Plan

- **Architecture:** build on [`rattle/native_relay`](/rattle/native_relay), [`rattle/native_ffi`](/rattle/native_ffi), and the completed `kuic` and `moq-net` crates (`kuic-endpoint`, `moq_track`, `moq_route`, `moq_auth`, `moq_session`). Keep TLS/AEAD (`rustls`/`rind`) and batched UDP (`sendmmsg`/`recvmmsg`/GSO) across the small audited `native_ffi` seam.
- **Prove** (covering the MIR, with the foreign `rustls`/`rind`/UDP axioms listed explicitly in `.verdict.axioms`):
  - `#![never_panics]` across the relay event loop and protocol cores.
  - **OOM-abort freedom (`specs/Allows.antt`):** ban `heap_aborts` (`fallible_allocations` / `no_more`) in the worker/relay hot path so memory pressure sheds load instead of aborting the process.
  - **Confinement & Landlock:** narrow syscall allowlist on workers plus `std::os::linux` Landlock (`landlock_restrict_self` + `prctl_set_no_new_privs`) verified to engage before accepting peer packets; use `timerfd` and `std::signal::Signals` for timers and graceful drain.
  - Adopt [linear packet sealing keys](/quest/m16/linear-packet-keys.md) if landed.
- **Verify & measure:**
  - Interoperate end-to-end with a stock `moq` client publishing and subscribing over QUIC/WebTransport.
  - Measure instructions per frame and throughput on `moq`'s `chat` benchmark against `moq-relay` (~150k instructions/frame today) and against the same cores compiled via `mir2rs` + `rustc`, with native PGO/LTO findings from [m15](/quest/m15/prover-dialect-and-pgo.md).
  - State clearly what is proven (MIR + syscall allowlist modulo foreign axioms) and what is only tested (foreign `rustls`/`rind`/UDP axioms, interop, performance).

## Required

- [Port and prove kuic's endpoint](/quest/m10/kuic-endpoint.md) - completes the sans-IO QUIC stack
- [Spike moq-lite's session as a proven state machine](/quest/m11/moq-sessions-sansio-spike.md) - provides the sans-IO MoQ session loop

## Related

- [Stop quiet tracks from starving a worker's slab store](/quest/m9/worker-quiet-tracks.md) - prevents slab starvation under hostile publishers
- [Prove QUIC packet sealing keys never reuse a packet number](/quest/m16/linear-packet-keys.md) - strengthens QUIC key safety
- [Investigate OOM-abort freedom and Rattle allocators](/quest/m15/oom-freedom-and-allocators.md) - informs `Allows.antt` + fallible allocator patterns
- [Investigate Landlock, vectored IO, Signals, Logged FS and DNS](/quest/m15/linux-syscalls-and-sandboxing.md) - informs Landlock, `timerfd`, and `Signals` wiring

## Hosts

- linux - Rattle native binaries and `std::os::linux` only run on x86-64 Linux
- x86_64
