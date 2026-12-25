# [M] Sub-second snek status, O(V+E) weighted Rust scheduler, and multi-crate check

## Goal

`snek status` completes in under 0.5 s wall-clock on a 500-crate (~6,500-step) workspace with nothing changed (down from 20 CPU-s on ~200 crates), `Session::next` scales in `O(V + E)` time with step-weighted concurrency budgets, and multi-crate `snek check` preserves every selected crate's declared dependency closure without breaking existing mixed-chain scripts.

Non-goals: replacing Rust `snek` with the native Rattle binary (tracked in [m12](/quest/m12/snek-native-rattle.md)), relaxing SHA-256 verification during `prove`, `mir` writes, or sandbox execution, or changing `snek` proof-verdict rules.

## Plan

Decided 2026-12-25: ✅ use a verified-object stat-cache (`(dev, ino, size, mtime_ns, ctime_ns, mode)` recorded after a real SHA-256 hash) and a source stat-cache for `snek status` while keeping full cryptographic SHA-256 verification on cache misses/metadata mismatches, actual sandbox reads (`Store::file`), `prove`, `mir` writes, and explicit `snek cache verify` (rejected: mandatory full zstd decompression + SHA-256 of every cached object on every `status`; requiring Linux `fs-verity` strictly).

- **Event-driven `O(V + E)` weighted scheduler ([`snek/src/session.rs`](/snek/src/session.rs), [`snek/src/drive.rs`](/snek/src/drive.rs)):**
  - Replace `Session::next`'s `O(S^2)` full-plan scan (which rebuilds `BTreeMap` inputs and re-hashes `resolve()` on every waiting step) with precomputed reverse edges (`waiters: Vec<Vec<StepId>>`), unresolved input counters (`remaining: Vec<usize>`), and rank-bucketed ready queues matching `Kind` priority order.
  - Compute and cache `Resolved` once when a step becomes ready (`remaining == 0`), propagate `State::Blocked` by BFS along `waiters` on failure, and preserve exact step order, waiting/missed/blocked states, and `Session::resolved(id)` diagnostics (`parity/tests/schedule` must agree step-for-step with `rattle/snek_schedule`).
  - Generalize the flat `jobs` cap inside `Session` into a deterministic step-weight budget (`running_weight + weight <= budget`), keeping `Session::new(..., jobs)` as uniform weight `1` for existing `parity/tests/schedule` parity while `drive.rs` supplies heavy (`Kind::Theorem`, `Kind::Trial`) vs light (`Interface`, `Bodies`, `Contracts`, `Typing`, `Print`, `Answers`, `Verdict`) weights so light steps fan out across cores without exceeding peak 8 GB `theorem` RAM headroom. [The proven-core scaling quest](/quest/m12/snek-rattle-scale.md) brings the exact same weighted budget and parity tests into `rattle/snek_schedule` before `m12` cuts over.
- **Fix multi-crate `snek check` dependency loss without breaking ordered-chain callers ([`snek/src/main.rs`](/snek/src/main.rs)):**
  - Limit independent per-crate manifest chain resolution in `Host::chains` strictly to **`snek check`** (what [#273](https://github.com/kixel-ai/rattle2/issues/273) reports), **`snek status`**, and **plain `snek prove`** (`Mode::Prove { executable: None }`) when **every** given folder path has a `snek.toml` (`folders.iter().all(|it| self.ours(it).is_some())`), resolving each crate via `self.chain(folder)` and deduplicating shared steps in `Plan` only when inputs and identity match.
  - Keep today's explicit ordered-chain behavior for **every last-crate-only `prove` mode** (`--executable`, `--o3`, `--tests`, `--unproved`, `--foreign`, `--image`) — preserving all-manifest ordered-chain callers including `rattle/fanout.sh`, `rattle/mir2wasm.sh`, `rattle/wait.sh`, `rattle/lockdown/test.sh`, and `rattle/test.sh:350` — AND whenever any selection contains a non-manifest folder (preserving `rattle/kongest.sh`, `rattle/kuic_packets.sh`, `rattle/native_bench.sh`, `rattle/migrate.sh`, `.agents/skills/rattle/SKILL.md`, and `rattle/GUIDE.md`).
- **Sub-second `status` I/O and verified-object stat-cache ([`snek/src/repo.rs`](/snek/src/repo.rs), [`snek/src/store.rs`](/snek/src/store.rs), [`snek/src/drive.rs`](/snek/src/drive.rs), [`Cargo.toml`](/Cargo.toml), [`README.md`](/README.md)):**
  - In `Repo::read`, stop writing source files to `scratch` temp files and re-reading `src/` back from `scratch` during `Policy::OnlyLook`; hash in-memory once and back repeated `status` runs with a local `(dev, ino, size, mtime_ns, ctime_ns) -> sha256` stat-cache (invalidating on any metadata change).
  - In `Store::look` for `Policy::OnlyLook`, check sealed step JSON and validate each referenced object against a local verified-object stat-cache recording `(dev, ino, size, mtime_ns, ctime_ns, mode)` after a real SHA-256 verification (recorded when written by `Store::keep` or after verifying on a cache miss). Any missing entry or metadata mismatch (including `chmod u+w` + in-place byte flips as in `rattle/test.sh`) triggers a full zstd decompress + SHA-256 re-hash, keeping `rattle/test.sh`'s corruption check green while skipping gigabytes of redundant decompression on unchanged objects. Update `README.md` where it describes cache checking to state this verified-object stat-cache assumption explicitly (silent offline bit-rot without metadata change is caught on sandbox read, `prove`, or `snek cache verify`).
  - Replace per-lookup `scope.spawn` in `drive::run` with a bounded worker pool (or inline batch lookup for `OnlyLook`) instead of spawning one OS thread per step.
  - Keep full SHA-256 verification on `Store::file` (actual sandbox input materialization), `prove`, `mir` writes, and add `snek cache verify` for explicit full-store integrity scrubbing.
  - Add `[profile.dev.package.snek] opt-level = 1` in [`Cargo.toml`](/Cargo.toml) (matching existing `snek_*` crate profiles) so `rattle/snek.sh` no longer runs `snek` at `opt-level = 0`.
- **Verification (tested, not proven):**
  - Benchmark warm `snek status` and 4-job / weighted cold schedule simulation before and after on the full workspace (~200+ crates) and on a synthetic 500-crate / ~6,500-step DAG fixture, verifying `<0.5 s` warm `status` at 500 crates.
  - Add regression tests for multi-crate `snek check` and plain `snek prove` (parent+child in both orders, diamond shared dep, unrelated roots, genuinely missing dep), for all-manifest last-crate-only modes (`prove --executable` / `--tests` matching `rattle/fanout.sh`, `rattle/mir2wasm.sh`, `rattle/wait.sh`, `rattle/lockdown/test.sh`, and `rattle/test.sh:350`), and for mixed manifest+non-manifest ordered chains (`rattle/kio ... rattle/parity`), confirming every existing script stays intact.
  - Verify `rattle/test.sh` passes unchanged (including the in-place byte-flip corruption check on `objects` and `unpacked`).
  - Add negative unit/integration tests in `snek` covering corrupt step JSON, damaged cache object (`chmod` + byte flip), missing cache object, stale stat-cache entry after file edit with unchanged size, and dropped transitive dependency on multi-crate `check` — confirm every one is caught (`snek/planted.py` is deleted by [`delete-mutants`](/quest/m9/test-purge/delete-mutants.md)).

## Closes

- [snek status spends most of its time in Session::next](https://github.com/kixel-ai/rattle2/issues/246)
- [snek check: a crate loses its dependencies if a program on it is given too](https://github.com/kixel-ai/rattle2/issues/273)

## Related

- [Direct bwrap sandbox launcher and decoupled sealed-spec cache key](/quest/m9/snek-direct-bwrap.md) - companion scaling work for race-free parallel sandboxes
- [Eliminate quadratic and cubic loops in proven rattle/snek_* crates](/quest/m12/snek-rattle-scale.md) - brings the same `O(V + E)` weighted scheduler to the proven Rattle core
- [Move snek's core to a native Rattle binary](/quest/m12/snek-native-rattle.md) - switches default execution once native core matches both semantics and speed
