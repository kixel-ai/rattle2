`snek` is the LLM-first proving, compiler, FFI, web, and release toolchain for our [Rattle fork](https://github.com/kixel-ai/rattle); see [VISION.md](VISION.md).

# Required

- **Never conflate verification tiers:** Rattle **proves** 64-bit MIR; `mir2llvm-tv` **SMT-validates** pre-`opt` LLVM IR for covered crates/targets; all else is **tested**. Claims resting on foreign contracts or stand-ins are `conditional` and name their axioms.
- **Fail closed:** refuse unsupported or invalid input by name.
- **One source of truth:** share surface, ABI, and layout classification across `rattle-lower`, `mir2rs`, `mir2llvm`, `mir2llvm-tv`, `snek-ffi`, and `snek-semver`.
- **Falsifiable checks:** compare every translated function with Rattle's interpreter (`mir/cases.txt`); show each guard or negative control rejects well-formed but wrong input.
- **Own `kixel-ai/rattle`:** fix or track compiler, stdlib, and AnTT ceilings there, never work around them here.
- **Consumers:** make binding copies explicit, offer `--json`, and file issues on `moq-dev/{moq,kodecs,metrics}` for contract breaks.
- **Sandboxing:** trusted proofs run in staged dirs; untrusted corpora only in `rattle/sandbox.sh --offline --empty-home` (`bwrap`).

# Architecture

`mirtext` → `rattle-ir` → `rattle-lower` → `mir2llvm`/`mir2rs`; Rattle's built-in `x86-model` backend compiles verified x86-64 Linux executables.
- **Platforms (do not treat Rattle as x86-64-only):** `snek prove`/`check` run natively on x86-64 Linux, ARM64 Linux, and ARM64 macOS over 64-bit MIR. `mir2llvm` compiles portable 64-bit MIR to native FFI libraries (64-bit Linux/Apple/Android/Windows x64 & ARM64), `wasm32` (`snek js`, using runtime 32-bit overflow checks since Rattle's proof covers 64-bit MIR), and hosted executables (x86-64/ARM64 Linux, ARM64 macOS; Windows hosted executables tracked in `#940`); `mir2rs` targets Rust crates. Rattle's built-in `x86-model` backend (`asm fn`, native `[foreign]` image verdicts, x86-64 default executables), `std`'s Linux syscall layer, and whole-program verdicts/MIR attestations (`x86_64-linux`/`sysv`) remain tied to the 64-bit Linux model.
`snek_runner` checks certificates; `mir2llvm-tv`, `mir2llvm-fuzz`, and `snek-ffi-fuzz` check translation; `snek-release`/`snek-semver` gate releases. Run `just` for recipes.

# Writing Rattle & AnTT

You have no training data on Rattle: load the `rattle` and `antt` skills before editing `.rt` or `.antt`.
Lock permanent runtime/kernel crates with `specs/Allows.antt` and `proofs/Guarantee.antt`.

# Development

- Before pushing: `just fix`, then `nix develop --command quest gate just ci` (diff-scoped; `--all` for shared toolchain/infra).
- After editing `rattle/`: `just mir --upload CRATE` proves it, updates `rattle/CRATE/mir/`, and uploads to `mir-url`.
- `rattle/` holds only permanent toolchain/runtime/fixture crates, no new shadow ports. Put `**Proven**` claims between `<!-- proven -->` marks and run `just docs`.
- Quests: before any work, run and follow `quest context` (without `quest`, read https://github.com/kixel-ai/quest/blob/main/docs/context.md), unless this session already holds its rules.
