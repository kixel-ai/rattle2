rattle2 is a public set of experiments that compile [Rattle](https://github.com/anthropics/rattle)'s MIR to other languages. See [README.md](README.md) and [quest/README.md](quest/README.md).

# Required

- Say exactly what is proven and what is only tested. Rattle's proof covers its MIR; everything from our translator on is tested.
- Refuse any MIR the translator doesn't fully support, naming the construct. Never emit code that might be wrong.
- Check every translated function against Rattle's own interpreter.
- Rattle is pinned to one commit, which we trust. Proof steps run the pinned compiler in fresh Rust-staged read-only directories with a cleared environment. This catches accidental relative reads and store mutation. It does not enforce an OS mount namespace against deliberate absolute host reads or network access. Untrusted third-party corpora still use networkless `bwrap` in `rattle/sandbox.sh`.
- Upstream `anthropics/rattle` is frozen (`3237c149`) and takes no contributions; maintain our fork in [`kixel-ai/rattle`](https://github.com/kixel-ai/rattle) (tracked in [`quest/m19/`](quest/m19/README.md)) and file missing compiler/stdlib features (e.g. SHA-NI, fallible collections, `std::process`) as issues there rather than upstream wishlist issues.
- Cater towards LLMs, not humans.
- Make costly operations explicit, such as a copy or a conversion in a binding, so that callers can avoid them.
- Change APIs freely. None is public yet, so pick the better shape over compatibility, with no shims, and update every caller in the same PR. Downstream repositories pin a commit, so when a change breaks one, such as a `snek.toml` key or a bundle format, file an issue there.
- Lean on Rattle's own primitives (ghost state, linear types, separation-logic borrows, `#[total]`, leveled locks) instead of porting Rust workarounds, and factor recurring proof patterns into reusable helpers.

# Rattle & AnTT highlights

You have no training data on Rattle, and it isn't Rust. Before you write any, read the [`rattle`](.agents/skills/rattle/SKILL.md) and [`antt`](.agents/skills/antt/SKILL.md) skills and [rattle/GUIDE.md](rattle/GUIDE.md).

- **Order**: test and time with `just prove --unproved` (it checks no index or overflow), then `just check CRATE --only FUNCTION,FUNCTION` until its goals close (a trial, never a proof), then `just prove`. Find lemmas and their imports with `just lookup WORD...`. Rely on Rattle's proofs and differential parity tests rather than proof-contract mutant runners.
- **Buffers**: `std::slot::{Slot, Slots}`, not raw pointers or `Vec<Option<T>>`.
- **Linear by default**: a value must be used up. Opt out with `#[derive(Drop)]`, or `#[derive_where(Drop)]` to ask nothing of `T`.
- **Locks**: `Mutex<T, Leveled>`. `lock()` gives the guard, with no `.unwrap()`. Never `drop(guard)`: call `guard.unlock()` or end the scope.
- **Maps**: look up by `HashKey`/`HashQuery` or `OrdKey`/`OrdQuery`. Key maps of peers' keys by `SeededState::tag`, since `HashMap::new()` has a fixed seed.
- **Numbers**: every operator, index and `as` is a goal, and `as` never truncates. Use `try_from` or `cast_unsigned`, and `MaybeNan` or `Simd<T, N>` for floats that may be NaN.
- **Protocols**: write protocol state as sans-IO steps with one linear `end` and a `progress` clause, not as an `async fn`.
- **Hot loops**: check the guide's low-level helpers table first. Check the slack once, run a fixed-width loop, then a simple tail. Copy fields to locals. `#[inline]` and `#[cold]` reach the generated Rust, so time that.
- **Scale**: keep crates near 1,000 lines, far below 3,000 functions, and label loops.
- **Clauses**: an uppercase name in a pattern binds a variable, and `-` on `ℕ` stops at 0.
- **Low-level & non-advertised features**: check [.agents/skills/rattle/references/features.md](.agents/skills/rattle/references/features.md) before adding a `Mutex`, `unsafe`, or foreign glue (atomics/one-shot cells, `specs/Allows.antt` OOM-abort freedom, allocators, bulk/SIMD/math helpers, proof modularity, and native-only `asm fn`, linear `Future`s, and Linux syscalls, with `mir2rs` support per feature).

# Development

PRs target `main`. Run `just ci` before pushing (`nix develop --command quest gate just ci`). On x86-64 Linux, it proves with Rattle what changed. Other hosts fetch the MIR, which proves nothing there.

- **After an edit in `rattle/`**: `just mir --upload CRATE` proves it, and each program that uses it and has older MIR, writes the files in their `mir/` and uploads the MIR. Without `--upload`, `just upload` does the last. `just ci` fails without either.
- **A new crate** has a `snek.toml` that names its dependencies, and edits no shared list, but for a new upstream commit in the root's.
- **What a crate does and how we know** goes in its `rattle/CRATE/README.md`, and what several share in `docs/`. The rows between their `<!-- proven -->` marks make `docs/catalog.md`: edit them there, and run `just docs`. A translated crate needs a `**Proven**` row that names it, and one with axioms links them in it.
- **`mir2rs`** is a library for bootstrapping through Rust, behind `snek rs`.

Quests: before any work, run `quest context` and follow it, or read https://github.com/kixel-ai/quest/blob/main/docs/context.md where `quest` is not installed, unless this session already holds its rules.
