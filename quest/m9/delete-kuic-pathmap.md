# [S] Delete unused PathMap from kuic_paths and kuic_recovery

## Goal

Remove the unused `PathMap` module and its specs, lemmas, and proofs from [`rattle/kuic_paths`](/rattle/kuic_paths), remove its sole remaining caller (`Numbers` / `map_cases`) from [`rattle/kuic_recovery`](/rattle/kuic_recovery), [`generated/kuic_recovery`](/generated/kuic_recovery), and [`parity/kuic_recovery`](/parity/kuic_recovery), and re-prove and upload MIR for every affected crate — resolving [#408](https://github.com/kixel-ai/rattle2/issues/408).

Non-goals: removing the rest of `rattle/kuic_paths` (`address`, `path`, `responses`, `several`), or replacing upstream `kuic`'s `PathMap` inside `parity/kuic_recovery/src/connection/route.rs` and `duplicates.rs` where `Probing` still uses `Conn<Many>`.

## Plan

- **Delete `PathMap` from [`rattle/kuic_paths`](/rattle/kuic_paths):**
  - Remove `rattle/kuic_paths/src/map.rt`, `rattle/kuic_paths/specs/Map.antt`, `rattle/kuic_paths/lemmas/Map.antt`, and `rattle/kuic_paths/proofs/Map.antt`.
  - Remove `pub mod map;` and `pub use map::PathMap;` from [`rattle/kuic_paths/src/lib.rt`](/rattle/kuic_paths/src/lib.rt).
  - Remove `pub mod Map` / `pub from Map use *` from [`rattle/kuic_paths/specs/Lib.antt`](/rattle/kuic_paths/specs/Lib.antt), `pub mod Map` from [`rattle/kuic_paths/specs/Lemmas.antt`](/rattle/kuic_paths/specs/Lemmas.antt) and [`rattle/kuic_paths/proofs/Lib.antt`](/rattle/kuic_paths/proofs/Lib.antt), and `map-position`, `map-count_to`, `map-PathMap-is_parametric` plus `specs.Map` imports from [`rattle/kuic_paths/proofs/Invariants.antt`](/rattle/kuic_paths/proofs/Invariants.antt).
- **Delete `Numbers` and `map_cases` from `kuic_recovery`, generated tests, and parity:**
  - Remove `use kuic_paths::PathMap;` and `Numbers` from [`rattle/kuic_recovery/src/duplicates.rt`](/rattle/kuic_recovery/src/duplicates.rt), remove `Numbers` from [`rattle/kuic_recovery/src/api.rt`](/rattle/kuic_recovery/src/api.rt), remove `map_cases` from [`rattle/kuic_recovery/src/script.rt`](/rattle/kuic_recovery/src/script.rt), [`rattle/kuic_recovery/src/main.rt`](/rattle/kuic_recovery/src/main.rt), and [`rattle/kuic_recovery/snek.toml`](/rattle/kuic_recovery/snek.toml) (`exports` and `interpreted`), and remove `kuic_paths-map-PathMap-is_parametric` (and unused `length-map`) from [`rattle/kuic_recovery/proofs/Invariants.antt`](/rattle/kuic_recovery/proofs/Invariants.antt).
  - Remove `map_cases` from [`generated/kuic_recovery/tests/interpreter.rs`](/generated/kuic_recovery/tests/interpreter.rs) and drop `map_cases` rows from `rattle/kuic_recovery/mir/cases.txt`.
  - In [`parity/kuic_recovery`](/parity/kuic_recovery), remove `Numbers` from [`parity/kuic_recovery/src/connection/api/duplicates.rs`](/parity/kuic_recovery/src/connection/api/duplicates.rs) and [`parity/kuic_recovery/src/connection/api.rs`](/parity/kuic_recovery/src/connection/api.rs), and remove the `"map"` `Script` entry from [`parity/kuic_recovery/src/lib.rs`](/parity/kuic_recovery/src/lib.rs) (which includes `rattle/kuic_recovery/src/script.rt` directly). Leave `Probing`'s `Conn<Many>` use of upstream `PathMap` intact (`route.rs`, `duplicates.rs:41`).
- **Re-prove, upload MIR, and verify:**
  - `rattle/kuic_paths/src/map.rt` is hashed in `mir/sources.sha256` for `kuic_recovery`, `kuic_connection`, and `kuic_endpoint`. Run `just mir --upload kuic_paths` (refreshing `kuic_paths` and every dependent program's MIR), `just parity kuic_recovery`, and `just ci`.
  - **Trust base:** Rattle proves 64-bit MIR for `kuic_paths`, `kuic_recovery`, `kuic_connection`, and `kuic_endpoint`; `mir2rs` translation and `just parity kuic_recovery` are tested only.

## Closes

- [Delete kuic_paths' PathMap, which only a test script still uses](https://github.com/kixel-ai/rattle2/issues/408)

## Related

- [Unify oracle upstream pins and collapse parity/* into parity/moq and parity/kodecs](/quest/m9/parity-single-pin.md) - touches `parity/kuic_recovery` during workspace consolidation

## Hosts

- linux - re-proving `kuic_paths` and dependent programs (`kuic_recovery`, `kuic_connection`, `kuic_endpoint`) requires `x86_64` Linux
- x86_64
