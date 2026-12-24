rattle2 is a public set of experiments that compile [Rattle](https://github.com/anthropics/rattle)'s MIR to other languages. See [README.md](README.md) and [quest/README.md](quest/README.md).

# Required

- Say exactly what is proven and what is only tested. Rattle's proof covers its MIR; everything from our translator on is tested.
- Refuse any MIR the translator doesn't fully support, naming the construct. Never emit code that might be wrong.
- Check every translated function against Rattle's own interpreter, and see that check fail on a deliberately broken translator.
- Rattle is pinned to one commit. Treat its repository as untrusted code: build and run it in a sandbox without access to credentials or the home directory.
- Rattle takes no contributions, so work around problems here instead of filing them upstream.
- Lean on Rattle's own primitives (ghost state, linear types, separation-logic borrows, `#[total]`, leveled locks) instead of porting Rust workarounds, and factor recurring proof patterns into reusable helpers.

# Rattle & AnTT highlights

You have no training data on Rattle, and it isn't Rust. Before you write any, read the [`rattle`](.agents/skills/rattle/SKILL.md) and [`antt`](.agents/skills/antt/SKILL.md) skills and [rattle/GUIDE.md](rattle/GUIDE.md).

- **Order**: test and time with `just prove --unproved` (it checks no index or overflow), then `just check CRATE --only FUNCTION` until its goals close (a trial, never a proof), then `just prove`. Rely on Rattle's proofs and deterministic differential/parity tests rather than mutant or fuzz suites.
- **Buffers**: `std::slot::{Slot, Slots}`, not raw pointers or `Vec<Option<T>>`.
- **Linear by default**: a value must be used up. Opt out with `#[derive(Drop)]`, or `#[derive_where(Drop)]` to ask nothing of `T`.
- **Locks**: `Mutex<T, Leveled>`. `lock()` gives the guard, with no `.unwrap()`. Never `drop(guard)`: call `guard.unlock()` or end the scope.
- **Maps**: look up by `HashKey`/`HashQuery` or `OrdKey`/`OrdQuery`. Key maps of peers' keys by `SeededState::tag`, since `HashMap::new()` has a fixed seed.
- **Numbers**: every operator, index and `as` is a goal, and `as` never truncates. Use `try_from` or `cast_unsigned`, and `MaybeNan` or `Simd<T, N>` for floats that may be NaN.
- **Hot loops**: check the slack once, run a fixed-width loop, then a simple tail. Copy fields to locals. `#[inline]` and `#[cold]` reach the generated Rust, so time that.
- **Scale**: keep crates near 1,000 lines, far below 3,000 functions, and label loops.
- **Clauses**: an uppercase name in a pattern binds a variable, and `-` on `ℕ` stops at 0.
- **Low-level & non-advertised features**: see [.agents/skills/rattle/references/features.md](.agents/skills/rattle/references/features.md) before adding a `Mutex` or `unsafe` — covers atomics (`Atomic<T>`, `KeyedOnce`/`SetOnce`/`TakeOnce`, `AtomicInvariant`/`history_row`), `specs/Allows.antt` OOM-abort freedom + fallible/arena allocators, `Condvar::listen`/`Promise::spawn`/`Scope::defer`, `get_disjoint_mut`/`find_byte`/`carrying_*`/`*_faithful`/`*_nearest`, proof modularity (`Brand`, `m-default_tactic`, `proofs/Impls.antt`, `#[dialect(Rust)]`), and native-only `asm fn` (BMI2/AVX2/AVX-512), linear `Future`s (`canceled`), ~205 `std::os::linux` syscalls (Landlock/`Signals`/`timerfd`/`sendmsg`), and PGO/LTO.

# Development

PRs target `main`. Run `just ci` before pushing (`nix develop --command quest gate just ci`). `just ci` never needs Rattle itself.

Quests: before any work, run `quest context` and follow it, or read https://github.com/kixel-ai/quest/blob/main/docs/context.md where `quest` is not installed, unless this session already holds its rules.
