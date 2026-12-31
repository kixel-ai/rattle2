# [S] Trim rattle/GUIDE.md and fix stale context docs

## Goal

Remove contradictions, heavy duplication, and outdated history from `snek`'s non-rule context guides ([`/rattle/GUIDE.md`](/rattle/GUIDE.md), [`/docs/proving.md`](/docs/proving.md), [`/docs/development.md`](/docs/development.md), [`/README.md`](/README.md), and [`/quest/README.md`](/quest/README.md)) so agents and readers get concise, accurate, non-contradictory guidance without loading 45 KB of dated porting history.

Non-goals: editing [`/AGENTS.md`](/AGENTS.md) or `.agents/skills/*` (scoped in [`/quest/m9/tighten-agents-md-and-rattle-skills.md`](/quest/m9/tighten-agents-md-and-rattle-skills.md)), modifying `docs/catalog.py` `COUNTS` or `site/public/{llms.txt,index.html}` SMT counts (owned by [`/quest/m9/enforce-repo-hygiene-and-quest-toml-guards.md`](/quest/m9/enforce-repo-hygiene-and-quest-toml-guards.md)), or pre-announcing unreleased `snek-v0.4.0` install channels (owned by [`/quest/m22/website-downloads-and-getting-started.md`](/quest/m22/website-downloads-and-getting-started.md)).

## Plan

Decided 2026-12-31 (orchestrator, `/quest-plan` context audit):
- ✅ Trim [`/rattle/GUIDE.md`](/rattle/GUIDE.md) aggressively (~45 KB → ~15 KB), delete its `VISION.md`-contradicting Rust-dialect opening section, and fix stale taglines and milestone history in parallel with the mechanical-guards quest and without colliding with `m22`'s `v0.4.0` install rewrite (rejected: leaving `Port in the dialect of Rust first` contradicting `VISION.md`; coupling non-rule doc pruning to the maintainer-gated `AGENTS.md` quest).

1. **Trim [`/rattle/GUIDE.md`](/rattle/GUIDE.md) (~45 KB → ~15 KB):**
   - **Delete `## Port in the dialect of Rust first` (`lines 9-24`):** It directly contradicts [`/VISION.md`](/VISION.md) ("No Rust dialect") and [`/quest/README.md`](/quest/README.md) ("Native Rattle, not its Rust dialect"). Update the two incoming links to `#port-in-the-dialect-of-rust-first` in [`/docs/proving.md`](/docs/proving.md) (`line 315`, also removing the stale "way to start a port" recommendation there) and [`/rattle/moq_priority/README.md`](/rattle/moq_priority/README.md) (`line 10`, keeping factual history as plain prose).
   - **Remove content duplicated from skills:** Delete `Borrows and what a clause sees` (`lines 111-119`), repeated `Pitfalls` rows already in `rattle/SKILL.md` / `references/errors.md`, and the duplicated `Work in this order` loop (`lines 26-34`, keeping only `mir2rs` optimizer/refusal notes not in `references/large.md`, and replacing separate `just mir CRATE` + `just upload CRATE` with `just mir --upload CRATE`).
   - **Deduplicate low-level API tables against [`/.agents/skills/rattle/references/features.md`](/.agents/skills/rattle/references/features.md):** Keep `rattle/GUIDE.md` focused on native-Rattle architectural idioms (`Slot`, linearity, wake tickets, sans-IO progress, leveled locks, `Allows.antt`, lock-free patterns, secrets stay foreign) and link `features.md` for API/caveat tables.
   - **Condense dated one-off measurement tables:** Replace raw historical benchmark tables (`Core's low-level helpers` measured at commit `adc3fb55`, pre-`kuic_varint` `What an edit costs`, 7-port `Native builds`, `Tried, and not worth it here`) with brief durable rules of thumb; replace links to shadow ports slated for graduation (`moq_priority`, `moq_track`, `moq_data`, `kuic_sent`) with permanent runtime/fixture crates (`wait`, `slab`, `doorbell`, `lock_free`, `lockdown`, `ffi_runtime`) where equivalent examples exist.
   - **Preserve referenced heading anchors** (or update every referencing link in `docs/`, `rattle/`, and `quest/`): `#memory`, `#native-builds`, `#secrets-stay-foreign`, `#sharing-without-a-lock`, `#pitfalls`, and `#cores-low-level-helpers` are linked from [`/rattle/loudness/README.md`](/rattle/loudness/README.md), [`/quest/m16/native-quic-relay.md`](/quest/m16/native-quic-relay.md), [`/quest/m21/lower-crypto-simd-and-zeroize.md`](/quest/m21/lower-crypto-simd-and-zeroize.md), [`/quest/m21/lower-relaxed-atomics-and-fences.md`](/quest/m21/lower-relaxed-atomics-and-fences.md), and [`/quest/m21/lower-codec-simd-and-masked-ops.md`](/quest/m21/lower-codec-simd-and-masked-ops.md).
2. **Fix stale taglines, command descriptions, and structure in supporting docs:**
   - [`/docs/development.md`](/docs/development.md) (`line 18`): update `just fix` to state it runs both `just quest-paths` and `quest fmt`, and document `just quest-paths` / `scripts/quest_paths.py --check`.
   - [`/README.md`](/README.md) (`line 3`): replace the outdated opening tagline (*"Experiments that take Rattle's proven MIR to other platforms and languages, through Rust"*) with accurate framing matching [`/VISION.md`](/VISION.md) (`snek` is the proving/compiler/FFI/web/release toolchain; `mir2llvm` skips Rust for C, FFI, and Wasm), without reordering the quickstart (owned by `m22`).
   - [`/quest/README.md`](/quest/README.md): move **"Rules for every port"** above the milestone history, fix the stale `github.com/kixel-ai/rattle2/releases/tag/snek-v0.2.0` link (`line 41`), and condense completed `m0`–`m17` milestone summaries into a compact block so active milestones (`m9`, `m12`–`m14`, `m16`, `m18`–`m22`) are immediately scannable.
3. **Verify (tested only):** Run `just docs`, `quest check`, `just fix`, and `just ci`.

## Related

- [Replace prose repo-hygiene and quest.toml rules with mechanical CI guards](/quest/m9/enforce-repo-hygiene-and-quest-toml-guards.md) - parallel mechanical guards and `llms.txt`/`index.html` SMT count enforcement
- [Tighten AGENTS.md and clean up Rattle/AnTT skills](/quest/m9/tighten-agents-md-and-rattle-skills.md) - companion rules/skills tightening (gated on maintainer approval)
- [Publish website download links, install tabs, and getting-started docs](/quest/m22/website-downloads-and-getting-started.md) - subsequent `snek-v0.4.0` install-section rewrite of `README.md`, `docs/proving.md`, and `site/public/llms.txt`
