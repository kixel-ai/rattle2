# [S] Rewrite rattle and antt skills for rattle2 and group justfile recipes

## Goal

Replace the contradictory Bazel/`antt`-CLI prose in [`.agents/skills/rattle/SKILL.md`](/.agents/skills/rattle/SKILL.md) and [`.agents/skills/antt/SKILL.md`](/.agents/skills/antt/SKILL.md) with clean `rattle2`-native skills (keeping Apache attribution in `LICENSE`/`NOTICE` and front-loading the empirical Top-8 error→fix table), and group [`justfile`](/justfile)'s 89 recipes so `just --list` surfaces the core workflow immediately.

Non-goals: modifying upstream Rattle docs in `~/.cache/rattle2`, or renaming existing `just` recipes.

## Plan

Decided 2026-12-25: ✅ rewrite `.agents/skills/{rattle,antt}/SKILL.md` as clean `rattle2`-native skills (rejected: keeping vendored upstream Bazel prose verbatim and updating only `rattle/GUIDE.md`).

- **`rattle2`-native skills ([`.agents/skills/rattle/SKILL.md`](/.agents/skills/rattle/SKILL.md), [`.agents/skills/antt/SKILL.md`](/.agents/skills/antt/SKILL.md)):**
  - Remove all `bazel run`, `BUILD.bazel`, `antt check/info/type/nf/fmt`, and `cargo build -p antt` commands and replace them with `just check`, `just prove`, `just mir`, `snek.toml`, and sandboxed paths; preserve Apache-2.0 `LICENSE` and `NOTICE` noting the adaptation.
  - Follow `quest guide prompting` (cut filler and obvious prose) and front-load a compact **Top-8 Empirical Error → Exact Fix** table covering the highest-frequency transcript failures: linear values lost (`#[derive(Drop)]` / consume), missing prelude imports, `RefValue` needing `.now`, unnamed ensures `.unnamed-2`, flat vs nested `×` tuples, `{𝓁}` hidden-type args, `where` self-recursion, and `Ok tt` / `unfoldable pub` syntax.
  - Ensure `quest check` passes on all skill files and stubs.
- **Group `justfile` recipes ([`justfile`](/justfile)):**
  - Add Just `[group('core')]`, `[group('test')]`, `[group('parity')]`, `[group('ffi')]`, `[group('bench')]`, and `[group('spikes')]` attributes across the 89 recipes without changing any recipe name or arguments, so cold-start `just --list` separates the daily loop (`check`, `prove`, `mir`, `upload`, `ci`, `fix`, `status`) from historical spike recipes.
