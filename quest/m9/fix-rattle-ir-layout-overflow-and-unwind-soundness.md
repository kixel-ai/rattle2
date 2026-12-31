# [S] Fix rattle-ir layout u64 overflow, repr/join gaps, and AnTT comment lexing

## Goal

Close verified soundness and fail-closed bugs in [`rattle-ir`](/rattle-ir):

1. **Prevent `u64` layout overflow bypassing `MAX_BYTES`** in [`rattle-ir/src/layout.rs`](/rattle-ir/src/layout.rs#L172-L211,L344-L357,L478-L548):
   - Unchecked `next_multiple_of` / `+` in `Case::new`, `Case::place`, and `with_tag_in_niche` panics in dev builds ([`Cargo.toml:129-130`](/Cargo.toml#L129-L130) retains dev overflow checks) and **wraps to `0` in release builds** ([`Cargo.toml:155-156`](/Cargo.toml#L155-L156), where overflow checks are off) — e.g., a ZST with `align = 1 << 63` inside `variant(u8, Z, u8)` wraps `case.size` to `0`, bypassing `MAX_BYTES` and caching `size = 0` with offset `1 << 63`.
   - Cap `repr.align <= MAX_BYTES`, replace all unchecked `u64` layout arithmetic with checked arithmetic returning `Err`, validate explicit `repr.tag` discriminants fit in tag width instead of silently truncating via `rem_euclid`, reject malformed `repr.valid` (`plan.size == 0` or non-power-of-two size), normalize `niche.first % numbers(gap.size)` in `with_tag_in_niche`, and check `discriminants.len() == variants.len()` in [`rattle-ir/src/parse.rs`](/rattle-ir/src/parse.rs#L355-L365).
2. **Handle AnTT `--` / `{- -}` comments clause-aware in [`rattle-ir/src/modules.rs`](/rattle-ir/src/modules.rs#L72-L102):**
   - A stray `"` in an AnTT comment inside a `requires`/`ensures` clause shifts `Place::next` into `Place::Quoted`, hiding subsequent `extern "C"` blocks from `declares_foreign` and `needs_image`.
   - Lex AnTT `--` and `{- -}` comments **only inside specification clauses** (`requires`/`ensures`/`invariant`/`decreases`), never in normal Rattle code where `if neg {-x} else {x}` or `a--b` would otherwise start an unclosed `{-` comment and hide following `extern "C"` blocks.
3. **Close `join.rs` & `types.rs` fail-closed gaps** ([`rattle-ir/src/join.rs`](/rattle-ir/src/join.rs#L10,L30-L42,L69-L74), [`rattle-ir/src/types.rs`](/rattle-ir/src/types.rs#L101-L137,L256-L277,L437-L452), [`rattle-ir/src/proof.rs`](/rattle-ir/src/proof.rs#L113-L115)):
   - Restrict `Program::join`'s `global::extern-*` skip to the four heap allocator symbols (`has_own_heap`), verify signature equality when merging two `body.is_err()` functions, reject conflicting `From`/`TryFrom` impls in `Interface::join`, tighten `passes_on` binding checks, avoid permanently caching transient `depth > MAX_DEPTH` errors in `Types::implementation`, avoid rewriting arbitrary user `usize`/`isize` path segments in `path_in_rattle`, and enforce lowercase hex in `proof::is_hash`.

Non-goals: bumping `.rpkg` `SCHEMA_VERSION` (carrying private `has_owns` for [`RefUnwindSafety`](/rattle-ir/src/unwind.rs#L75-L86) is folded into [`/quest/m9/mir2rs-opaque-partial-eq.md`](/quest/m9/mir2rs-opaque-partial-eq.md)'s planned schema bump so ordinary private structs keep `RefUnwindSafe` without breaking `mir2rs/tests/unwind.rs:71` or `rattle-ir/tests/unwind.rs:28`) or rewriting `rattle-lower` (separate quest).

## Plan

Decided 2026-12-31 (orchestrator, `/quest-plan` read-only bug hunt):
- ✅ Fix layout `u64` overflow, repr/parse validation, clause-aware AnTT comment lexing in `modules.rs`, and `join.rs`/`types.rs` gaps with zero `.rpkg` schema bump, and fold private `has_owns` tracking for `RefUnwindSafety` into [`/quest/m9/mir2rs-opaque-partial-eq.md`](/quest/m9/mir2rs-opaque-partial-eq.md)'s planned schema bump (rejected: returning `false` in `RefUnwindSafety` for all private structs absent from `interface.types`, which breaks `mir2rs/tests/unwind.rs:71` and `rattle-ir/tests/unwind.rs:28`; treating `{-` as a comment outside specification clauses; leaving `u64` layout arithmetic unchecked in release builds).

1. **Checked layout & repr validation ([`rattle-ir/src/layout.rs`](/rattle-ir/src/layout.rs), [`rattle-ir/src/parse.rs`](/rattle-ir/src/parse.rs#L355-L365)):**
   - Reject `repr.align == 0 || !repr.align.is_power_of_two() || repr.align > MAX_BYTES`.
   - Propagate `Result` through `Case::new`, `Case::place`, `with_tag_in_front`, `with_tag_in_niche`, and `plan`, using `checked_next_multiple_of` and `checked_add` and failing immediately when any offset or size exceeds `MAX_BYTES`.
   - Validate explicit `repr.tag` discriminants fit in the declared signed/unsigned tag width, reject `repr.valid` when `plan.size == 0` or `!plan.size.is_power_of_two()` or `plan.size > 8`, normalize `niche.first % numbers(gap.size)`, and check `discriminants.len() == variants.len()` in `parse.rs`.
   - Add unit tests covering ZST `align = 1 << 63` (verifying `Err` instead of dev panic / release wrap-to-0), `2^18`-field overflow, out-of-range explicit `repr.tag`, malformed `repr.valid`, and wrap-around niche normalization.

2. **Clause-aware `modules.rs`, `join.rs`, and `types.rs`:**
   - Update `modules.rs` with clause-aware lexing so AnTT `-- ... \n` and nested `{- ... -}` comments are stripped only inside specification clauses (never in normal Rattle code), and add regression tests in `rattle-ir/src/modules/test.rs` for both: (a) a quote inside an AnTT comment before `extern "C"`, and (b) `if neg {-x} else {x}` before `extern "C"` (must still detect `extern "C"`).
   - Fix `join.rs`, `types.rs`, and `proof.rs` items above with unit tests.

## Related

- [`/quest/m9/fix-rattle-lower-model-only-and-32bit-soundness.md`](/quest/m9/fix-rattle-lower-model-only-and-32bit-soundness.md) - sibling `rattle-lower` / `snek-manifest` / `mirtext` soundness fixes
- [`/quest/m9/mir2rs-opaque-partial-eq.md`](/quest/m9/mir2rs-opaque-partial-eq.md) - carries private `has_owns` for `RefUnwindSafety` in the next `.rpkg` schema bump
