# rattle2 questline

## Goal

Write MoQ in Rattle and generate everything it ships from that source (Rust crates, native libraries, browser and language bindings), so that rattle2 replaces [rust2](https://github.com/kixel-ai/rust2) in stages.

Non-goals: a big-bang rewrite, or adding features to Rattle.

## Plan

- **m0** was the C spike. It worked, as the [README](/README.md) shows.
- **m1** builds the Rattle-to-Rust translator, ships `kongest` and one Opus kernel through it, proves that MoQ's two path parsers agree, and finds out what stands between Rattle and `moq-net`.
- **m2** ports `kio` and proves that it never loses a wakeup.
- `kixel-net`, `moq-auth`, `kuic` and `moq-net` follow once [the trial](/quest/m1/moq-net-trial.md) shows what each needs.

Rules for every port:

- **Native Rattle, not its Rust dialect.** Code that needs `cfg`, a procedural macro or a foreign library stays in thin Rust files around it.
- **The port lives here** with its proofs until the maintainer approves moving that crate to moq. Until then moq changes nothing, and `just drift` fails when moq's files have changed since the port.
- **No bounds checks inside.** Inputs are checked once at the crate boundary, by newtypes whose constructors Rattle proves.
- **MoQ's public API may change** where a newtype says what a function needs. It lands at moq's next breaking release.
- **rust2 finishes what moq 0.23 needs** and exports the Rust we generate, which it can read like any other. Bindings generated from Rattle itself get planned after `kio` ships.
- **Every platform goes through rustc.** Rattle's own backend is only for x86-64 Linux. Of the community's WebAssembly backends, [the one with a proof](https://github.com/by77er/rattle-wasm/blob/main/bench/RESULTS.md) takes 2 to 4 times as long as rustc's code, and [the one through LLVM](https://github.com/midagedev/rattle-wasm-llvm) 1.2 times. Measure them again when we plan the bindings.
- **Test a theorem before proving it**, by brute force on the real code. Our first path theorem was wrong about a trailing `/`.
- **Fork Rattle only when a port is blocked** by a bug or a slow proof that we can't work around, and only for that fix. Look for a patch in the community forks first (such as [Open Rattle](https://github.com/openrattleorg/rattle)), and never run a compiler binary whose hash doesn't match our own build.
