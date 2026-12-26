# [XL] Build an experimental native x86-64 Rattle QUIC relay

## Goal

Assemble an experimental x86-64 Linux Rattle-native relay binary combining `kuic`, `moq_track`, `moq_route`, `moq_auth`, `moq-lite` sessions/announcements/control, `native_ffi` (`rustls`/`rind`/batched UDP), Landlock sandboxing, and `specs/Allows.antt` OOM-abort freedom on Rattle's allocations so a stock `moq` client can publish and watch a live track through it, and measure its instructions per frame against `moq-relay`.

This is an experimental benchmark binary; adopting it as a shipping backend outside `mir2rs` remains a separate maintainer decision.

## Plan

- **Architecture:** build on [`rattle/native_relay`](/rattle/native_relay), [`rattle/native_ffi`](/rattle/native_ffi), and the completed `kuic` and `moq-net` crates ([`kuic_endpoint`](/README.md#an-endpoint-for-rust), `moq_track`, `moq_route`, `moq_auth`, `moq_session`, `moq-lite` announcements and control). Keep TLS/AEAD (`rustls`/`rind`) and batched UDP (`sendmmsg`/`recvmmsg`/GSO) across the small audited `native_ffi` seam. Note pinned Rattle (`3237c149`) refuses `asm fn` inside foreign-code `conditional_verdict`s (`compiler/cli/rattle/src/proofs.rt:582`), so keep `asm fn` out of the native relay's Rattle crates.
- **Prove** (covering the MIR, with the foreign `rustls`/`rind`/UDP axioms listed explicitly in `.verdict.axioms`):
  - `#![never_panics]` across the relay event loop and protocol cores.
  - **OOM-abort freedom on Rattle allocations (`specs/Allows.antt`):** ban `heap_aborts` (`fallible_allocations` / `no_more`) in the Rattle worker/relay hot path so Rattle-side memory pressure sheds load cleanly. `VecDeque` and `HashMap` have no fallible form, so [their users](/rattle/GUIDE.md#memory) in the hot path have to change first, or stay out of the ban. Explicitly exclude foreign TLS flight allocations (`rattle/native_ffi/native_ffi.verdict.axioms` documents that foreign TLS writes can still abort on OOM).
  - **Confinement & Landlock:** narrow syscall allowlist on workers plus `std::os::linux` Landlock ([`rattle/lockdown`](/rattle/lockdown), as [`native_relay`](/rattle/native_relay/src/relay.rt) uses it) proven to engage before accepting peer packets; use `timerfd` and `std::signal::Signals` for timers and graceful drain.
  - Seal with [`SealingKey`](/README.md#the-key-that-seals), whose nonces never repeat.
- **Verify & measure:**
  - Interoperate end-to-end with a stock `moq` client publishing and subscribing over QUIC/WebTransport.
  - Measure instructions per frame and throughput on `moq`'s `chat` benchmark against `moq-relay` (~150k instructions/frame today) and against the same cores compiled via `mir2rs` + `rustc`, with native PGO/LTO findings from [the guide](/rattle/GUIDE.md#native-builds).
  - State clearly what is proven (MIR + syscall allowlist modulo foreign axioms) and what is only tested (foreign `rustls`/`rind`/UDP axioms, interop, performance).


Decided 2026-12-26 (maintainer, /quest-run): ✅ split the missing native QUIC prerequisites into [/quest/m16/native-kuic-provider-bridge](/quest/m16/native-kuic-provider-bridge.md) and [/quest/m16/native-quic-stream-session-adapter](/quest/m16/native-quic-stream-session-adapter.md) before attempting this XL assembly. The provider bridge owns Initial HKDF, Retry/token Keeper behavior, provider entry lifetimes, and native QUIC crypto/session ownership. The stream-session adapter owns real QUIC stream/datagram ownership and stock MoQ session negotiation. Rejected: starting the relay with zero Initial keys or stand-in `Session`/`Keeper` behavior, and reusing `native_relay`'s private length/kind framing as stock QUIC wire format.

Parked: parked/m16/native-quic-relay @ c59ce96b3ce60f5f635f40bfd8fe12b70a335352 (https://github.com/kixel-ai/rattle2/pull/429)

## Required

- [/quest/m16/native-kuic-provider-bridge](/quest/m16/native-kuic-provider-bridge.md)
- [/quest/m16/native-quic-stream-session-adapter](/quest/m16/native-quic-stream-session-adapter.md)

## Related

- [Pure-Rattle fallible_collections crate (FallibleDeque and seeded FallibleMap)](/quest/m16/fallible-collections.md) - replaces `VecDeque`/`HashMap` on hot paths for full `fallible_allocations` OOM-abort freedom without forking Rattle
- [What to do about memory](/rattle/GUIDE.md) - says who bounds what a peer grows, and how to rule out an abort

## Hosts

- linux - Rattle native binaries and `std::os::linux` only run on x86-64 Linux
- x86_64
