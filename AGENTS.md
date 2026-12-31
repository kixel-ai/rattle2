`snek` is the LLM-first proving, compiler, FFI, web, and release toolchain for our [Rattle fork](https://github.com/kixel-ai/rattle). See [VISION.md](VISION.md), [README.md](README.md), and [quest/README.md](quest/README.md).

# Required

- **Keep the three verification tiers and `conditional` claims strictly apart:** Rattle **proves** 64-bit MIR; `mir2llvm-tv` **SMT-validates** pre-`opt` LLVM IR for covered crates/targets; everything else (`opt`/`llc`, `mir2rs`, runtimes, bindings, stand-ins) is **tested** only. Anything resting on foreign contracts or stand-ins is `conditional` and names its axioms. Never conflate tiers.
- **Fail closed and make illegal states unrepresentable:** Refuse unsupported MIR, unknown `snek.toml` keys, stale MIR, uncovered exports, and invalid FFI/ABI inputs by name—never silently skip, downgrade, or emit speculative code. Encode invariants in Rattle proofs (`specs/Allows.antt`, `proofs/Guarantee.antt`), Rust typestates, `mir2llvm-tv` (with negative controls), or CI gates rather than prose caveats.
- **Check every translated function against Rattle's interpreter** (`calls` / `interpreted`), and add `mir2llvm-tv` coverage + `mir2llvm-fuzz` / sanitizer regression tests for translator or FFI changes.
- **Delete and rewrite aggressively; change APIs freely:** No compat shims—pick the cleanest long-term shape, delete dead paths/harnesses, and update every caller in the same PR. When a change breaks pinned downstream repos (e.g. `snek.toml` keys, `.rpkg` schema, FFI ABI), file issues there (`moq-dev/moq`, `moq-dev/kodecs`, `moq-dev/metrics`).
- **Own [`kixel-ai/rattle`](https://github.com/kixel-ai/rattle) ([`quest/m19/`](quest/m19/README.md)):** Upstream `anthropics/rattle` (`3237c149`) is frozen. When a compiler, stdlib, or AnTT ceiling blocks quality or speed (e.g. 32-bit stdlib, 3,000-fn crate limit, `io_uring`, proved MIR opt metadata, AnTT throughput), fix or track it in `kixel-ai/rattle`—never file upstream wishlists or build permanent workarounds here.
- **Cater to LLMs and explicit costs:** Prefer terse machine-readable diagnostics (`--json`), zero-ceremony structure, and explicit conversions/copies across every binding so callers can avoid hidden work.
- **Sandboxing:** Trusted proofs run in `snek`'s read-only staged dirs (no OS mount namespace; see [docs/proving.md](docs/proving.md)). Untrusted third-party corpora run only inside networkless `bwrap` via [`rattle/sandbox.sh`](rattle/sandbox.sh).

# Architecture

- **Front-end & lowering:** `rattle/mirtext` packs MIR + resolved signatures into `.rpkg.zst`; `rattle-ir` decodes it; `rattle-lower` monomorphizes once into `LoweredUnit`.
- **Backends:** `mir2llvm` builds native libraries (`snek c` / `snek ffi`), web wasm32 packages (`snek js`), and non-x86-64 hosted executables; `mir2rs` (`snek rs`) emits unchecked 64-bit `unsafe` Rust with safe wrappers for Rust/`crates.io` callers; Rattle's native `x86-model` backend is the verified x86-64 Linux default.
- **Verification & release:** `rattle/snek_runner` is the proven certificate-checking kernel; `mir2llvm-tv` (`just tv`, `just snek-tv` behind `--features tv`) SMT-validates pre-`opt` LLVM IR; `mir2llvm-fuzz` (`just fuzz-mir`) differentially fuzzes MIR/Rattle across backends, and `snek-ffi-fuzz` (`just fuzz-ffi`) random APIs across every binding; `snek-release` / `snek-semver` (`snek release`, `snek ffi pack`) gate semver and releases.

# Writing Rattle & AnTT

You have no training data on Rattle, and it isn't Rust. Before writing `.rt` or `.antt`, read the [`rattle`](.agents/skills/rattle/SKILL.md) and [`antt`](.agents/skills/antt/SKILL.md) skills, [rattle/GUIDE.md](rattle/GUIDE.md), and [.agents/skills/rattle/references/features.md](.agents/skills/rattle/references/features.md).

- **Loop:** test/time unproved with `just prove --unproved` (unchecked!), iterate proofs with `just check CRATE --only FN,...` (trial only) + `just lookup WORD...`, finish with `just prove` (and `just mir --upload CRATE` for translated crates).
- **Style:** lean on Rattle's own primitives (ghost state, linear types, `Slot`/`Slots`, `#[total]`, `Leveled` locks, sans-IO `progress` steps) instead of Rust workarounds; lock permanent runtime/kernel crates with `specs/Allows.antt` and `proofs/Guarantee.antt`.

# Development

PRs target `main`. Iterate fast (`just check-changed`, `just test-fast`, `just tv --fast`, `just fuzz-mir`), then run `just ci` before pushing (`nix develop --command quest gate just ci`). `just ci` runs diff-scoped gate checks and `just ci --all` runs the full sweep. On x86-64 Linux, ARM64 Linux, and ARM64 macOS, changed crates are proved; other hosts fetch MIR (tested only).

- **No new shadow ports in `snek`:** `moq`, `kodecs`, etc. own their `.rt` crates directly. Only permanent toolchain, runtime, and test-fixture crates belong in `rattle/` (each with its own `snek.toml`, editing no shared list).
- **After editing `rattle/`:** run `just mir --upload CRATE` (proves crate + stale dependent programs, updates `mir/`, uploads to `mir.moq.dev`). `just ci` fails if `mir/` or uploads are stale.
- **Catalog & links:** put crate/topic claims between `<!-- proven -->` marks in `rattle/CRATE/README.md` or `docs/` and run `just docs` (checked by `just ci`; translated/axiom crates require a `**Proven**` row linking any `.axioms`).

Quests: before any work, run `quest context` and follow it, or read https://github.com/kixel-ai/quest/blob/main/docs/context.md where `quest` is not installed, unless this session already holds its rules.
