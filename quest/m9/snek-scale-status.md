# [M] Sub-second snek status, O(V+E) Rust scheduler, and multi-crate check

## Goal

`snek status` completes in under 0.5 s wall-clock on a 500-crate (~6,500-step) workspace with nothing changed (down from 20 CPU-s on ~200 crates), `Session::next` scales in `O(V + E)` time, and multi-crate `snek check` preserves every selected crate's declared dependency closure.

Non-goals: replacing Rust `snek` with the native Rattle binary (tracked in [m12](/quest/m12/snek-native-rattle.md)), relaxing SHA-256 verification during `prove`, `mir` writes, or sandbox execution, or changing `snek` verdict semantics.

## Plan

Decided 2026-12-25: ✅ use a fast immutable metadata path (`stat()` on read-only `0444` cache objects) and a `(dev, ino, size, mtime, ctime)` source stat-cache for `snek status` while keeping full cryptographic SHA-256 verification on actual sandbox reads (`Store::file`), `prove`, `mir` writes, and explicit `snek cache verify` (rejected: mandatory full zstd decompression + SHA-256 of every cached object on every `status`; requiring Linux `fs-verity` strictly).

- **Event-driven `O(V + E)` scheduler ([`snek/src/session.rs`](/snek/src/session.rs)):**
  - Replace `Session::next`'s `O(S^2)` full-plan scan (which rebuilds `BTreeMap` inputs and re-hashes `resolve()` on every waiting step) with precomputed reverse edges (`waiters: Vec<Vec<StepId>>`), unresolved input counters (`remaining: Vec<usize>`), and rank-bucketed ready queues matching `Kind` priority order.
  - Compute and cache `Resolved` once when a step becomes ready (`remaining == 0`), propagate `State::Blocked` by BFS along `waiters` on failure, and preserve exact step order, waiting/missed/blocked states, and `Session::resolved(id)` diagnostics (`parity/tests/schedule` must agree step-for-step with `rattle/snek_schedule`).
- **Fix multi-crate `snek check` dependency loss ([`snek/src/main.rs`](/snek/src/main.rs)):**
  - In `Host::chains`, stop treating two or more slash-containing paths (such as `just check rattle/session_lists rattle/moq_session`) as one manual un-manifested chain that strips declared dependencies.
  - Resolve every manifest-backed folder (`self.ours(folder)`) through `self.chain(folder)` independently, deduplicating shared steps in `Plan` only when inputs and identity match. Reserve manual raw dependency chains for an explicit `--raw-chain` flag or non-manifest directories, refusing mixed manifest + raw selections loudly.
- **Sub-second `status` I/O and cache probing ([`snek/src/repo.rs`](/snek/src/repo.rs), [`snek/src/store.rs`](/snek/src/store.rs), [`snek/src/drive.rs`](/snek/src/drive.rs), [`Cargo.toml`](/Cargo.toml)):**
  - In `Repo::read`, stop writing source files to `scratch` temp files and re-reading `src/` back from `scratch` during `Policy::OnlyLook`; hash in-memory once and back repeated `status` runs with a local `(dev, ino, size, mtime_ns, ctime_ns) -> sha256` stat-cache (invalidating on any metadata change).
  - In `Store::look` for `Policy::OnlyLook`, check sealed step JSON and `stat()` existence/permissions of each referenced immutable `0444` object in `objects/<digest>.zst` instead of spawning one OS thread per step, taking 2,300+ `flock`s, and decompressing/SHA-256-hashing gigabytes of `.zst` into `io::sink()`. Replace per-lookup `scope.spawn` in `drive::run` with a bounded worker pool (or inline batch lookup for `OnlyLook`).
  - Keep full SHA-256 verification on `Store::file` (actual sandbox input materialization), `prove`, `mir` writes, and add `snek cache verify` for explicit full-store integrity scrubbing.
  - Add `[profile.dev.package.snek] opt-level = 1` in [`Cargo.toml`](/Cargo.toml) (matching existing `snek_*` crate profiles) so `rattle/snek.sh` no longer runs `snek` at `opt-level = 0`.
- **Verification (tested, not proven):**
  - Benchmark warm `snek status` and 4-job cold schedule simulation before and after on the full workspace (~200+ crates) and on a synthetic 500-crate / ~6,500-step DAG fixture, verifying `<0.5 s` warm `status` at 500 crates.
  - Add regression tests for multi-crate `snek check` (parent+child in both orders, diamond shared dep, unrelated roots, and genuinely missing dep) verifying identical task outcomes to separate invocations.
  - Plant mistakes in `snek/planted.py`: corrupt step JSON, missing cache object, stale stat-cache entry after file edit with unchanged size, and dropped transitive dependency on multi-crate `check` — confirm every one is caught.

## Closes

- [snek status spends most of its time in Session::next](https://github.com/kixel-ai/rattle2/issues/246)
- [snek check: a crate loses its dependencies if a program on it is given too](https://github.com/kixel-ai/rattle2/issues/273)

## Related

- [Direct bwrap sandbox launcher, decoupled cache key, and weighted parallelism](/quest/m9/snek-direct-bwrap.md) - companion scaling work for parallel proof execution
- [Eliminate quadratic and cubic loops in proven rattle/snek_* crates](/quest/m12/snek-rattle-scale.md) - brings the same `O(V + E)` scaling to the proven Rattle core
- [Move snek's core to a native Rattle binary](/quest/m12/snek-native-rattle.md) - switches default execution once native core matches both semantics and speed
