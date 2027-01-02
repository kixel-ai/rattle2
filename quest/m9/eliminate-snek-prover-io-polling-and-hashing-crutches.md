# [M] Eliminate snek prover zero-fill churn, flock polling, and per-object curl spawns

## Goal

Remove concrete I/O, hashing, synchronization, and networking crutches across `snek`, [`rattle/snek_runner`](/rattle/snek_runner), and `snek fetch`/`upload` — avoiding 100 MB per-run executable copies via hard-link pinning, streaming L1-sized buffers in `snek_runner` instead of allocating 112–256 MiB zero-filled buffers, replacing 1 ms / 200 ms `flock` polling loops with OS-blocking synchronization, replacing per-object `curl` subprocesses with pooled HTTP/2 transfers, and parallelizing Rattle unit tests and cache compression/GC.

Non-goals: weakening proof-step sealing or `snek_runner`'s trust boundary (`harden-snek-runner-process-and-sealing.md` handles C-axiom hardening), changing `Toolchain.worker` or `worker.rs:59` executable digest handling (already owned by in-flight PR `#987` / [`decouple-worker-digest-from-snek-binary.md`](/quest/m9/decouple-worker-digest-from-snek-binary.md)), adding hardware SHA-NI/SHA2 intrinsics to `rattle/sha256` (tracked in `quest/m21/adopt-wave1-fork-stdlib.md`), or weakening crash/SIGKILL slot release invariants.

## Plan

Decided 2027-01-02 (maintainer, `/quest-plan` root-causes & physics-limits audit):
- ✅ Eliminate 100 MB per-run `snek` binary copying (`runner.rs:345`), 112–256 MiB zero-filled buffers and duplicate input checks in `rattle/snek_runner`, busy-poll `flock` loops in `cores.rs`/`heavy.rs`, per-object `curl` subprocesses in `http.rs`/`mir.rs`, and serial `#[test]`/`Store::pack`/`collect` loops (rejected: keeping polling loops, 256 MiB buffer allocations, redundant executable copies, and per-object TLS handshakes as acceptable overhead).

Verified baseline on `main`:
- **Full executable copy per run ([`snek/src/runner.rs:341-345`](/snek/src/runner.rs#L341-L345)):** runs `std::fs::copy(executable, &worker)` on every `snek` invocation to pin the inode instead of hard-linking on the same filesystem (with copy fallback only on `EXDEV` / writable / Windows).
- **`rattle/snek_runner` zero-fill churn & double-check ([`rattle/snek_runner/src/compiler.rt:45-58`](/rattle/snek_runner/src/compiler.rt#L45-L58), [`rattle/snek_runner/src/library.rt:14-15, 97-105`](/rattle/snek_runner/src/library.rt#L97-L105), [`rattle/snek_runner/src/job.rt:86, 108, 130-134, 211-225`](/rattle/snek_runner/src/job.rt#L86-L134)):**
  - `compiler.rt` allocates & zero-fills ~14 MiB per worker (~112 MiB total); `library.rt` allocates & zero-fills `Vec::<u8>::zeroed(16 MiB)` across `THREADS = 16` (up to 256 MiB RAM + page-fault/zero-fill cost) instead of streaming through a reusable 64 KiB L1-sized buffer.
  - `job.rt:108` calls `shared.check(digest)` a second time inside `Job::direct` right after `Job::run` (`L86`) already verified every input.
  - `job.rt:130-134, 211-225` reads entire step output files into memory (`Vec<u8>`), writes them to scratch, and hashes them in memory instead of streaming copy+SHA-256 in a single 64 KiB pass.
- **`Store` buffer churn & serial loops ([`snek/src/store.rs:703-726, 845`](/snek/src/store.rs#L845), [`snek/src/store/collect.rs:129-174`](/snek/src/store/collect.rs#L129-L174)):** `store::copy` allocates a fresh 1 MiB `BufReader` even for tiny receipts; `Store::pack` compresses step outputs sequentially; `collect` scans/parses all receipts on one thread.
- **Busy-poll `flock` loops ([`snek/src/cores.rs:51-91`](/snek/src/cores.rs#L51-L91), [`snek/src/heavy.rs:74-114`](/snek/src/heavy.rs#L74-L114)):**
  - `cores.rs` serializes behind a `turn` lockfile and scans `0..count` lockfiles with `sleep(1ms)` under contention.
  - `heavy.rs` loops opening and non-blocking `flock`ing all `N` slot files every `200ms` via `Condvar::wait_timeout`.
- **Per-object `curl` subprocesses & serial `#[test]` ([`snek/src/http.rs:40-103`](/snek/src/http.rs#L40-L103), [`snek/src/mir.rs:273-364`](/snek/src/mir.rs#L273-L364), [`snek/src/sandbox/run.rs:116-163`](/snek/src/sandbox/run.rs#L116-L163)):**
  - `snek fetch` / `upload --check` spawns a fresh `curl` process per object (full TCP + TLS handshake per object, strict 16-object join barriers in `mir.rs:277`).
  - `sandbox/run.rs` executes every Rattle `#[test]` case sequentially in a loop.

Implementation steps:

1. **Eliminate unnecessary executable copies on runner startup:**
   - In [`snek/src/runner.rs:341-345`](/snek/src/runner.rs#L341-L345), attempt `fs::hard_link` first when pinning the immutable executable into `store.scratch()`, falling back to `fs::copy` only on `EXDEV`, non-Unix, or writable-inode risk (confirming concurrent rebuilds that atomically replace the binary cannot mutate the pinned inode).

2. **Stream hashing and outputs in `rattle/snek_runner` and `snek/src/store.rs`:**
   - Add an incremental streaming `Hasher` (`update(&mut self, &[u8])` + `finish(self) -> Digest`) to [`rattle/sha256`](/rattle/sha256) with FIPS 180-4 equivalence proof against `specs.sha256`, and route one-shot `sha256::sha256` through it (or add a covered `mir2llvm-tv` subject reaching `Hasher::update`/`finish`) so the streaming implementation is exercised by `mir2llvm-tv/coverage.toml` rather than untested in `just tv`.
   - Update [`rattle/snek_runner/src/compiler.rt`](/rattle/snek_runner/src/compiler.rt), [`library.rt`](/rattle/snek_runner/src/library.rt), and [`job.rt`](/rattle/snek_runner/src/job.rt) to stream reads/copies through fixed 64 KiB buffers, remove the duplicate `shared.check(digest)` at `job.rt:108`, and keep `rattle/snek_runner/snek_runner.verdict.axioms` unchanged. Re-prove `rattle/sha256` and `rattle/snek_runner` and refresh committed MIR (`just mir --upload`).
   - Right-size `store::copy` (`64 KiB` stack buffer or `io::copy` without allocating 1 MiB for tiny receipts), parallelize multi-output zstd compression in `Store::pack`, and parallelize receipt scanning in `store/collect.rs`.

3. **Replace busy-poll `flock` loops with kernel-blocking, crash-safe synchronization:**
   - Replace `snek/src/cores.rs`'s 1 ms `sleep` + `O(count)` `flock` scan with a kernel-blocking crash-safe primitive (e.g., POSIX SysV `semop` with `SEM_UNDO` — kernel automatically releases slots on `SIGKILL` with zero polling — or blocking `flock` wait / eventfd+pipe jobserver where crash-safety is proved by `SIGKILL` tests, preserving macOS + Linux support).
   - Replace `snek/src/heavy.rs`'s 200 ms polling loop with the same OS-blocking crash-safe primitive (keeping `snek __slot` `exec` inheritance and `SIGKILL` release tests in `snek/src/heavy.rs` passing 100%).

4. **Pool HTTP/2 transfers and parallelize Rattle unit tests:**
   - Replace per-object `curl` process spawning and strict 16-object join barriers in [`snek/src/http.rs`](/snek/src/http.rs) and [`snek/src/mir.rs`](/snek/src/mir.rs) with connection-reusing HTTP/2 transfers over a dynamic worker queue (e.g. a persistent `curl --parallel` / multi-URL batch or pooled HTTPS client preserving `--proto =https`, `--max-filesize`, `--max-redirs 3`, and zero credential env leakage).
   - Parallelize independent `#[test]` invocations in [`snek/src/sandbox/run.rs:116-163`](/snek/src/sandbox/run.rs#L116-L163) (preserving deterministic output ordering in the report file, matching `interpret.rs`).

5. **Measure against hardware limits:**
   - Run ≥5 alternating A/B trials via `quest gate` measuring: `snek_runner` startup RSS and compiler/stdlib verify wall time, runner startup copy latency, `cores`/`heavy` contended handoff latency (target: zero wakeups/sec while waiting, sub-ms handoff), and cold `snek fetch` / `snek upload --check` latency across 50+ objects. Keep only measured gains.

6. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** streaming `rattle/sha256` proved equivalent to FIPS 180-4 `specs.sha256`; re-proved `rattle/snek_runner` (conditional on its unchanged `snek_runner.verdict.axioms`).
   - **SMT-validated (`mir2llvm-tv`):** covered consumers in `mir2llvm-tv/coverage.toml` that reach `rattle/sha256` (e.g. `snek_standing` via `sha256::sha256` delegating through `Hasher`, or a dedicated covered fixture reaching `Hasher::update`/`finish`) pass `just tv`; `rattle/snek_runner` itself is not a `mir2llvm-tv` subject (verified via x86-model on `x86_64-linux` and tested via hosted `mir2llvm` on ARM64).
   - **Tested only:** `SIGKILL` slot-release and contention tests for `cores.rs` and `heavy.rs` (Linux + macOS), `rattle/test_runner.sh`, `snek/tests/standalone.sh`, HTTP redirect/size-limit/TLS negative controls in `snek/src/http.rs`, parallel `sandbox/run.rs` test-order determinism, ≥5 alternating A/B trials, and `nix develop --command just ci`.

## Related

- [Harden snek_runner process.c C-axioms, input sealing, and symlink checks](/quest/m12/harden-snek-runner-process-and-sealing.md) - sibling `rattle/snek_runner` changes; keep C axioms aligned
- [Complete SHA-256 backend acceleration after fork pin](/quest/m21/adopt-wave1-fork-stdlib.md) - pairs streaming L1 buffers with hardware SHA-NI/SHA2
- [Decouple Toolchain.worker from /proc/self/exe to stop invalidating 395 proof-suite steps on unrelated snek edits](/quest/m9/decouple-worker-digest-from-snek-binary.md) - in-flight PR `#987` touching `Toolchain.worker`
- [Port snek CLI proving and store to native Rattle](/quest/m24/rattle-snek-cli-proving-and-store.md) - native Rattle port inherits streaming store + blocking sync

## Hosts

- linux - verifies `snek_runner` proofs, `SIGKILL` sync tests, and benchmarks
- x86_64 - re-proves `rattle/sha256` and `rattle/snek_runner`, refreshes `mir/`
- aarch64 - verifies ARM64 hosted runner and `just ci`
- macos - verifies blocking `cores`/`heavy` sync portability on Darwin
