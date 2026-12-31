# [S] Shrink committed generated FFI glue fixtures and convert remaining glue crates to generated mode

## Goal

Eliminate the ~31,000+ lines of committed generated `.rt` and `.antt` FFI glue files across all 23 still-committed `# Written by snek ffi` `rattle/*_{c,py,pyraw,kt,node,raw}` directories — matching the 17 glue directories (`moq_wire_*`, `snek_moq_*`, `courier_*`, `sessions_c`) that already use `generated = { from = "...", lang = "..." }` via [`snek/src/glue.rs`](/snek/src/glue.rs) — retire redundant shadow-port Kotlin glue crates (`moq_auth_kt`, `moq_track_kt`) after migrating any unique test coverage onto permanent fixtures, and add a fail-closed check refusing newly committed `.rt`/`.antt` files inside `# Written by snek ffi` glue directories, slashing FFI PR diff sizes from ~270 files down to `snek.toml` and `mir/` hashes.

Non-goals: replacing generated `.rt` FFI glue with direct `mir2llvm` trampolines (parked after [the direct trampoline spike](/docs/direct-mir2llvm-ffi-spike.md)), weakening any C/C++/Go/Swift/Python/Kotlin/Node test or ASan/TSan/replay coverage, or touching `rattle/kixel_node` (which is a MoQ shadow port, not an FFI glue crate).

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h PR audit, updated after `#756` added `tasks_node`):
- ✅ Convert all remaining committed generated FFI glue crates to `generated = { from = ..., lang = ... }`, prune redundant shadow-port glue directories to a minimal orthogonal fixture set, and add a fail-closed gate check refusing newly committed `.rt`/`.antt` files inside `# Written by snek ffi` glue directories so `ffi_runtime`/`snek-ffi` changes stop rewriting 30k+ lines of generated `.rt` files across 260–278-file PRs (rejected: keeping 23 committed `.rt` glue trees; reopening the direct-trampoline spike immediately).

Verified baseline on `main`:
- 17 FFI glue directories (`moq_wire_{c,py,pyraw,kt,node,node_raw}`, `snek_moq_{c,py,pyraw,kt}`, `courier_{c,py,pyraw,kt,node,node_raw}`, `sessions_c`) already declare `generated = { from = "...", lang = "..." }` in their `snek.toml` and commit **0 `.rt`/`.antt` files** — `snek/src/glue.rs` regenerates them on demand from the source crate's MIR and hashes their exact generated files into `mir/sources.sha256`.
- 23 FFI glue directories (`# Written by snek ffi`) still commit generated `.rt`/`.antt` files whole in Git (~31,000+ LOC): `boundary_{c,py,pyraw,raw}`, `moq_auth_kt`, `moq_track_kt`, `slab_{c,py,pyraw,kt,node,node_raw}`, `waits_{py,pyraw}`, `lent_{c,raw}`, `kept_{c,raw,node,node_raw}`, `gates_kt`, and `tasks_{node,node_raw}` (added by `#756`).

Implementation steps:

1. **Convert permanent fixture glue crates to `generated = { from = "...", lang = "..." }`:**
   - Migrate `boundary_{c,py,pyraw,raw}`, `kept_{c,raw,node,node_raw}`, `lent_{c,raw}`, `slab_{c,py,pyraw,kt,node,node_raw}`, `waits_{py,pyraw}`, `tasks_{node,node_raw}`, and `gates_kt` to declare `generated = { from = "...", lang = "..." }` in their `snek.toml` (handling multi-crate `snek-ffi/kotlin/gates` the same way `sessions_c` uses `from = "snek-ffi/replay/sessions"`).
   - Delete their committed `src/*.rt` and `proofs/*.antt` files from Git while verifying `snek prove --check` produces identical `mir/sources.sha256` and `mir/rpkg.sha256` hashes and `snek/src/glue.rs` catches any generator drift fail-closed.
   - Check whether any tests or `mir2llvm-tv/coverage.toml` read committed `.rt` paths directly and update them (and `quest.toml` via `just quest-paths`) to rely on `mir/` + `snek.toml` + generator sources.
2. **Add a fail-closed guard against committing new generated FFI glue sources:**
   - Extend `docs/catalog.py --check` or `scripts/quest_paths.py --check` (or `snek`'s repo/glue check) to fail loudly if any `rattle/*/snek.toml` marked `# Written by snek ffi` lacks `generated = { ... }` or commits `.rt`/`.antt` files under its directory, with a unit/negative-control test so future FFI PRs cannot re-introduce committed glue like `#756` did for `tasks_node`.
3. **Retire redundant shadow-port Kotlin glue directories (`moq_auth_kt`, `moq_track_kt`):**
   - `moq_auth` is already exercised in Kotlin through `snek_moq_kt` (`ffi/library.toml`). Migrate `snek-ffi/kotlin/test.sh`'s `ReadersTestKt` and `pump` visibility-skew check (`snek-ffi/kotlin/test.sh:73-75,122,136`) off frozen shadow-port `moq_track_kt` onto `gates_kt` or a minimal permanent fixture (`slab_kt`/`lent`), then delete `rattle/moq_auth_kt` and `rattle/moq_track_kt` (7,428 LOC plus their `mir/` bundles) and remove them from `FROZEN` in [`mir2llvm-tv/src/coverage/complete.rs`](/mir2llvm-tv/src/coverage/complete.rs) and [`mir2llvm-tv/coverage.toml`](/mir2llvm-tv/coverage.toml).
4. **Verification (proven vs tested):**
   - **Proven:** 64-bit MIR of all surviving FFI glue crates remains identically proved by Rattle via `snek/src/glue.rs` regeneration (`just prove --check`).
   - **Tested only:** negative control for the new committed-glue guard, `snek-ffi/test.sh`, `snek-ffi/python/test.sh`, `snek-ffi/kotlin/test.sh`, `snek-ffi/javascript/test.sh`, `snek-ffi/libraries.sh`, `just tv`, and full `just ci`.

## Related

- [Direct mir2llvm FFI trampoline spike](/docs/direct-mir2llvm-ffi-spike.md) - recorded 68,738 LOC glue footprint across generated FFI crates
- [Bound ffi_runtime freed handle nodes and prove its wait loops end](/quest/m13/bound-ffi-runtime-nodes-and-wait-proof.md) - benefits immediately from reduced FFI glue churn
