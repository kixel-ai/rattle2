# rattle2 questline

## Goal

Make `rattle2` the painless toolchain (non-Bazel driver, pre-checked stdlib bundle, Ubuntu sandbox) and single `MIR -> unsafe Rust` backend (`mir2rs`) to migrate MoQ to native Rattle crate-by-crate, replacing [rust2](https://github.com/kixel-ai/rust2) in stages.

**We want to be Rattle-native eventually. Any Rust tools, `mir2rs` and `snek` included, are for bootstrapping.** If Rattle is too slow to use in CI, we fix it, rather than hiding behind committed MIR indefinitely.

Non-goals: readable generated Rust, a source-text `rt2rs` translator, adding language features to Rattle, or a big-bang rewrite.

## Plan

- **m0** was a spike through C. Its successor `mir2rs` works, as the [README](/README.md) shows.
- **m1** built the local toolchain (`just prove` and `just migrate`, see the [README](/README.md)) and [dropped a performance fork of Rattle](/README.md#why-we-dont-fork-rattle) that made no proof faster. It ships `kongest` and the Opus comb filter through `mir2rs`, proves that MoQ's two path parsers agree, and audits sans-IO `moq-net` / `kixel-net`.
- **m2** built the [native Rattle `Wait` core](/README.md#waiting), whose design `kio` is to adopt while the crate stays here as a reference, and [ported moq's wire codecs](/README.md#wire-codecs): `kixel-net-core` (`path`/`identity`/`node`/`rate`) and the sans-IO part of `moq-net` below its `route`.
- **m3** upgrades `mir2rs` (codegen performance, 32-bit/`armv7` support, data-carrying enums, `CopyWrapper` slices, and zero-copy `Vec<u8>`), optimizes and re-evaluates `kongest` against `moq`'s oracle, [ported moq's route layer](/README.md#routes), [ported and proved Stage 4](/README.md#groups-and-frames) of [`rattle/PORTING.md`](/rattle/PORTING.md) (`rangemap`, single-owner `StreamSlab`/`SliceRef`, and `moq-model-data`) as sans-IO single-owner (`&mut self`) native Rattle crates behind Rust's `moq-tokio`/`moq-uring` runtimes and `moq`'s `0.23` `rust2-ffi`/`rust2-wasm` FFI/JS layers, and runs empirical trials on `kuic` and `moq-auth`.
- **m4** removes the overnight parallel-work and multi-language bottlenecks in `mir2rs` and `just migrate`: generating Rust at build time instead of committing multi-megabyte `mir.rs` files, deduplicating generic MIR functions to shrink WASM bundles, exporting plain `pub`-field value structs and slice-capable `[stand-ins]` for `rust2-ffi` (Rust, Web/Node/RN TypeScript, and C/C++/Swift/Kotlin/Python/Go/Dart), replacing the 64-bucket `rt::futex` table with native OS futex, fuzz-checking `mir2rs` on Rattle's ~820 upstream test programs and on two third-party ones, and running [one proven Rattle core](/README.md#other-languages) from Rust, TypeScript, Python and C.
- **m5** attacks `moq`'s concurrency and lock-ordering hazards empirically (single-owner Track Engine with linear `Owed<T>` replacing lock-heavy Stage 5, per-worker engines vs a proven lock-free fanout ring, and leveled locks on `moq-hls` fanout) while fanning out parallel native-Rattle ports of `kuic` (`varint`/`range_set`, `frame`/`packet`, `assembler`/`send_buffer`, `kuic::connection::mux`/`qmux`), `moq-auth`'s [seven authorization theorems](/README.md#authorization) (done), `moq-archive`'s security core, `kixel_relay` session leave and Agda route-convergence checks, and untrusted media/transport parsers ([`kodecs-h265`, `kodecs-rtmp`](/README.md#kodecs-parsers) and [`moq-mux`](/README.md#media-parsers), done).
- **m6** runs high-upside Rattle moonshot spikes: proving Rattle's own `core` and `alloc` for 32-bit (`wasm32`/`armv7`), which [failed](/rattle/stdlib32), real SIMD lowering in `mir2rs` (AVX2/NEON/`simd128`) benchmarked on H.264 SATD and SIMD wire kernels, a zero-copy Track Engine performance battle against hand-written `moq-net` at 1/64/512 readers, a [proven `MIR -> WASM` compiler](/README.md#straight-to-webassembly) written in native Rattle, which works on small programs and ships nothing, and a Lean proof of a varint reader's compiled `.wasm`.
- **m7** builds `snek` and `snek.toml`, an LLM-first Rust CLI for bootstrapping that says what is `trial`, `proven` (Rattle's MIR only), `tested` or `stale`, and why something reran. It speeds up Rattle's proofs so that CI runs Rattle itself, takes `program.mir` out of git, replaces about 6,000 lines of scripts and shared crate lists, and benchmarks both `mir2rs` → `rustc` and Rattle's own x86-64 binary.
- **m8** spikes a Rattle-native relay, without Rust in its hot path: a proven x86-64 binary on `epoll` and threads that makes only a short list of system calls, foreign calls to `rustls`, `rind` and batched UDP with their axioms audited, and an audit of TLS and cryptography that others wrote in Rattle.
- **m9** gives Rust, TypeScript, Python and C the proven auth and media cores, finishes the H.265, AV1 and archive ports, makes the vector kernels as fast as hand-written ones, catches up with `moq`, and ports `moq-e2ee` if the maintainer still wants it.
- **m10** ports the rest of sans-IO `kuic`: connection IDs and settings, loss recovery, the connection and the endpoint.
- **m11** brings `moq-net` to parity (tracks, then origins and resuming, with a spike of its sessions), and ports what media packaging, `moq-json`, the relay, `moq-webrtc` and the codec parsers decide.
- **m12** shortens what has to be trusted: `snek`'s core as a native Rattle binary, a spike that proves `mir2wasm` keeps a program's meaning, and Lean proofs of three more compiled leaves.

Rules for every port:

- **Native Rattle, not its Rust dialect.** Code that needs `cfg`, a procedural macro, or OS/async runtime glue stays in thin Rust files around it.
- **One backend: `MIR -> unsafe Rust` (`mir2rs`).** Translating Rattle MIR directly avoids Rattle↔Rust semantic drift while matching hand-written unchecked AVX2 assembly; we do not care about readable generated Rust.
- **The port lives here** with its proofs until the maintainer approves moving that crate to `moq`. Until then `moq` changes nothing, and `just drift` fails when `moq`'s files change.
- **No bounds checks inside on 64-bit.** Inputs are checked once at the crate boundary by Rattle-proved newtypes (`below!` macro with `TryFrom`/`Into`); on 64-bit, `mir2rs` lowers MIR's `.strict` arithmetic and divisors to `unchecked_*` and `assert_unchecked` (checked by Rust `ub_checks` under `debug_assertions`), and ported crates run their tests under ASan or Miri to catch raw-pointer offset bugs.
- **Safe 32-bit fallback until 32-bit `core` verdicts exist.** On 32-bit targets (`wasm32` and `armv7`), `mir2rs` keeps `.strict` arithmetic checked (aborting on overflow) because Rattle's `core` [can't be proved for 32 bits](/rattle/stdlib32), and it has no 32-bit host.
- **MoQ's public API may change** where a newtype or the `Wait` API says what a function needs; caller panics inside callbacks abort the process since Rattle has no unwinding.
- **Every platform goes through `rustc`.** `mir2rs` computes struct layouts via target-generic `const` blocks (`size_of::<usize>()`) for 64-bit, `wasm32` and `armv7`.
- **Test a theorem before proving it**, by brute force on the real code, and test stand-in contracts differentially against the real Rust crates they model.
- **Keep the trust base explicit:** prove with Anthropic's unpatched Rattle, pinned with its pre-checked stdlib bundle, and start every step without AnTT's cache.
