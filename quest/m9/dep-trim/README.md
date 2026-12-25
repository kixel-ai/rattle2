# Trim bloated, duplicate, and replaceable dependencies

## Goal

Cut cold and incremental compile times, Cargo lockfile duplication, and Nix flake bloat across `rattle2` (`Cargo.toml`/`Cargo.lock`, `flake.nix`/`flake.lock`, and standalone harnesses) without adding new dependencies or changing public APIs, wire formats, or Rattle proof semantics.

Non-goals: collapsing the 29 standalone `parity/*` workspaces (owned by [`parity-single-pin`](/quest/m9/parity-single-pin.md)), removing `rust2` and legacy `ffi/` (owned by [`delete-rust2`](/quest/m14/delete-rust2.md)), upgrading `klaw` 0.6 to 0.7 (owned by [`migrate-klaw-0-7`](/quest/m9/migrate-klaw-0-7.md)), removing `snek-std`'s `loom` models (owned by [`ffi-glue-c`](/quest/m13/ffi-glue-c.md)), or deleting `fanout`/`lock_free`'s standalone `loom` models.

## Plan

All children are independently landable in parallel with zero cross-child blockers. Shared verification rules:

- Report observed before/after `Cargo.lock` / `flake.lock` node counts and `cargo tree -d` duplicates in each PR body.
- Run `just ci` (and any touched standalone harness checks) before pushing.
- **Proven vs tested:** none of these edits change Rattle sources or MIR proofs; all Rust/Nix dependency and parser changes are **tested** only.

## Related

- [kio: drop nix dependency (50k LOC + libc double-compile) and trim rand default features](https://github.com/moq-dev/moq/issues/14037) - upstream org fix removing `nix 0.32.0` and the duplicate 135k-LOC `libc` build once a new `kio` release lands
- [Unify oracle upstream pins and collapse parity/* into parity/moq and parity/kodecs](/quest/m9/parity-single-pin.md) - trims `rand` default features on collapsed `moq`/`kodecs` parity workspaces
- [Migrate wait and generated model tests from klaw 0.6 to klaw 0.7](/quest/m9/migrate-klaw-0-7.md) - workspace `klaw` upgrade once `0.7.0` publishes
