# rattle2 questline

## Goal

Make `rattle2` the painless toolchain (non-Bazel driver, pre-checked stdlib bundle, Ubuntu sandbox, perf/bugfix fork) and single `MIR -> unsafe Rust` backend (`mir2rs`) to migrate MoQ to native Rattle crate-by-crate, replacing [rust2](https://github.com/kixel-ai/rust2) in stages.

Non-goals: readable generated Rust, a source-text `rt2rs` translator, adding language features to Rattle, or a big-bang rewrite.

## Plan

- **m0** was the C spike. It worked, as the [README](/README.md) shows.
- **m1** builds the painless local toolchain (`rattle2` non-Bazel driver, 450 MB pre-checked stdlib bundle, Ubuntu sandbox fix, `tools/native` migrator, and perf/bugfix `kixel-ai/rattle` fork), builds `mir2rs` (retiring `mir2c`), ships `kongest` and the Opus comb filter through `mir2rs`, proves that MoQ's two path parsers agree, and audits sans-IO `moq-net` / `kixel-net`.
- **m2** builds and ships the pure native Rattle `Wait` concurrency core (replacing `kio`'s old `&Waiter` design with `Poll::Pending(Wait)` + decidable `WaitKey` + internal linear `WokenTicket` draining) and ports `kixel-net-core` (`path`/`identity`/`node`/`rate`) plus `moq-net`'s bottom-up sans-IO wire codecs (`coding/`, pure `ietf/` & `lite/` codecs, `path`/`ledger`, `model/{time,object}`, with `route` following in Stage 3 `kixel-net-route`).
- Remaining `kixel-net` and `moq-net` model crates follow the bottom-up split and stand-in boundaries settled in [`rattle/PORTING.md`](/rattle/PORTING.md) once [wire codecs](/quest/m2/moq-wire.md) lands; `kuic` and `moq-auth` get their own trial afterward since neither is a dependency of `moq-net`.

Rules for every port:

- **Native Rattle, not its Rust dialect.** Code that needs `cfg`, a procedural macro, or OS/async runtime glue stays in thin Rust files around it.
- **One backend: `MIR -> unsafe Rust` (`mir2rs`).** Translating Rattle MIR directly avoids Rattle↔Rust semantic drift while matching hand-written unchecked AVX2 assembly; we do not care about readable generated Rust.
- **The port lives here** with its proofs until the maintainer approves moving that crate to `moq`. Until then `moq` changes nothing, and `just drift` fails when `moq`'s files change.
- **No bounds checks inside on 64-bit.** Inputs are checked once at the crate boundary by Rattle-proved newtypes (`below!` macro with `TryFrom`/`Into`); on 64-bit, `mir2rs` lowers MIR's `.strict` arithmetic and divisors to `unchecked_*` and `assert_unchecked` (checked by Rust `ub_checks` under `debug_assertions`), and ported crates run their tests under ASan or Miri to catch raw-pointer offset bugs.
- **Safe 32-bit fallback until 32-bit `core` verdicts exist.** On 32-bit targets (`wasm32`), `mir2rs` keeps `.strict` arithmetic checked (aborting on overflow) because Rattle's `core`/`alloc` verdicts currently assume 64-bit `pointer_size`.
- **MoQ's public API may change** where a newtype or the `Wait` API says what a function needs; caller panics inside callbacks abort the process since Rattle has no unwinding.
- **Every platform goes through `rustc`.** `mir2rs` computes struct layouts via target-generic `const` blocks (`size_of::<usize>()`) for 64-bit and `wasm32`.
- **Test a theorem before proving it**, by brute force on the real code, and test stand-in contracts differentially against the real Rust crates they model.
- **Keep the trust base explicit:** use the perf/bugfix fork and pre-checked stdlib bundle for fast iteration, and re-check published verdicts with the unpatched upstream judge and a fresh empty cache.
