# [M] Re-evaluate direct mir2llvm FFI trampolines over pre-proved ffi_runtime

## Goal

When [`moq-dev/moq#15067`](https://github.com/moq-dev/moq/issues/15067) enters active integration, build the smallest `slab_c`-free direct `mir2llvm` C library over a newly proved type-erased `ffi_runtime` core, add fault-injected `mir2llvm-tv` validation of borrow/end/free linear obligations, measure build speed, call latency, binary size, and maintenance cost against generated `.rt` glue, and make a final Go/No-Go call (retaining generated `.rt` glue until direct trampolines are proven superior on measured engineering merit).

Non-goals: cutting over all seven native languages inside this prototype quest (a Go verdict spawns a dedicated `[L]` cutover quest), running the prototype while `m18` is frozen behind `moq-dev/moq#15067`, or justifying cutover on the closed `kixel-ai/rattle#12` premise.

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-import` for [`#906`](https://github.com/kixel-ai/snek/issues/906)):
- ✅ Plan as a `[M]` `Waiting` quest in `m18` gated on [`moq-dev/moq#15067`](https://github.com/moq-dev/moq/issues/15067) entering active integration, explicitly correcting `#906`'s two stale premises (`kixel-ai/rattle#12` was already closed in `kixel-ai/rattle#20`, and PR `#828` already eliminated committed glue bloat via `generated = { from = ..., lang = ... }`) so the Go/No-Go decision rests on build speed, call latency, maintenance cost (~7k LOC in `snek-ffi/src/rattle` + `snek/src/glue.rs`), and `m24` Wave 3 port avoidance (rejected: running the spike now while `m18` is frozen; closing `#906` as Won't Fix and dropping `VISION.md`'s explicit direct-trampoline target before `moq#15067` activates).

Verified baseline on `main`:
- [`VISION.md`](/VISION.md) (line 11) still targets retiring generated `.rt` FFI boilerplate whenever direct `mir2llvm` + `mir2llvm-tv` trampolines beat it.
- [`docs/direct-mir2llvm-ffi-spike.md`](/docs/direct-mir2llvm-ffi-spike.md) (lines 3–7, 29–37, and 62–116) recorded No-Go on 2026-12-28 solely because no direct library was built ("does not disprove the direct path") and no fault-injected `mir2llvm-tv` controls covered `Borrow::begin`, `Near::begin`, `end()` rollback, or `free_with` linear obligations.
- **Stale premises corrected:**
  1. `kixel-ai/rattle#12` (~3,000-function AnTT crate ceiling cited in `#906`) is **closed** (resolved in `kixel-ai/rattle#20`; see [`VISION.md`](/VISION.md) line 15 and [`quest/m19/README.md`](/quest/m19/README.md) line 32).
  2. PR [`#828`](https://github.com/kixel-ai/snek/pull/828) ([`quest/m13/README.md`](/quest/m13/README.md), 2026-12-30 maintainer decision) already replaced committed generated FFI glue directories with `generated = { from = ..., lang = ... }`, eliminating the 61k-LOC Git bloat that existed during the 2026-12-28 spike.
- [`quest/m18/README.md`](/quest/m18/README.md) (2026-12-30 and 2027-01-01 maintainer decisions) freezes `m18` feature work until [`moq-dev/moq#15067`](https://github.com/moq-dev/moq/issues/15067) activates.

Implementation steps:

1. **Prove a minimal type-erased `ffi_runtime` core (`rattle/ffi_runtime`):**
   - Design and prove the minimal type-erased handle storage, borrow/end, drop, and vtable core in native Rattle with AnTT specs so handle-lifetime invariants remain **proven** in 64-bit MIR rather than demoted to prose.
2. **Build the smallest `slab_c`-free direct `mir2llvm` C library:**
   - Emit a direct `mir2llvm` C library for `rattle/slab` (covering constructors such as `Cache::new`, methods such as `Cache::push` and `Cache::allocated`, borrows, and frees) directly from `LoweredUnit` + the proved type-erased `ffi_runtime` core, with zero generated `.rt` glue.
3. **Add fault-injected `mir2llvm-tv` linear-obligation validation:**
   - Extend `mir2llvm-tv` beyond `an_untracked_public_trampoline_is_rejected` ([`docs/direct-mir2llvm-ffi-spike.md`](/docs/direct-mir2llvm-ffi-spike.md), lines 77–83) to validate every direct trampoline's `Borrow::begin`, `Near::begin`, `end()` rollback across all error paths, and single `free_with` ownership transfer.
   - Prove negative controls catch each injected fault: missing `begin()`, dropped `end()` on an error path, double free, and omitted `free_with`.
4. **Measure and record the final Go/No-Go call:**
   - Measure cold/warm build wall-clock, incremental edit-to-library latency, call latency, binary size, and maintenance complexity against generated `snek ffi slab --lang c` + `snek c slab_c --level 3`.
   - Run `snek-ffi/test.sh slab handles` under AddressSanitizer (plus `slab_c`-specific handle-misuse cases) against the direct library.
   - Record the Go/No-Go verdict in [`docs/direct-mir2llvm-ffi-spike.md`](/docs/direct-mir2llvm-ffi-spike.md) and [`quest/m18/README.md`](/quest/m18/README.md) (keeping generated `.rt` glue if No-Go; planning the `[L]` 7-language cutover separately if Go).
5. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** `rattle/slab` and the new type-erased `ffi_runtime` core proved by Rattle/AnTT.
   - **SMT-validated (`mir2llvm-tv`):** direct LLVM trampolines and fault-injected linear-obligation negative controls over pre-`opt` LLVM IR.
   - **Tested only:** LLVM optimization, C replay/misuse/ASan suites, and build/call latency benchmarks.

## Closes

- [Re-evaluate direct mir2llvm FFI trampolines over pre-proved ffi_runtime when moq#15067 activates](https://github.com/kixel-ai/snek/issues/906)

## Waiting

- moq-dev/moq: [`#15067`](https://github.com/moq-dev/moq/issues/15067) (`rs/moq-ffi` cutover from UniFFI to `snek ffi` v2, currently in `quest/parked/snek-ffi-v2.md`) enters active integration, lifting `m18`'s consumer-pull freeze. Check `gh issue view 15067 --repo moq-dev/moq --json state` and active `moq-dev/moq` PRs.

## Related

- [Direct mir2llvm FFI trampoline spike](/docs/direct-mir2llvm-ffi-spike.md) - 2026-12-28 No-Go baseline and obligation inventory
- [Verify Courier SDK links on Apple, Windows and Android](/quest/m18/ffi-foreign-drivers.md) - sibling `m18` quest gated on `moq-dev/moq#15067`
- [Port snek-ffi C/C++/Go/Swift to Rattle](/quest/m24/rattle-snek-ffi-c-cpp-go-swift.md) and [Port snek-ffi Python/Kotlin/Node/pack to Rattle](/quest/m24/rattle-snek-ffi-py-kt-node-pack.md) - a Go verdict before Wave 3 could retire or simplify porting the `.rt` glue emitter

## Hosts

- linux - runs `rattle` proofs, `mir2llvm-tv`, ASan replay/misuse tests, and benchmarks
- x86_64
- aarch64
