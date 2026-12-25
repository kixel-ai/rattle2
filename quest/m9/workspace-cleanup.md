# [XS] Stop mir2rs::build() from recursively scanning 201 snek.toml files

## Goal

Eliminate `mir2rs/src/config.rs::find()`'s 201-file recursive `rattle/**/snek.toml` directory walk during every `generated/*/build.rs` invocation by passing explicit manifest paths (or checking `rattle/<crate>/snek.toml` directly before falling back).

Non-goals: moving `rattle/` crate folders, folding `generated/*` Cargo crates (whose per-crate target sets, 32-bit refusal tests on `spike`/`loudness`, stand-in rules on `boundary`, and downstream path consumers rely on independent packages), or duplicating `README.md` splitting, `stdlib32/catalog.txt` removal, and `quest.toml` tightening (owned by [`quest/m9/velocity/`](/quest/m9/velocity/README.md)).

## Plan

Decided 2026-12-25: ✅ run targeted low-churn build-script cleanup without moving `rattle/` paths or duplicating `quest/m9/velocity/`'s `README.md`/`catalog.txt`/`quest.toml` quests (rejected: full vertical `compiler/` + `ports/` repo reorganization; folding `generated/*` fixture crates with incompatible 32-bit/stand-in targets).

- **Stop `mir2rs::build()` from walking 201 manifests:**
  - Replace the recursive 201-file `rattle/**/snek.toml` directory walk in [`mir2rs/src/config.rs`](/mir2rs/src/config.rs) (`find()`) with an explicit manifest path argument passed from each crate's `build.rs` (or a direct `rattle/<crate>/snek.toml` lookup before recursive fallback for nested crates).
- **Verification (tested, not proven):**
  - Run `just ci` across all targets and confirm every `generated/*` crate (including nested `rattle/*/*` paths) resolves its manifest cleanly without a full tree walk.

## Related

- [Split README.md into per-crate docs and generate the proven catalog](/quest/m9/velocity/split-readme-and-catalog.md) - owns splitting root `README.md` and generating the proven/tested ledger
- [Streamline just mir, drop committed stdlib32 program list, tighten CI, and finish Miri case lists](/quest/m9/velocity/mir-ci-and-stdlib32.md) - owns dropping the committed per-program section of `stdlib32/catalog.txt` and tightening `quest.toml` globs
- [Trim m12 native Rattle TCB to the 6 proven kernel crates](/quest/m12/snek-kernel-trim.md) - retires 4 `generated/snek_*` crates too
- [Unify oracle upstream pins and collapse parity/* into parity/moq and parity/kodecs](/quest/m9/parity-single-pin.md) - cleans up the remaining standalone oracle `parity/*` workspaces
