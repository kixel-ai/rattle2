# [M] Cut warm snek prove --check and snek fetch overhead without weakening proof trust

## Goal

Reduce warm unchanged `snek prove --check` from ~79.3 s wall / 88.7 CPU-s to `<0.5 s` (and 1-crate incremental `prove --check` by 3×+) and warm `snek fetch` from ~2.3 s to `<0.2 s`, while keeping full cryptographic SHA-256 verification for changed proofs, sandbox reads, and `just mir --write`, and never trusting another host's proof results.

Non-goals: duplicating `Policy::OnlyLook` (`snek status`) stat-caching or `O(V+E)` scheduler work (owned by [`snek-scale-status`](/quest/m9/snek-scale-status.md)), trusting remote hosts' proof passes via `quest` task cache, or requiring a cross-repo `cache = "local"` feature in `kixel-ai/quest`.

## Plan

Decided 2026-12-25:
- ✅ Keep full cryptographic SHA-256 verification on `Store::look` / `Store::file` when `prove --check` verifies a changed tree, paired with (a) short-circuiting and parallelizing `Host::keep_answers`, (b) lazy in-memory `Repo::read` materialization, (c) a strictly **host-local** unchanged-tree pass stamp for `snek prove --check` (never shared across hosts, bypassed by `--afresh` / `RATTLE2_NO_CACHE`), and (d) a verified-object stat-cache on `Mirs::renew` for `snek fetch` (rejected: relaxing `Store::look` SHA-256 during `prove` on changed trees; rejected: adding `cache = "local"` to `kixel-ai/quest` as an external blocker).

Implementation:

- **Short-circuit and parallelize `Host::keep_answers` ([`snek/src/main.rs`](/snek/src/main.rs)):**
  - In `Host::keep_answers` (currently sequential across all 55 kept programs, calling `Package::read`, `pkg::text`, and `mirs.add(&json)` -> `mirs.renew()` on every run), when `answers == Answers::Check`, the `printed` and all `ran` steps are `State::Reused`, `sources_after == before.sources`, and the committed `rattle/<folder>/mir/rpkg.sha256` already records the exact cached `printed` digest alongside matching `cases.txt`, `sources.sha256`, `shown.mir` (if any), and every `ran` output digest (with `mirs.path(program)` valid), skip reading/parsing the full `.rpkg` JSON and skip `pkg::text` and `mirs.add` — while still including each `[c]` crate's `imports.axioms` file digest in the short-circuit check (or always running `c::check` whenever `imports.axioms` or the interface digest differs).
  - Parallelize the remaining `keep_answers` checks across crates with `std::thread::scope`.
- **Lazy `Repo::read` materialization and bounded lookup pool ([`snek/src/repo.rs`](/snek/src/repo.rs), [`snek/src/drive.rs`](/snek/src/drive.rs)):**
  - In `Repo::read`, hash crate `.rt`/`.antt` files in memory without eagerly copying every file of all 218 crates into `~/.cache/snek/runs/<tmp>/` temp files; materialize input files into the run's scratch directory lazily only when a step actually misses and runs (`Order::Run`).
  - In `drive::run`, replace per-step `scope.spawn` for `Order::Look` with a bounded worker pool (e.g., `available_parallelism()`).
- **Strictly host-local unchanged-tree pass stamp for `snek prove --check` ([`snek/src/main.rs`](/snek/src/main.rs), [`snek/src/store.rs`](/snek/src/store.rs)):**
  - Compute a deterministic host-local tree digest covering: the bytes of the running `snek` binary (`/proc/self/exe` on Linux, as a build may have replaced its file), `sandbox.digest()`, `toolchain` (compiler SHA-256, stdlib hash, checkout commit), root [`snek.toml`](/snek.toml), every host/sandbox driver file the run reads ([`rattle/print.sh`](/rattle/print.sh), [`rattle/interpret.sh`](/rattle/interpret.sh), [`rattle/steps.py`](/rattle/steps.py), `rattle/mirtext/**`, `rattle/interpret/**`), every crate's source/manifest/foreign/`imports.axioms` file hashes (already hashed in memory), and every kept program's committed `mir/` and `lines.sha256` hashes.
  - Record a pass marker under `~/.cache/snek/checked/<digest>` after a full `prove --check` succeeds on **this host** (never uploaded or fetched from any remote cache, pruned alongside store GC, and ignored whenever `--afresh`, `RATTLE2_NO_CACHE`, or explicit crate arguments are passed). On a hit where `rattle/toolchain.sh` and `rattle/zlib/check.sh` pass, return immediately in `<0.5 s`.
- **Verified-object stat-cache for `Mirs::renew` (`snek fetch`) ([`snek/src/mir.rs`](/snek/src/mir.rs)):**
  - Record `(dev, ino, size, mtime_ns, ctime_ns, mode)` after verifying a `.rpkg.zst` or `.lines` file's full SHA-256 on download or miss; on subsequent `Mirs::renew` calls (such as `[setup.mir]` `snek fetch`), skip full zstd decompression + SHA-256 when metadata matches, falling back to full decompression + SHA-256 on any mismatch or missing entry (keeping full SHA-256 on `Mirs::read` when a consumer actually opens the bytes). Because `Mirs::renew` calls `set_modified(SystemTime::now())` for `snek cache prune`, re-record the updated metadata immediately after touching `mtime` (or only touch `mtime` when older than e.g. 1 hour and re-record right after) so the stat-cache stays hot across consecutive runs.
- **Verification (tested, not proven):**
  - Benchmark warm unchanged `snek prove --check`, 1-crate edited `snek prove --check`, and warm `snek fetch` via `quest gate` before and after.
  - Add negative unit/integration tests covering: tampered `mir/rpkg.sha256` or `mir/cases.txt` caught by `keep_answers` short-circuit, edited `rattle/c_abi_models/imports.axioms` caught by both `keep_answers` and the host-local `checked/` stamp, modified `.rt` file busting the host-local `checked/` stamp, `chmod u+w` + in-place byte flip busting `Mirs::renew`'s stat-cache (and two back-to-back `Mirs::renew` calls hitting the stat-cache despite `mtime` renewal), and `--afresh` / `RATTLE2_NO_CACHE=1` bypassing the host-local stamp.
  - Run `just ci` and `just test-prove`.

## Hosts

- linux - `snek prove --check` and `just test-prove` require Rattle on x86-64 Linux
- x86_64

## Related

- [Sub-second snek status, O(V+E) weighted Rust scheduler, and multi-crate check](/quest/m9/snek-scale-status.md) - complementary `Policy::OnlyLook` (`snek status`) stat-cache and scheduler upgrade
