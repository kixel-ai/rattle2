# [S] Run empirical Rattle porting trial on sans-IO moq-auth

## Goal

Run an empirical Rattle + `just migrate` trial audit on sans-IO `moq-auth` (`claims`, `grant`, `path`, `wire`, `rate`, `lease` — keeping `axum`, `reqwest`, and `jsonwebtoken` in thin Rust) and document blockers, a `#![never_panics]` proof-obligation census, and an authorization-invariant proof plan (building on [`rattle/paths`](/rattle/paths)) in `rattle/AUTH_PORTING.md`.

## Plan

- Pin a `moq-auth` snapshot and run its sans-IO modules (`claims`, `grant`, `path`, `wire`, `rate`, `lease`) through the pinned Rattle compiler inside [`rattle/sandbox.sh`](/rattle/sandbox.sh) (`--offline`) and through `just migrate`, recording exact language, stdlib, and proc-macro blockers.
- Settle the thin-Rust boundary keeping HTTP/JWT/network crates (`axum`, `reqwest`, `jsonwebtoken`, `serde`) outside Rattle while keeping token claim validation, path prefix matching, grant attenuation, wire decoding, rate limiting, and lease accounting inside native Rattle.
- Produce a `#![never_panics]` proof-obligation census (calibrated by compiling and running `rattle theorem` on a representative native `.rt` slice) plus a panic audit of untrusted token/claim inputs.
- Sketch the authorization-invariant proof plan building on `rattle/paths` (path prefix confinement, no privilege escalation across grant delegation/attenuation, lease expiry bounds) and write the report to `rattle/AUTH_PORTING.md`.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
