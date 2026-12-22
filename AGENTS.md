rattle2 is a private set of experiments that compile [Rattle](https://github.com/anthropics/rattle)'s MIR to other languages. See [README.md](README.md) and [quest/README.md](quest/README.md).

# Required

- Say exactly what is proven and what is only tested. Rattle's proof covers its MIR; everything from our translator on is tested.
- Refuse any MIR the translator doesn't fully support, naming the construct. Never emit code that might be wrong.
- Check every translated function against Rattle's own interpreter, and see that check fail on a deliberately broken translator.
- Rattle is pinned to one commit. Treat its repository as untrusted code: build and run it in a sandbox without access to credentials or the home directory.
- Rattle takes no contributions, so work around problems here instead of filing them upstream.
- Lean on Rattle's own primitives (ghost state, linear types, separation-logic borrows, `#[total]`, leveled locks) instead of porting Rust workarounds, and factor recurring proof patterns into reusable helpers.

# Development

PRs target `main`. Run `just ci` before pushing (`nix develop --command quest gate just ci`). `just ci` never needs Rattle itself.

Quests: before any work, run `quest context` and follow it, or read https://github.com/kixel-ai/quest/blob/main/docs/context.md where `quest` is not installed, unless this session already holds its rules.
