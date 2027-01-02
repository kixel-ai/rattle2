# [S] Queue stdlib and From/TryFrom interface types for unread borrowed exports in mirtext

## Goal

Complete [PR #911](https://github.com/kixel-ai/snek/pull/911)'s interface-type queuing in [`rattle/mirtext`](/rattle/mirtext) so unread borrowed exports never fail with `"isn't in the input"` and `.rpkg.zst` bundles stay free of unused type/impl bloat:

1. **Queue stdlib types behind unread borrowed exports:** [`rattle/mirtext/src/checked.rt:36-41`](/rattle/mirtext/src/checked.rt#L36-L41) (`named_by`) currently filters `names.retain(|it| self.is_library_type(it))`, dropping `core`/`alloc`/`std` types (`Vec`, `Option`, `String`). An unread export like `pub fn f(x: &mut Vec<u8>) {}` or `pub fn g(x: &Option<u32>) {}` still fails in `rattle-lower`/`mir2rs` when no reachable body constructs that type. Queue MIR definitions for stdlib types referenced in exported signatures (and their transitive fields) during the second (`is_called = false`) drain in [`rattle/mirtext/src/print.rt:99-106`](/rattle/mirtext/src/print.rt#L99-L106).
2. **Queue types borrowed only by `From`/`TryFrom` conversions:** run `conversions()` before `want_fields` and the library-file pass in [`rattle/mirtext/src/interface.rt:86-102`](/rattle/mirtext/src/interface.rt#L86-L102) so `From<&DepType>` / `TryFrom<&DepType>` queues `DepType` even when its body never dereferences it.
3. **Avoid `.rpkg` bloat from unused own-crate types & uncalled `Term::Impl` methods:** only queue own-crate types actually referenced by the exported interface (instead of every public type at [`interface.rt:331-334`](/rattle/mirtext/src/interface.rt#L331-L334) and [`interface.rt:617`](/rattle/mirtext/src/interface.rt#L617)), and avoid pulling uncalled `Term::Impl` method bodies when walking a type's generic terms during the `is_called = false` pass.

Non-goals: changing `.rpkg.zst` `SCHEMA_VERSION` or modifying `rattle/mirtext` proof-verdict checking.

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-plan` PR audit + `--role advice`):
- ✅ Split `rattle/mirtext` unread-interface queuing into its own `[S]` `m9` quest because it edits Rattle sources under `rattle/mirtext/` (requiring `mirtext` proving/rebuild) independently of Rust `mir2rs` crates (rejected: bundling with Rust `mir2rs` fixes).

Implementation steps:

1. **Fix `rattle/mirtext/src/{checked,interface,print}.rt`:**
   - Include stdlib `ItemId`s referenced by exported signatures (and transitive fields) in `reader.type_ids` (resolving them cleanly without polluting `wide`/`reached` during the `is_called = false` drain).
   - Move `conversions()` ahead of `want_fields` so borrowed `From`/`TryFrom` dependency types enter `reader.wanted` / `reader.type_ids`.
   - Restrict `reader.type_ids` to interface-referenced types (including `pub use` re-exports from private modules) and ensure draining `TypeDefinition` does not serialize uncalled `Term::Impl` function bodies into `.rpkg.zst`.
   - Record missing `ItemId`s cleanly in `reached_type()` (`print.rt:238-246`) instead of silently skipping them.
2. **Add positive & negative controls (`rattle/boundary`, `mir2rs/tests/refuse.rs`):**
   - Extend `real_types_that_are_borrowed_and_never_read` ([`mir2rs/tests/refuse.rs:1236`](/mir2rs/tests/refuse.rs#L1236), and `rattle/boundary` fixtures) with unread borrowed exports taking `&mut Vec<u8>`, `&Option<u32>`, `&mut String`, and `From<&DepType>`, verifying they translate cleanly without `"isn't in the input"` and still fail closed when a type definition is stripped.
3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** re-prove `rattle/mirtext` and any updated fixture crates (`just mir --upload`).
   - **Tested only:** `cargo test -p mir2rs --test refuse`, `rattle/test.sh`, `just fix`, and `nix develop --command just ci`.

## Related

- [Fix rattle-lower model-only roots and narrow-target layout soundness](/quest/m9/fix-rattle-lower-model-only-and-32bit-soundness.md) - [PR #923](https://github.com/kixel-ai/snek/pull/923) also modifies `rattle/mirtext/src/{checked,interface,print}.rt` and rebuilds `mirtext`
- [PR #911](https://github.com/kixel-ai/snek/pull/911) - introduced `reader.type_ids` queuing for unread borrowed exports

## Hosts

- linux - proves `rattle/mirtext`, runs `mir2rs` refusal tests, and runs `just ci`
- x86_64
- aarch64
