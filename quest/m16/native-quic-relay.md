# [XL] Build an experimental native x86-64 Rattle QUIC relay

## Goal

Assemble an experimental x86-64 Linux Rattle-native relay binary combining `kuic`, `moq_track`, `moq_route`, `moq_auth`, `moq-lite` sessions/announcements/control, `native_ffi` (`rustls`/`rind`/batched UDP), Landlock sandboxing, and `specs/Allows.antt` OOM-abort freedom on Rattle's allocations so a stock `moq` client can publish and watch a live track through it, and measure its instructions per frame against `moq-relay`.

This is an experimental benchmark binary; adopting it as a shipping backend outside `mir2rs` remains a separate maintainer decision.

## Plan

- **Architecture:** build on [`rattle/native_relay`](/rattle/native_relay), [`rattle/native_ffi`](/rattle/native_ffi), and the completed `kuic` and `moq-net` crates (`kuic-endpoint`, `moq_track`, `moq_route`, `moq_auth`, `moq_session`, `moq-lite` announcements and control). Keep TLS/AEAD (`rustls`/`rind`) and batched UDP (`sendmmsg`/`recvmmsg`/GSO) across the small audited `native_ffi` seam.
- **Prove** (covering the MIR, with the foreign `rustls`/`rind`/UDP axioms listed explicitly in `.verdict.axioms`):
  - `#![never_panics]` across the relay event loop and protocol cores.
  - **OOM-abort freedom on Rattle allocations (`specs/Allows.antt`):** ban `heap_aborts` (`fallible_allocations` / `no_more`) in the Rattle worker/relay hot path so Rattle-side memory pressure sheds load cleanly; explicitly exclude foreign TLS flight allocations (`rattle/native_ffi/native_ffi.verdict.axioms` documents that foreign TLS writes can still abort on OOM).
  - **Confinement & Landlock:** narrow syscall allowlist on workers plus `std::os::linux` Landlock (`landlock_restrict_self` + `prctl_set_no_new_privs`) verified to engage before accepting peer packets; use `timerfd` and `std::signal::Signals` for timers and graceful drain.
  - Adopt [linear packet sealing keys](/quest/m16/linear-packet-keys.md) if landed.
- **Verify & measure:**
  - Interoperate end-to-end with a stock `moq` client publishing and subscribing over QUIC/WebTransport.
  - Measure instructions per frame and throughput on `moq`'s `chat` benchmark against `moq-relay` (~150k instructions/frame today) and against the same cores compiled via `mir2rs` + `rustc`, with native PGO/LTO findings from [m15](/quest/m15/prover-dialect-and-pgo.md).
  - State clearly what is proven (MIR + syscall allowlist modulo foreign axioms) and what is only tested (foreign `rustls`/`rind`/UDP axioms, interop, performance).

## Required

- [Port and prove kuic's endpoint](/quest/m10/kuic-endpoint.md) - completes the sans-IO QUIC stack
- [Spike moq-lite's session as a proven state machine](/quest/m11/moq-sessions-sansio-spike.md) - provides the sans-IO track session loop
- [Port moq-lite's announcements as proven steps on the route layer](/quest/m11/moq-lite-announcements.md) - receives publisher announcements and routes subscribers to them
- [Port moq-lite's tokens, probes, bandwidth and GOAWAY as proven steps](/quest/m11/moq-lite-control.md) - handles session start, auth tokens, stream acceptance, and GOAWAY

## Related

- [Stop quiet tracks from starving a worker's slab store](/quest/m9/worker-quiet-tracks.md) - prevents slab starvation under hostile publishers
- [Prove QUIC packet sealing keys never reuse a (path, packet number) nonce](/quest/m16/linear-packet-keys.md) - strengthens QUIC key safety
- [Investigate OOM-abort freedom and Rattle allocators](/quest/m15/oom-freedom-and-allocators.md) - informs `Allows.antt` + fallible allocator patterns
- [Investigate Landlock, vectored IO, Signals, Logged FS and DNS](/quest/m15/linux-syscalls-and-sandboxing.md) - informs Landlock, `timerfd`, and `Signals` wiring

## Hosts

- linux - Rattle native binaries and `std::os::linux` only run on x86-64 Linux
- x86_64
