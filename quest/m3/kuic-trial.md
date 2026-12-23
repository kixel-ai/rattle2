# [M] Run empirical Rattle porting trial on sans-IO kuic

## Goal

Run an empirical Rattle + `just migrate` trial audit on sans-IO `kuic` (mirroring [`rattle/PORTING.md`](/rattle/PORTING.md)) and document language/stdlib blockers, the crypto/`rustls` boundary, a crate split under AnTT's 3,000-function ceiling, a `#![never_panics]` proof-obligation census, and priority security-proof targets in `rattle/KUIC_PORTING.md`.

## Plan

- Pin a `kuic` snapshot and run all sans-IO source files through the pinned Rattle compiler inside [`rattle/sandbox.sh`](/rattle/sandbox.sh) (`--offline`) and through `just migrate`, recording exact compiler/borrowck/stdlib blockers and proc-macro dispositions.
- Map external dependencies and settle the thin-Rust boundary for crypto/`rustls` (AEAD, header protection, TLS handshake, CSPRNG) vs pure sans-IO QUIC state and packet/frame logic.
- Measure function counts per module and design a bottom-up crate split that stays safely under AnTT's ~3,000-function ceiling.
- Produce a static `#![never_panics]` proof-obligation census (calibrated by compiling and running `rattle theorem` on a representative native `.rt` slice) plus a panic audit of wire-facing paths.
- Identify priority security-proof targets (`assembler`, `range_set`, `send_buffer`, `spaces`, and packet/frame parsing) and write the complete report to `rattle/KUIC_PORTING.md`, clearly distinguishing what was empirically compiled/proved vs audited.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
