# [L] Support native Rattle async event-loop drivers in snek ffi

## Goal

Support native Rattle async event-loop drivers inside `snek ffi` libraries (retiring Rust `tokio` `staticlib` drivers), starting with a single C-host vertical slice backed by [`rattle/ffi_runtime/src/task.rt`](/rattle/ffi_runtime/src/task.rt) with cancellation, post-`fork` safety (`started()`), and `dlclose`/`-z nodelete` lifecycle verification before expanding across all seven native languages (keeping Rust `staticlib` drivers as fallback until parity passes on all supported targets).

Non-goals: host-registered C-ABI plugin exports (`cdylib` descriptors and `extern "C"` callbacks such as GStreamer `gstmoq`, which is `#962` Part 2 and remains to be planned separately under [`m21`](/quest/m21/README.md) once [`kixel-ai/rattle#239`](https://github.com/kixel-ai/rattle/issues/239) and [`kixel-ai/rattle#240`](https://github.com/kixel-ai/rattle/issues/240) land), or implementing OS-hosted `[c]` library support itself (tracked in [`#929`](https://github.com/kixel-ai/snek/issues/929)).

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-import` for [`#962`](https://github.com/kixel-ai/snek/issues/962)):
- ✅ Split `#962` into two independently gated tracks: this `[L]` `Waiting` quest in `m18` for native Rattle async event-loop drivers (starting with a C-host vertical slice before 7-language rollout, gated on `#929`, `moq-dev/moq#15067` shipping `rs/moq-ffi` on `snek ffi` v2 to lift the 2026-12-30 `m18` freeze, and a native Rattle `kuic`+`moq-net` consumer such as `moq-dev/moq#15166`), leaving `#962` open until Part 2 (GStreamer / C-ABI plugin exports, planned separately in `m21` behind `kixel-ai/rattle#239`, `#240`, and `#929`) also completes (rejected: one monolithic `[XL]` quest mixing distinct upstream blockers and subsystems; closing `#962` from Part 1 alone while Part 2 is unplanned on this branch; starting unblocked ahead of `#929` and `m18`'s freeze).

Verified baseline on `main`:
- [`rattle/ffi_runtime/src/task.rt:1-60`](/rattle/ffi_runtime/src/task.rt#L1-L60) (full file `1-286`) already proves the linear `Task`/`Dispatch`/`Completion`/`shutdown`/`started()` async lifecycle (`IsClosed`, `IsDone`, `IsDrain`, `Owed`, `Wake`, `Drained`) in 64-bit Rattle MIR.
- [`mir2llvm/src/library.rs:84`](/mir2llvm/src/library.rs#L84), [`mir2llvm/src/library.rs:195-210`](/mir2llvm/src/library.rs#L195-L210), [`mir2llvm/src/library.rs:274-319`](/mir2llvm/src/library.rs#L274-L319), and [`mir2llvm/src/library/drivers.rs:76-183`](/mir2llvm/src/library/drivers.rs#L76-L183) currently link only `runtime.c` (no OS-hosted library runtime) and hardcode Cargo `staticlib` drivers (`crate_types == ["staticlib"]`).
- [`mir2llvm/src/library.rs:495-498`](/mir2llvm/src/library.rs#L495-L498) already passes `-z nodelete` on Linux/Android when TLS destructors are active so threads outliving `dlclose` cannot execute unmapped code — an invariant that embedded native Rattle event-loop threads must preserve or prove safe across all host OSes.
- [`quest/m18/README.md`](/quest/m18/README.md) (2026-12-30 maintainer decision) freezes new `m18` feature quests until `moq-dev/moq` ships `rs/moq-ffi` on `snek ffi` v2 ([`moq-dev/moq#15067`](https://github.com/moq-dev/moq/issues/15067)).

Implementation steps:

1. **C-host vertical slice over `#929`'s OS-hosted `[c]` library runtime:**
   - Wire a native Rattle async event-loop driver backed by [`rattle/ffi_runtime/src/task.rt`](/rattle/ffi_runtime/src/task.rt) into a C-callable `snek ffi` library with zero `rustc` or `tokio` `staticlib` dependency.
   - Define the manifest/driver configuration cleanly alongside `#929`'s non-Rust hosted library mode (keeping Rust `staticlib` drivers working unchanged as fallback until full parity passes).
2. **Verify cancellation, post-`fork`, and `dlclose` lifecycle safety:**
   - Prove and test task dispatch, concurrent cancellation, clean runtime drain (`IsDrain`/`Drained`), post-`fork` guard enforcement (`ffi_runtime::task::started()`), callback-after-close refusal, host-allocator isolation, and `dlclose`/`-z nodelete` teardown under ASan and TSan.
   - Add negative controls demonstrating fail-closed behavior on post-`fork` reuse, double completion, and unload while a worker thread or callback is in flight.
3. **Roll out across all seven native languages and retire Rust `tokio` `staticlib` drivers:**
   - Once the C-host slice passes replay, misuse, cancellation, fork, and sanitizer gates, extend native Rattle async driver support to C++, Python (including `forks_started` post-`fork` verification), Kotlin, Swift, Go, and Node.
   - Retire the Rust `tokio` `staticlib` driver path only after parity and sanitizer suites pass on every supported target.
4. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** `rattle/ffi_runtime/src/task.rt` and native Rattle driver state machines remain **proven** by Rattle/AnTT, conditional on declared OS/hosted foreign axioms.
   - **SMT-validated (`mir2llvm-tv`):** pre-`opt` LLVM IR for the non-foreign library core where covered.
   - **Tested only:** OS-hosted C runtime glue, native event-loop thread lifecycle, `dlclose`/`-z nodelete`, post-`fork`, ASan/TSan suites, and all seven native language bindings.

## Waiting

- kixel-ai/snek: [`#929`](https://github.com/kixel-ai/snek/issues/929) (OS-hosted `[c]` / `snek ffi` libraries and non-Rust C/system-library linking) lands on `main`. Check `gh issue view 929 --repo kixel-ai/snek --json state`.
- moq-dev/moq: [`#15067`](https://github.com/moq-dev/moq/issues/15067) (`rs/moq-ffi` cutover from UniFFI to `snek ffi` v2) ships (lifting the 2026-12-30 `m18` feature freeze) AND a native Rattle `kuic`+`moq-net` transport consumer (tracked in [`moq-dev/moq#15166`](https://github.com/moq-dev/moq/issues/15166)) is ready to replace Rust `moq-tokio` `staticlib` drivers. Check `gh issue view 15067 --repo moq-dev/moq --json state` and `gh issue view 15166 --repo moq-dev/moq --json state`.

## Related

- [snek ffi: support native Rattle async event-loop drivers (retiring Rust tokio staticlib) and C-ABI plugin exports (e.g. GStreamer)](https://github.com/kixel-ai/snek/issues/962) - Part 1 is owned here; keep `#962` open until Part 2 (GStreamer / C-ABI plugin exports, planned separately under [`m21`](/quest/m21/README.md) behind [`kixel-ai/rattle#239`](https://github.com/kixel-ai/rattle/issues/239) and [`kixel-ai/rattle#240`](https://github.com/kixel-ai/rattle/issues/240)) also completes
- [Verify Courier SDK links on Apple, Windows and Android](/quest/m18/ffi-foreign-drivers.md) - existing Rust `staticlib` foreign-driver path retained as fallback until native parity passes
- [Re-evaluate direct mir2llvm FFI trampolines over pre-proved ffi_runtime](/quest/m18/re-evaluate-direct-mir2llvm-ffi.md) - sibling `m18` quest triggered by `moq-dev/moq#15067`

## Hosts

- linux - builds and tests C-host vertical slice, post-`fork`, `dlclose`, and sanitizer suites
- macos - verifies Apple host lifecycle and bindings
- windows - verifies Windows host lifecycle and bindings
- x86_64
- aarch64
