# rattle2 questline

## Goal

Make `rattle2` the painless toolchain (non-Bazel driver, pre-checked stdlib bundle, Ubuntu sandbox, perf/bugfix fork) and single `MIR -> unsafe Rust` backend (`mir2rs`) to migrate MoQ to native Rattle crate-by-crate, replacing [rust2](https://github.com/kixel-ai/rust2) in stages.

Non-goals: readable generated Rust, a source-text `rt2rs` translator, adding language features to Rattle, or a big-bang rewrite.

## Plan

- **m0** was a spike through C. Its successor `mir2rs` works, as the [README](/README.md) shows.
- **m1** makes the local toolchain (`just prove` and `just migrate`, see the [README](/README.md)) faster with a perf/bugfix `kixel-ai/rattle` fork, ships `kongest` and the Opus comb filter through `mir2rs`, proves that MoQ's two path parsers agree, and audits sans-IO `moq-net` / `kixel-net`.
- **m2** built the [native Rattle `Wait` core](/README.md#waiting), whose design `kio` is to adopt while the crate stays here as a reference, and ports `kixel-net-core` (`path`/`identity`/`node`/`rate`) plus `moq-net`'s bottom-up sans-IO wire codecs (`coding/`, pure `ietf/` & `lite/` codecs, `path`/`ledger`, `model/{time,object}`, with `route` following in Stage 3 `kixel-net-route`).
- **m3** upgrades `mir2rs` (codegen performance, 32-bit/`armv7` support, data-carrying enums, `CopyWrapper` slices, and zero-copy `Vec<u8>`), optimizes and re-evaluates `kongest` against `moq`'s oracle, ports and proves Stages 3–4 of [`rattle/PORTING.md`](/rattle/PORTING.md) (`kixel-net-route`, `rangemap`, single-owner `StreamSlab`/`SliceRef`, and `moq-model-data`) as sans-IO single-owner (`&mut self`) native Rattle crates behind Rust's `moq-tokio`/`moq-uring` runtimes and `moq`'s `0.23` `rust2-ffi`/`rust2-wasm` FFI/JS layers, and runs empirical trials on `kuic` and `moq-auth` (deferring Stage 5 `moq-model-state` until Stages 3–4 validate).

Rules for every port:

- **Native Rattle, not its Rust dialect.** Code that needs `cfg`, a procedural macro, or OS/async runtime glue stays in thin Rust files around it.
- **One backend: `MIR -> unsafe Rust` (`mir2rs`).** Translating Rattle MIR directly avoids Rattle↔Rust semantic drift while matching hand-written unchecked AVX2 assembly; we do not care about readable generated Rust.
- **The port lives here** with its proofs until the maintainer approves moving that crate to `moq`. Until then `moq` changes nothing, and `just drift` fails when `moq`'s files change.
- **No bounds checks inside on 64-bit.** Inputs are checked once at the crate boundary by Rattle-proved newtypes (`below!` macro with `TryFrom`/`Into`); on 64-bit, `mir2rs` lowers MIR's `.strict` arithmetic and divisors to `unchecked_*` and `assert_unchecked` (checked by Rust `ub_checks` under `debug_assertions`), and ported crates run their tests under ASan or Miri to catch raw-pointer offset bugs.
- **Safe 32-bit fallback until 32-bit `core` verdicts exist.** On 32-bit targets (`wasm32` and `armv7`), `mir2rs` keeps `.strict` arithmetic checked (aborting on overflow) because Rattle's `core`/`alloc` verdicts currently assume 64-bit `pointer_size`.
- **MoQ's public API may change** where a newtype or the `Wait` API says what a function needs; caller panics inside callbacks abort the process since Rattle has no unwinding.
- **Every platform goes through `rustc`.** `mir2rs` computes struct layouts via target-generic `const` blocks (`size_of::<usize>()`) for 64-bit, `wasm32` and `armv7`.
- **Test a theorem before proving it**, by brute force on the real code, and test stand-in contracts differentially against the real Rust crates they model.
- **Keep the trust base explicit:** use the perf/bugfix fork and pre-checked stdlib bundle for fast iteration, and re-check published verdicts with the unpatched upstream judge and a fresh empty cache.
