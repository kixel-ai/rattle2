# [M] Eliminate ffi_runtime >64 handle-pool overflow cliff and measure multi-thread Lane contention

## Goal

Once `moq-dev/moq#15067` lifts `m18`'s consumer-pull freeze and `#906` settles whether `ffi_runtime` keeps its seat-pool design (honoring the 2027-01-02 maintainer freeze decision in [`quest/m23/README.md:10`](/quest/m23/README.md)), first benchmark multi-threaded `Lane` read contention and >64-handle bursts (1/4/8/32 threads, 1–64 vs 65–1,000 live handles) in [`rattle/ffi_runtime`](/rattle/ffi_runtime), then replace the >64 `Box<Seated>` overflow cliff (measured 3.32× instruction blowup: `178 ns / 2,114 insns` vs `84 ns / 637 insns`) and any measured `Lane` contention bottleneck with a proved bounded-memory allocator/state machine in `rattle/ffi_runtime` (updating AnTT specs + `just mir --upload ffi_runtime`) without weakening PR `#837`'s ~1 byte/handle peak-memory bound or handle-epoch / ABA / double-free invariants.

Non-goals: starting `rattle/ffi_runtime` work ahead of `moq-dev/moq#15067` consumer pull or `#906`'s seat-pool verdict, weakening PR `#837`'s bounded memory reclamation after handle bursts, or leaving `rattle/ffi_runtime` invariants unproved.

## Plan

Verified baseline on `main`:
- [`rattle/ffi_runtime/README.md:83-92`](/rattle/ffi_runtime/README.md) documents the Neoverse-V3 measurement: single handle create+free is `72 ns / 521 insns`, whereas a 1,000-handle burst past the 64-entry free pool (`MOST_FREE = 64` behind `static FREE: Mutex<Vec<Full>>` in [`rattle/ffi_runtime/src/node.rt:102-104, 157-165`](/rattle/ffi_runtime/src/node.rt#L102-L104)) jumps to `178 ns / 2,114 insns` per handle (3.32× instructions vs `637 insns` before seats) due to `Box<Seated>` alloc/free under `Bench`'s `KeyedMutex<Table>` ([`rattle/ffi_runtime/src/bench.rt:36-64`](/rattle/ffi_runtime/src/bench.rt#L36-L64)).
- [`rattle/ffi_runtime/README.md:81`](/rattle/ffi_runtime/README.md) and [`rattle/ffi_runtime/src/lane.rt:115-182`](/rattle/ffi_runtime/src/lane.rt#L115-L182) confirm `Lane<T>` is unmeasured under multi-threaded read contention where every concurrent reader contends on one shared `AtomicU32` cache line (`load(Relaxed)` + `compare_exchange(..., AcqRel, Relaxed)` + `fetch_add(..., AcqRel)`).
- [`rattle/ffi_runtime/README.md:31-35, 62`](/rattle/ffi_runtime/README.md) records PR `#837` (`#720`)'s bounded-memory guarantee (~1 byte/handle retained after a 128,000-handle burst).

Implementation steps:

1. **Measure first (multi-thread `Lane` contention & >64-handle burst matrix):**
   - Run alternating A/B `swole bench` / `swole sim` benchmarks on `x86_64` and `aarch64` across 1, 4, 8, and 32 threads for both (a) handle create+free bursts of 1–64 vs 65–1,000 live handles and (b) concurrent read-only `Lane` borrows on a shared handle.
   - Compute expected hardware limits (uncontended atomic latency, cache-line ping-pong cost, allocator instructions per handle) to decide whether `Lane` also requires sharded/reader-local counters or whether eliminating the >64 `Box<Seated>` cliff is the dominant bottleneck.
2. **Redesign and prove bounded-memory pool / `Lane` improvements in `rattle/ffi_runtime`:**
   - Replace the >64 `Box<Seated>` overflow cliff (e.g., segmented/slabbed seat blocks with bounded reclamation or amortized batch recycle) and address any measured `Lane` contention bottleneck directly in [`rattle/ffi_runtime/src/`](/rattle/ffi_runtime/src) while preserving PR `#837`'s ~1 byte/handle peak-memory bound after burst drain.
   - Update all affected AnTT specs and proofs (`rattle/ffi_runtime/specs/{Benches,Nodes,lane}.antt`, `proofs/`) proving monotonic epochs (no ABA or stale borrow resurrection), double-free safety, concurrent lookup soundness, and bounded retention.
   - Refresh and upload committed MIR via `just mir --upload ffi_runtime` (and refresh any dependent generated FFI crate MIR as needed).
3. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** `rattle/ffi_runtime` proves cleanly with `just prove --check` and full `Allows.antt` / `Guarantee.antt` locks.
   - **SMT-validated (`mir2llvm-tv`):** `mir2llvm-tv` validates updated `ffi_runtime` MIR across covered targets.
   - **Tested only:**
     - Re-run the exact 1/4/8/32-thread and 1–64 vs 65–1,000 burst benchmarks (≥5 alternating A/B trials), updating [`rattle/ffi_runtime/README.md`](/rattle/ffi_runtime/README.md) with measured gains and keeping only proven wins.
     - Run the 128,000-handle peak-memory reclamation test (confirming PR `#837`'s bound does not regress), TSan/ASan concurrent stress tests, `snek-ffi` suites, `just fix`, and `nix develop --command quest gate just ci`.

## Waiting

- moq-dev/moq: [`#15067`](https://github.com/moq-dev/moq/issues/15067) (`rs/moq-ffi` cutover from UniFFI to `snek ffi` v2) enters active integration, lifting `m18`/`ffi_runtime`'s consumer-pull freeze recorded in [`quest/m23/README.md`](/quest/m23/README.md). Check `gh issue view 15067 --repo moq-dev/moq --json state` and active `moq-dev/moq` PRs.
- kixel-ai/snek: [`#906`](https://github.com/kixel-ai/snek/issues/906) settles whether `ffi_runtime` keeps its seat-pool design or is reshaped by direct `mir2llvm` FFI trampolines. Check `gh issue view 906 --repo kixel-ai/snek --json state,comments`.

## Closes

- [rattle/ffi_runtime: eliminate 3.3× handle-pool overflow blowup (>64 handles) and measure multi-threaded Lane contention](https://github.com/kixel-ai/snek/issues/991)

## Related

- [Re-evaluate direct mir2llvm FFI trampolines over pre-proved ffi_runtime when moq#15067 activates](https://github.com/kixel-ai/snek/issues/906) - settles whether `ffi_runtime` keeps its seat-pool architecture
- [Lower Order::Relaxed and ordered fences in mir2llvm, mir2rs, and mir2llvm-tv](/quest/m21/lower-relaxed-atomics-and-fences.md) - lowers relaxed atomics used in `Lane`
- [Support foreign extern "C" Rust staticlib drivers in snek ffi](/quest/m18/ffi-foreign-drivers.md) - sibling `m18` quest sharing the `moq-dev/moq#15067` consumer-pull gate

## Hosts

- linux - proves `rattle/ffi_runtime`, runs multi-thread `swole` benchmarks, TSan/ASan, `mir2llvm-tv`, and `just ci`
- x86_64
- aarch64
