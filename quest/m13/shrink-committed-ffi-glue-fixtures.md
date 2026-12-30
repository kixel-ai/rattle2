# [S] Shrink committed generated FFI glue fixtures and convert remaining glue crates to generated mode

## Goal

Eliminate the ~30,149 lines of committed generated `.rt` and `.antt` FFI glue files across the 16 still-committed `rattle/*_{c,py,pyraw,kt,node}` directories — matching the 10 glue directories (`moq_wire_*`, `snek_moq_*`, `sessions_c`) that already use `generated = { from = "...", lang = "..." }` via [`snek/src/glue.rs`](/snek/src/glue.rs) — and retire redundant shadow-port Kotlin glue crates (`moq_auth_kt`, `moq_track_kt`) after migrating any unique test coverage onto permanent fixtures, slashing FFI PR diff sizes from ~270 files down to `snek.toml` and `mir/` hashes.

Non-goals: replacing generated `.rt` FFI glue with direct `mir2llvm` trampolines (parked after [the direct trampoline spike](/docs/direct-mir2llvm-ffi-spike.md)), weakening any C/C++/Go/Swift/Python/Kotlin/Node test or ASan/TSan/replay coverage, or touching `rattle/kixel_node` (which is a MoQ shadow port, not an FFI glue crate).

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h PR audit):
- ✅ Convert all remaining committed generated FFI glue crates to `generated = { from = ..., lang = ... }` and prune redundant shadow-port glue directories to a minimal orthogonal fixture set so `ffi_runtime`/`snek-ffi` changes stop rewriting 30k+ lines of generated `.rt` files across 260–278-file PRs (rejected: keeping 16 committed `.rt` glue trees; reopening the direct-trampoline spike immediately).

Verified baseline on `main`:
- 10 FFI glue directories (`moq_wire_{c,py,pyraw,kt,node}`, `snek_moq_{c,py,pyraw,kt}`, `sessions_c`) already declare `generated = { from = "...", lang = "..." }` in their `snek.toml` and commit **0 `.rt`/`.antt` files** — `snek/src/glue.rs` regenerates them on demand from the source crate's MIR and hashes their exact generated files into `mir/sources.sha256`.
- 16 FFI glue directories still commit **30,149 lines** of generated `.rt`/`.antt` files whole in Git: `boundary_{c,py,pyraw}` (12,050 LOC), `moq_auth_kt` (4,466 LOC), `moq_track_kt` (2,962 LOC), `slab_{c,py,pyraw,kt,node}` (5,430 LOC), `waits_{py,pyraw}` (1,556 LOC), `lent_c` (1,234 LOC), `kept_{c,node}` (1,727 LOC), and `gates_kt` (724 LOC).

Implementation steps:

1. **Convert permanent fixture glue crates to `generated = { from = "...", lang = "..." }`:**
   - Migrate `boundary_{c,py,pyraw}`, `kept_{c,node}`, `lent_c`, `slab_{c,py,pyraw,kt,node}`, `waits_{py,pyraw}`, and `gates_kt` to declare `generated = { from = "...", lang = "..." }` in their `snek.toml` (handling multi-crate `snek-ffi/kotlin/gates` the same way `sessions_c` uses `from = "snek-ffi/replay/sessions"`).
   - Delete their committed `src/*.rt` and `proofs/*.antt` files from Git while verifying `snek prove --check` produces identical `mir/sources.sha256` and `mir/rpkg.sha256` hashes and `snek/src/glue.rs` catches any generator drift fail-closed.
   - Check whether any tests or `mir2llvm-tv/coverage.toml` read committed `.rt` paths directly and update them (and `quest.toml` / `scripts/quest_paths.py`) to rely on `mir/` + `snek.toml` + generator sources.
2. **Retire redundant shadow-port Kotlin glue directories (`moq_auth_kt`, `moq_track_kt`):**
   - `moq_auth` is already exercised in Kotlin through `snek_moq_kt` (`ffi/library.toml`). Migrate `snek-ffi/kotlin/test.sh`'s `ReadersTestKt` and `pump` visibility-skew check (`snek-ffi/kotlin/test.sh:73-75,122,136`) off frozen shadow-port `moq_track_kt` onto `gates_kt` or a minimal permanent fixture (`slab_kt`/`lent`), then delete `rattle/moq_auth_kt` and `rattle/moq_track_kt` (7,428 LOC plus their `mir/` bundles).
3. **Verification (proven vs tested):**
   - **Proven:** 64-bit MIR of all surviving FFI glue crates remains identically proved by Rattle via `snek/src/glue.rs` regeneration (`just prove --check`).
   - **Tested only:** `snek-ffi/test.sh`, `snek-ffi/python/test.sh`, `snek-ffi/kotlin/test.sh`, `snek-ffi/javascript/test.sh`, `snek-ffi/libraries.sh`, `just tv`, and full `just ci`.

## Related

- [Direct mir2llvm FFI trampoline spike](/docs/direct-mir2llvm-ffi-spike.md) - recorded 68,738 LOC glue footprint across generated FFI crates
- [Bound ffi_runtime freed handle nodes and prove its wait loops end](/quest/m13/bound-ffi-runtime-nodes-and-wait-proof.md) - benefits immediately from reduced FFI glue churn
- [Derive and check the paths of quest.toml mechanically](/quest/m9/generate-quest-toml-paths.md) - updates `quest.toml` paths cleanly once directories are shrunk
