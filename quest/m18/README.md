# snek ffi v2: async bindings and foreign Rust drivers for moq-ffi

## Goal

Extend `snek ffi` beyond sync pure-Rattle libraries so `moq-dev/moq`'s `rs/moq-ffi` can cut directly from UniFFI to `snek ffi` without ever adopting `rust2-ffi`: supporting Rattle FFI facade crates linked with foreign `extern "C"` Rust `staticlib` drivers (`moq-tokio`, `moq-video`, `moq-audio`) plus async task handles, cancellation dispatch, runtime shutdown, and Python post-`fork` safety across all seven native languages (C, C++, Python, Kotlin, Swift, Go, Node).

## Plan

- **Skip `rust2-ffi` completely:** `moq` drops its `0.23/ffi-exporter.md` migration to `rust2-ffi` ([moq-dev/moq#13782](https://github.com/moq-dev/moq/issues/13782)) and keeps working UniFFI on `rs/moq-ffi` until these `snek ffi` v2 capabilities land.
- **Explicit trust base:** Rattle proves the MIR of the facade and every pure core; foreign `extern "C"` Rust `staticlib` drivers (`moq-tokio`, `moq-video`, `moq-audio`) rest on audited `imports.axioms` and tests, never claiming proofs over OS/GPU/Tokio internals.
- **No `rustc_private`:** every FFI shape continues to come from Rattle's interface (in the `.rpkg.zst` bundle) and `mir2llvm`, with zero nightly Rust extractor.
- **Parallel decomposition:** split into three immediately unblocked foundational quests (`mir2llvm-android-windows-tls.md` `[S]`, [foreign drivers](/docs/snek-ffi.md#foreign-drivers) with [SDK validation](/quest/m18/ffi-foreign-drivers.md), and `ffi-async-runtime-and-c-cpp.md` `[M]`) plus three parallel per-language async codegen quests (`ffi-async-python-and-fork.md` `[S]`, `ffi-async-go-and-swift.md` `[S]`, and `ffi-async-kotlin-and-node.md` `[S]`) gated on the async runtime contract and [the direct trampoline spike](/docs/direct-mir2llvm-ffi-spike.md).
- **Decided 2027-01-01 (maintainer, `/quest-plan` vision backlog audit):** ✅ gate [`ffi-foreign-drivers.md`](/quest/m18/ffi-foreign-drivers.md) on [`moq-dev/moq#15067`](https://github.com/moq-dev/moq/issues/15067) entering active integration (currently in `moq/quest/parked/snek-ffi-v2.md`) so manual cross-SDK checks on a frozen milestone do not outrank `m21` backend convergence and `m22` distribution (rejected: leaving `ffi-foreign-drivers.md` unblocked ahead of `m21`/`m22`).
- **Decided 2026-12-30 (maintainer, `/quest-plan` 24h PR audit):** ✅ freeze new `m18` (`snek-ffi` v2) feature quests behind real downstream consumer pull (bug/soundness fixes and the existing [`ffi-foreign-drivers.md`](/quest/m18/ffi-foreign-drivers.md) Apple/Windows/Android SDK link check only) until `moq-dev/moq` ships `rs/moq-ffi` on `snek ffi` v2 ([`moq-dev/moq#15067`](https://github.com/moq-dev/moq/issues/15067)) (rejected: continuing speculative `snek-ffi` feature expansion ahead of consumer cutover; deferring the downstream adoption issue until `snek-v0.4.0`).
- **Decided 2026-12-28 (maintainer, `/quest-plan`):** ✅ lift the 2026-12-27 `retire-moq-auth` priority gate on `m18` (since `snek-v0.2.0` shipped, `retire-kodecs-h265` landed, `moq-dev/moq#14719` moved `kio`/`paths`/`kixel_net` into `moq`, and `moq-dev/moq` moved `moq-auth` graduation to `0.24`) and split both `[L]` quests into `[S]`/`[M]` quests, unblocking the three glue-independent foundations immediately while gating only the three parallel per-language async codegen quests on [the direct trampoline spike](/docs/direct-mir2llvm-ffi-spike.md) and [`ffi_runtime::task`](/rattle/ffi_runtime/src/task.rt) (rejected: keeping all of `m18` blocked behind `0.24`'s `retire-moq-auth`; unblocking per-language async codegen ahead of `spike-direct-mir2llvm-ffi`).
- **Decided 2026-12-27 (maintainer, `/quest-plan`):** ✅ keep `m18` in scope (hard product goal: stop using UniFFI), originally gated behind `snek-v0.2.0` + Vertical Slice #1/#2 graduations (`retire-kodecs-h265` + `retire-moq-auth`) (superseded on 2026-12-28 for `m18` above).

## Related

- [snek-v0.2.0 release](https://github.com/kixel-ai/rattle2/releases/tag/snek-v0.2.0) - shipped multi-arch `snek` before `m18` expansion
- [Spike direct mir2llvm FFI trampolines over pre-proved ffi_runtime](/docs/direct-mir2llvm-ffi-spike.md) - settles per-language glue architecture ahead of `m18`'s per-language async codegen quests
- [Retire moq_auth shadow port after moq graduation](/quest/m14/retire-moq-auth.md) - Slice #2 graduation moved to `moq` `0.24`; no longer blocks `m18`
