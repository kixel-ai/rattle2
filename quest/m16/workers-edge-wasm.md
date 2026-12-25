# [M] Cloudflare Workers edge control-plane WASM package

## Goal

Package the proven MoQ edge control-plane cores (`moq_auth`, `moq_msf`, `moq_json`, `moq_wire`) as a `wasm32-unknown-unknown` (`mir2rs` + `wasm-opt -Oz`) Cloudflare Workers module with thin TypeScript and WebCrypto (`crypto.subtle`) JWT verification glue, verified for 100% oracle parity, bounded linear memory, cold-start latency, and per-request CPU inside local `workerd` so `moq.pro` can run proven edge auth, catalog validation, and JSON/wire logic with zero native deploys.

Non-goals: running a QUIC/UDP media relay inside Cloudflare Workers (blocked by Cloudflare Spectrum single-port/per-GB pricing, lack of outbound UDP for `moq_route` clustering, lack of raw AES-ECB/TLS-1.3 in `SubtleCrypto`, and the 128 MB Durable Object fanout ceiling — native relays stay in [`native-quic-relay.md`](/quest/m16/native-quic-relay.md)); replacing `snek js` for browser packages ([moq-dev/moq#13782](https://github.com/moq-dev/moq/issues/13782)); or moving `moq.pro`-specific business logic (`billing_core`) into `rattle2` ([moq-dev/moq.pro#7523](https://github.com/moq-dev/moq.pro/issues/7523)).

## Plan

Decided 2026-12-25 (following the `edge-v8-bench` `workerd` 2026-11-23 throwaway spike): ✅ adopt a hybrid V8 strategy — ship `mir2rs`-WASM (`wasm-opt -Oz`) for multi-crate Cloudflare Workers edge bundles while keeping `mir2js` for browser / tiny-leaf bundles (rejected: switching all browser large cores off `mir2js` before `mir2wasmgc-spike` finishes; staying `mir2js`-only for Workers despite 2.8–4.8× larger bundles, 2.45× slower 4-core cold starts, and 3.5–15.7× slower CPU).

Observed `workerd` 2026-11-23 spike baseline (`mir2rs`-WASM vs. PR #272 `mir2js`):
- **4-core Worker (`moq_auth` + `moq_wire` + `moq_json` + `moq_msf`):** `259.6 KB` raw / `102.9 KB` gzip (`0.39%` of Cloudflare's 64 MiB uncompressed limit) vs. `1,246.9 KB` raw / `319.6 KB` gzip (`4.8×` smaller raw, `3.1×` smaller gzipped).
- **Single-crate `moq_auth` Worker:** `71.4 KB` raw / `30.0 KB` gzip vs. `197.4 KB` raw / `55.3 KB` gzip (`2.76×` smaller raw).
- **Cold start (first `/auth` HTTP 200):** `18.9 ms` (1 core) → `19.8 ms` (4 cores, `+0.9 ms`) vs. `28.4 ms` → `48.6 ms` (`+20.2 ms`).
- **Active CPU:** `moq_auth` `7.2 µs` (`5.6×` faster), `moq_wire` `1.0–2.4 µs` (`10.6–12.3×`), `moq_json` `1.5 µs` (`15.7×`), `moq_msf` `7.1 µs` (`3.5×`); end-to-end WebCrypto Ed25519 JWT verify + `moq_auth` `42.3 µs` (`1.98×` faster).
- **Memory:** WASM linear memory flat at `1,152 KiB` with `0 B` growth across `200,000` calls (`103.5 MB` process RSS vs. `229.1 MB` unpatched / `153.1 MB` patched `mir2js`).

- **WASM cdylib crate & explicit JS/TS edge glue:**
  - Build a dedicated `edge-wasm` workspace crate compiling `generated/{moq_auth,moq_msf,moq_json,moq_wire}` for `wasm32-unknown-unknown` with `opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, post-processed by `binaryen`'s `wasm-opt -Oz`. If [`retire-moq-auth.md`](/quest/m14/retire-moq-auth.md) lands first (or once `moq_auth` graduates into `moq-dev/moq`), source `moq_auth` and its oracle from the pinned external `moq-dev/moq` dependency instead of `generated/moq_auth`.
  - Keep copies across the linear-memory boundary explicit in a minimal TypeScript module (~6 KB minified) using standard Cloudflare ES-module WASM imports (`import mod from "./edge.wasm"`), pairing `crypto.subtle` (BoringSSL constant-time Ed25519/ES256/HMAC JWT signature verification) with proven `moq_auth` scope confinement and lease checks, plus `moq_msf` catalog validation, `moq_json` snapshot/merge-patch, and `moq_wire` message codecs.
  - Ensure every exported request entry point frees all temporary allocations before returning so `memory.buffer.byteLength` stays flat across long-lived isolate lifetimes.
- **Automated `workerd` parity & benchmark harness:**
  - Add a reproducible local `workerd` harness (via Nix `pkgs.wrangler`'s bundled `workerd` and `pkgs.binaryen`) running:
    1. Differential parity inside `workerd` against all recorded oracles (`moq_auth` calls + `claims`/`lease`/`text` + `moq.txt`, `moq_wire` `lite`/`ietf`, `moq_json` `frames`/`window`, `moq_msf` `inits`/`tracks` — `18,265+` cases) plus negative-control WebCrypto invalid-signature and over-scoped-token rejections.
    2. Memory-stability check confirming `0 B` WASM linear-memory growth after warmup across thousands of sequential requests.
    3. Rerunnable benchmark script reporting raw/gzip size, cold-start ms, per-call µs, and RSS.
- **Trust boundary & docs:**
  - Document in [`README.md`](/README.md) that Rattle proves each crate's 64-bit MIR (keeping `.strict` arithmetic checked on 32-bit `wasm32` unless a `verdict32` certificate exists), while `mir2rs`, `rustc`, `wasm-opt`, the TS/WebCrypto glue, and `workerd`/V8 are tested.

## Related

- [Retire moq_auth shadow port after moq graduation](/quest/m14/retire-moq-auth.md) - coordinates moving `edge-wasm`'s `moq_auth` dependency and oracle to the pinned external `moq-dev/moq` crate once graduation lands
- [Opt-in unchecked 32-bit arithmetic in mir2rs for verdict32-verified crates](/quest/m12/verdict32/mir2rs-unchecked-32bit.md) - optional ~1/6 WASM size reduction once `verdict32` certifies these crates
- [Native mir2llvm --target wasm32 backend for codecs](/quest/m13/llvm-wasm32.md) - potential future Rust-free `wasm32` lowering once non-codec crates are supported
- [Fix mir2js UTF-8 singleton leak and enable moq_json and moq_msf](/quest/m14/mir2js-runtime-and-edge-crates.md) - sibling browser-side `mir2js` improvements from the same spike
- [moq-dev/moq.pro#7523](https://github.com/moq-dev/moq.pro/issues/7523) - tracks `moq.pro`-specific verified cores (`billing_core`/`auth_core`) in `moq.pro`, separate from these shared MoQ edge crates
