# snek js: proven cores for the web

## Goal

`snek js` compiles Rattle's MIR into compact, tree-shakeable `wasm32` packages with `mir2llvm`, replacing `rust2-ts` and `rust2`'s WebAssembly path so web packages share the same LLVM backend as native bindings.

Non-goals include readable generated output, translating Rust, and browser APIs, which stay in handwritten TypeScript.

## Plan

- **Why MIR makes it small:** its control flow is already `block`, `loop`, `cond` and `exit`. There are no lifetimes, unwinding or async operations, and Rattle proves the 64-bit MIR contracts. The web target uses linear memory with explicit handles and regions.
- **What is proven and what is tested:** Rattle proves the input MIR. `mir2llvm`, its wasm32 runtime and glue, LLVM, Binaryen, and the JavaScript engines are tested only.
- **One standard library and one module:** `snek js` joins the app's crates into one wasm32 module. Values use the shared `Vec`, `String`, map and handle representation. JavaScript must dispose of handles or use a synchronous arena, and byte regions are lent without hidden copies.
- **MoQ:** `moq` replaced its `0.23` `rust2-wasm` plan with `snek js` and handwritten TypeScript browser I/O adapters ([moq-dev/moq#13782](https://github.com/moq-dev/moq/issues/13782)). Rust-only `moq-auth` graduation is independent of the web package ([moq-dev/moq#13783](https://github.com/moq-dev/moq/issues/13783#issuecomment-8126317129)).
- **Decision:** the `mir2llvm -> wasm32` spike won. At `-Oz`, packages are 23% to 56% smaller and the five larger MoQ cores are 1.6 to 5.1 times as fast as the former WebAssembly GC backend. The cutover is complete in the web backend documented [here](/docs/mir2llvm.md#for-the-web). `wasm32` remains tested only until 32-bit translation validation and Rattle's 32-bit library proof exist.
- **Previous decisions:** the deleted TypeScript backend preceded the former WebAssembly GC spike. Both are historical and no longer buildable here.
Decided 2026-12-28 (maintainer, `/quest-import` for [#649](https://github.com/kixel-ai/snek/issues/649); updated in PR `#659` so scoped `withView()` supersedes raw `view()`): ✅ reframe away from a bespoke auto-unpacking columnar-record ABI (preserving the 2026-12-24 explicit-copy decision in [`quest/m13/README.md`](/quest/m13/README.md)) and generalize `snek-ts`, `mir2llvm/web.mjs`, and `snek-ffi/src/native/native.mjs` from `u8`-only `Uint8Array` to matching JS TypedArrays for `copyOut`, `copyIn`, and scoped zero-copy `withView()` (superseding raw `view()`, refusing `String`/`&str`) on all fixed-width numeric lists (excluding `bool`, `u128`/`i128`, and word-sized `usize`/`isize`) in `js-typed-array-numeric-lists.md`, deferring native N-API `napi_create_typedarray` in `.rt` glue until [the direct trampoline spike](/docs/direct-mir2llvm-ffi-spike.md) settles (rejected: keeping `withView()` `Uint8Array`-only; keeping raw unscoped `view()` over `String`/`&str`; N-API `.rt` glue churn before `spike-direct-mir2llvm-ffi` settles; bespoke columnar-record auto-unpacking ABI; closing #649).
Decided 2026-12-28 (maintainer, `/quest-plan`, PR `#659`): ✅ harden the web runtime and TypeScript surface in [PR `#676`](https://github.com/kixel-ai/snek/pull/676) — replacing unguarded mutable `api.view()` and raw `region.bytes` linear-memory views with scoped zero-copy `api.withView(handle, fn)` (rejecting `String`/`&str`, re-entrant calls/dispose, and thenables while preserving zero-copy numeric TypedArray reads generalized in `js-typed-array-numeric-lists.md`), `copyBytes`, `region.readBytes()`, loan-checked `region.write()`, scoped zero-copy `region.fill(fn)` for WebCodecs/streams, and Native `api.borrowBytes`, closing `copyInto` / `RegionPool` UAF / ZST `copyIn` holes, authenticating full `index.json` against `index.wasm`, and making `snek-ts` generated names release-stable without global collision renaming or untyped numeric `Api` hatches (rejected: keeping unguarded mutable `api.view()` on `String`/`&str` or raw `region.bytes` with prose caveats; eliminating zero-copy numeric TypedArray reads or WebCodecs `copyTo` input; keeping additive-breaking collision renames in `snek-ts`).
Decided 2026-12-29 (AFK orchestrator, PR [`#676`](https://github.com/kixel-ai/snek/pull/676)): ✅ `withView()` refuses what a write could break, narrowing both decisions above — it opens only an unborrowed `Vec<T>` or `&mut [T]` of fixed-width integers or `MaybeNan` floats, while shared `&[T]` and plain `f32`/`f64` lists use the explicit `copyOut` (rejected: a hidden copy for those lists; zero-copy for all with a prose-only read-only rule).
Decided 2026-12-30 (maintainer, `/quest-plan` 24h PR audit): ✅ plan `web-fixed-size-arrays.md`, done in [#772](https://github.com/kixel-ai/snek/pull/772) (`[S]`, closes [`#723`](https://github.com/kixel-ai/snek/issues/723)) so `snek js` stops refusing owned types with private fixed-size array fields (unblocking 38 exports in `moq-dev/metrics#54`) and binds fixed-size numeric arrays cleanly (rejected: leaving `[u8; 32]` refused across web exports).
Decided 2026-12-30 (maintainer, `/quest-plan` 24h PR audit): ✅ plan pruning quests [`retire-kodecs-h264.md`](/quest/m14/retire-kodecs-h264.md) (`[S]`, closes [`#785`](https://github.com/kixel-ai/snek/issues/785), requiring `multi-root-and-hyphenated-crates.md` for hyphenated `path = "kodecs-h264"` now that [`moq-dev/kodecs#899`](https://github.com/moq-dev/kodecs/pull/899) and [`#900`](https://github.com/moq-dev/kodecs/pull/900) both merged) (rejected: keeping graduated H.264 or non-graduating `hls` shadow ports frozen in `snek`).
Decided 2026-12-29 (maintainer, `/quest-plan` vision/agents audit): ✅ plan `retire-opus-range-and-comb.md` (`[S]`, closes [`#607`](https://github.com/kixel-ai/snek/issues/607)) now that [`moq-dev/kodecs#764`](https://github.com/moq-dev/kodecs/pull/764) merged — deleting `opus_range` and `comb` shadow ports while moving `mir2llvm`'s float web test/bench onto a small permanent fixture — and decouple `retire-moq-msf`, `retire-moq-json`, and `retire-moq-mux` in [`retire-wave1`](/quest/m14/retire-wave1/README.md) from `retire-moq-auth.md` (keeping `retire-moq-auth.md` required on `retire-qmux.md` only for `rattle/kio`) by filing [`moq-dev/moq#14981`](https://github.com/moq-dev/moq/issues/14981)–[`#14984`](https://github.com/moq-dev/moq/issues/14984) now that `moq-dev/moq` already owns `rattle/{kio,paths,kixel_net,rangemap,slab_store}` on `main` (rejected: keeping `comb` frozen as a shadow port; keeping all of Wave 1 blocked on `0.24`'s `moq-auth`).
Decided 2027-01-01 (maintainer, `/quest-plan` vision backlog audit): ✅ drop `retire-wave1/retire-qmux.md` (waiting on closed `NOT_PLANNED` [`moq-dev/moq#14984`](https://github.com/moq-dev/moq/issues/14984)) and `m16/native-quic-relay.md` (moved to [`moq-dev/moq#15166`](https://github.com/moq-dev/moq/issues/15166) per `VISION.md`'s no-shadow-monorepo rule), narrow [`retire-moq-mux.md`](/quest/m14/retire-wave1/retire-moq-mux.md) to `moq_jitter` matching `moq-dev/moq#14983`, and add [foundation audit in PR #917](https://github.com/kixel-ai/snek/pull/917) (`[M]`, ready) to retire already-graduated exact-name `moq-dev/moq` shadow crates (`kio`, `paths`, `rangemap`, `slab_store`, `kixel_*`, `moq_coding`) and record the Wave 2 evacuation table (rejected: keeping dead `retire-qmux.md` or keeping a shadow-port native relay in `snek`; leaving 266 `rattle/` crates untracked).

Decided 2027-01-01 (Agent): ⚠️ defer `slab_store` until generated FFI can consume an external crate without changing the ABI ([#985](https://github.com/kixel-ai/snek/issues/985)). The local binding crates still export `slab_store::store` types, so deleting the local copy makes `snek fetch` rewrite `rattle/slab_c` and fail closed.
Decided 2027-01-01 (maintainer, `/quest-plan` 35h PR audit, refined in PR `#904` review): ✅ keep [`rattle/kongest`](/rattle/kongest) frozen in-tree for now rather than opening a standalone retirement quest, because 15 workspace crates (`kuic_*`, `moq_quic`, `webrtc_rate`) still depend on it; retire `kongest` together with those QUIC/WebRTC shadow ports once they graduate or move to `[external.kongest]` (rejected: deleting `rattle/kongest` as a leaf and breaking the `kuic_*` stack; adding another blocked `Waiting` quest).
Decided 2026-12-31 (Agent, spike for [`#841`](https://github.com/kixel-ai/snek/issues/841)): ❌ [No-Go on `wasm64` with Binaryen's `--memory64-lowering`](#wasm64-lowered-by-binaryen-no-go). The shipped `wasm32` backend stays as it is, and [`kixel-ai/rattle#11`](https://github.com/kixel-ai/rattle/issues/11) stays the way to drop its 32-bit checks (rejected: a second web backend whose last step from 64 to 32 bits is only tested).
Decided 2026-12-31 (orchestrator, `/quest-import` for [`#872`](https://github.com/kixel-ai/snek/issues/872), done in [#926](https://github.com/kixel-ai/snek/pull/926)): ✅ a web package has its metadata once, in the `snek.index` section of `index.wasm`, and no `index.json`. This supersedes the `index.json` check of 2026-12-28 above, as the two can't differ any more. Its JavaScript ships without indentation and whole-line comments, and `just ci` keeps `moq_wire`'s per-message package at 40 kB or less (rejected: hashing a second copy, a JavaScript minifier in `snek js`, a higher target).

### wasm64 lowered by Binaryen: No-Go

**The lowered code is mostly smaller and faster than shipped `wasm32`, but the gain comes from dropping checks, and the lowering can hide a wild address.** A throwaway `mir2llvm` wrote `wasm64-unknown-unknown`, and Binaryen 133 lowered it with `--enable-memory64 --memory64-lowering --table64-lowering` before `-Oz` or `-O3`. The second flag is an alias of the first. None of the prototype is in the repository.

| To be a Go | Result |
|---|---|
| `moq_wire` per message at most 40 kB | **No**: 45,263 bytes. Shipped `wasm32` is over too, at 46,220, as the package has grown since [the 39,906 on record](/docs/mir2llvm.md#beside-mir2rs) ([`#872`](https://github.com/kixel-ai/snek/issues/872), fixed since) |
| At most 10% slower or larger on MoQ and SIMD cores | Yes for whole packages and for time, with `u32` handles. The `wire_simd` Wasm alone is 18% larger at `-O3` |
| A clean JavaScript ABI without hidden copies | Yes with `u32` handles. No with the raw `i64` exports, each of which takes `BigInt` |
| No mismatch with Rattle's interpreter | Yes, none |
| A clear win over waiting for 32-bit library proofs | **No**: `wasm32` without its checks gains about as much (but for time in Bun at `-O3`), and has no lowering to trust |

All of this is **tested** only. The host was x86-64 Linux (Core Ultra 7 270K Plus, load about 20 on 24 threads) with LLVM 23.1.6, Node 24.22.3, Bun 1.4.5 and headless Chromium 159. Every runtime ran. The `wasm32` side is byte for byte what `main` builds (checked on the per-message package).

#### Size

Bytes after `gzip -9`, of the Wasm / of the four files that a page loads. `wasm64` has `u32` handles and LLVM is told all facts. The **control** is `wasm32` with its checks off and the same facts on, as if `kixel-ai/rattle#11` were done. It isn't sound today.

| | `wasm32 -Oz` | `wasm64 -Oz` | control `-Oz` | `wasm32 -O3` | `wasm64 -O3` | control `-O3` |
|---|---:|---:|---:|---:|---:|---:|
| `moq_auth` | 39,777 / 56,220 | 38,939 / 55,472 | 37,424 / 53,867 | 51,292 / 67,735 | 51,805 / 68,338 | 47,986 / 64,429 |
| `moq_wire` | 92,998 / 114,426 | 88,992 / 110,519 | 85,033 / 106,461 | 121,680 / 143,108 | 115,161 / 136,688 | 108,560 / 129,988 |
| `moq_wire`, 14 per message | 29,455 / 46,220 | 28,409 / 45,263 | 27,663 / 44,428 | 36,571 / 53,336 | 33,149 / 50,003 | 31,308 / 48,073 |
| `moq_route` | 272,150 / 289,722 | 230,347 / 247,994 | 237,767 / 255,339 | 572,275 / 589,847 | 480,837 / 498,484 | 445,538 / 463,110 |
| `moq_track` | 102,508 / 119,484 | 91,756 / 108,810 | 91,474 / 108,450 | 150,293 / 167,269 | 137,470 / 154,524 | 129,806 / 146,782 |
| `qmux` | 85,886 / 102,756 | 75,426 / 92,356 | 75,309 / 92,179 | 118,642 / 135,512 | 107,180 / 124,110 | 98,072 / 114,942 |
| `fir` | 1,736 / 16,178 | 1,820 / 16,353 | 1,645 / 16,087 | 1,591 / 16,033 | 1,685 / 16,218 | 1,499 / 15,941 |
| `wire_simd`, `+simd128` | 2,614 / 17,077 | 2,431 / 16,983 | 2,255 / 16,718 | 2,785 / 17,248 | 3,275 / 17,827 | 3,040 / 17,503 |

Raw `i64` exports change a package by less than 1.5%. Without facts for LLVM, `wasm64` is up to 5% larger.

#### Speed

Time beside shipped `wasm32` at the same level, in Node / Bun / Chromium, where below 1 is faster. Each is the median of three runs, in which the builds take turns and each keeps its least of seven samples. The MoQ rows are the geometric mean over the functions with recorded cases, every fifth case, in modules that export those functions. No process was bound to a CPU. In the noisiest single run, `wasm64` with `u32` handles took 1.05 times as long on any MoQ core, `fir` or `wire_simd`, so the 10% limit holds in each run and not only in the median.

| | `wasm64 -Oz` | control `-Oz` | `wasm64 -O3` | control `-O3` | `i64` exports `-O3` |
|---|---:|---:|---:|---:|---:|
| `moq_auth`, 5 functions | 0.91 / 0.93 / 0.89 | 0.89 / 0.95 / 0.88 | 1.03 / 1.03 / 1.01 | 0.98 / 1.09 / 0.98 | 1.04 / 1.27 / 1.04 |
| `moq_wire`, 15 | 0.89 / 0.88 / 0.85 | 0.86 / 0.87 / 0.84 | 0.88 / 0.92 / 0.89 | 0.85 / 0.99 / 0.86 | 0.93 / 1.36 / 0.94 |
| `moq_route`, 5 | 0.86 / 0.89 / 0.88 | 0.81 / 0.81 / 0.78 | 0.89 / 0.93 / 0.92 | 0.84 / 1.04 / 0.83 | 0.92 / 1.14 / 0.92 |
| `moq_track`, 10 | 0.86 / 0.86 / 0.86 | 0.83 / 0.84 / 0.83 | 0.91 / 0.92 / 0.91 | 0.83 / 1.05 / 0.85 | 0.90 / 1.17 / 0.92 |
| `qmux`, 2 | 0.79 / 0.95 / 0.79 | 0.79 / 0.95 / 0.78 | 0.97 / 0.99 / 0.97 | 0.93 / 1.09 / 0.94 | 0.98 / 1.18 / 0.97 |
| `fir`, 960 samples | 1.01 / 1.01 / 1.00 | 1.00 / 1.00 / 0.98 | 0.99 / 0.98 / 0.98 | 0.98 / 0.98 / 0.97 | 0.99 / 1.06 / 1.00 |
| `wire_simd`, 1,000 varints | 0.78 / 0.79 / 0.79 | 0.76 / 0.77 / 0.78 | 0.95 / 0.78 / 0.97 | 1.00 / 0.90 / 0.99 | 1.06 / 2.35 / 1.11 |
| `wire_simd`, mask 1,200 bytes | 0.98 / 0.99 / 1.00 | 0.92 / 0.98 / 0.95 | 0.94 / 0.96 / 0.95 | 0.86 / 1.15 / 0.91 | 1.56 / 5.24 / 1.74 |
| A call that masks 1 byte | 1.01 / 1.00 / 1.01 | 0.98 / 0.99 / 1.01 | 0.91 / 0.99 / 0.93 | 0.91 / 1.00 / 0.93 | 2.70 / 7.27 / 3.16 |
| `moq_auth` package, claims of a token | 0.92 / 1.01 / 1.00 | 0.98 / 1.00 / 1.01 | 1.02 / 0.96 / 1.04 | 0.97 / 0.96 / 1.01 | 1.02 / 0.98 / 1.01 |
| `moq_wire` package, read a GROUP | 1.05 / 0.98 / 1.06 | 1.01 / 0.95 / 0.96 | 1.02 / 1.03 / 1.00 | 1.00 / 1.03 / 1.06 | 1.01 / 1.07 / 1.23 |

The control gains at least as much as `wasm64` in V8. In Bun at `-O3` it doesn't: there it is up to 9% slower than `wasm32` on the MoQ cores, and `wasm64` is up to 8% faster. We didn't look for why. Single runs of the last two rows vary by up to half, so they only show that the binding itself costs about the same.

#### JavaScript and the runtime

- **Lowering keeps each exported address an `i64`.** So a raw export takes `BigInt`: a tiny call takes about 3 times as long in V8 and 7 times in Bun. Widening in the export shell instead lets `web.mjs` keep its `u32` handles, at no cost that we could measure.
- **No new copies.** Regions and lists still share the module's memory. `web.mjs` needs 13 more lines, to write both halves of each address and length, and to refuse one past 32 bits when it reads it.
- **`mir2llvm_wasm_rt` needs no change**, as its proven steps already take `u32` addresses and sizes. `wasm32.c` needs a second version with about 20 lines changed: `size_t` of 64 bits, a refusal of sizes past `u32`, and two `u32` exports for JavaScript. Both backends would need all of this until one goes.

#### What changes at the edges

- **The lowering wraps an address, and doesn't trap.** It puts `i32.wrap_i64` on each address, length and table index. In a [small module](https://github.com/kixel-ai/snek/pull/866), Node's own memory64 refuses each case below, and the lowered module goes on in Node and Bun:
  - A load, store or `memory.fill` at 2³² + 16 reaches address 16, where memory64 traps.
  - `memory.grow(2³²)` grows by 0 pages and reports success, where memory64 gives -1.
  - An indirect call of index 2³² + 1 calls function 1, where memory64 traps.
- **So a wrong 64-bit address is silent.** Our allocator gives none past 4 GiB, and a proven program makes none, but nothing checks that after `opt`. Shipping memory64 as it is isn't a way out, as Bun refuses to compile it.
- **The 32-bit checks are gone, with what they catch.** `NonZero` and `repr.valid` have no guard, as on native targets: handwritten MIR that builds a zero `NonZero` traps on `wasm32`, and not here. `usize` keeps its 64 bits.
- **`memory.grow` past the limit still fails cleanly**, and the tests of an allocator without memory pass.
- **It translates 9 of the 51 exports that only `wasm32` refuses** in the checker's coverage, all with a 64-bit atomic or constant, in `boundary`, `lock_free` and `waits`. The other 42 need threads, `mul_add` or a float remainder, which lowering doesn't add. No MoQ core is among them.
- **It agrees with Rattle's interpreter.** The 16 suites of [recordings in `web.rs`](/mir2llvm/tests/web.rs), with all of `calls.txt` and the public cases of the five MoQ cores and `fir`, gave 0 mismatches and left no block behind: with `u32` and with `BigInt`, at `-O3` in all three runtimes and at `-Oz` in Node. So did the 11 recorded calls of `wire_simd` at both levels in all three. Its `cases.txt` needs private functions, so that part didn't run.

#### What each tier would say

- **Proven:** nothing changes. Rattle proves 64-bit MIR, and no proof covers LLVM, Binaryen or a JavaScript engine.
- **SMT-validated today:** `mir2llvm-tv` checks 33 crates and four MIR files [directly on `wasm32`](/docs/mir2llvm.md#what-is-validated-for-wasm32). What it checks before `opt` already has the 32-bit addresses, layouts and traps that ship. It still takes some 32-bit assumptions as given, about `NonNull`, `bool`, memory and indices.
- **SMT-validated with `wasm64`:** only 64-bit LLVM IR before `opt`. A patched checker passed the same crates and files there, 83,813 items without a failure, refusal or timeout. It ran once with the `wasm32` lists of `coverage.toml`, some of whose names of unreached functions don't fit 64 bits, and without the web wrappers, as its model of them has 32 bits. This IR has the width of Rattle's proof, so it needs fewer assumptions.
- **Tested only:** everything after that, as today, and now also the step to 32 bits. `--memory64-lowering` and `--table64-lowering` decide the address width, wrapping and tables of what ships, and no solver sees them.

So `wasm64` would trade validated 32-bit code for a width that matches the proof and a narrowing that is only tested. **Look again if** Binaryen can trap on an address past 32 bits and `kixel-ai/rattle#11` turns out to be out of reach.

### Wave 2 shadow-port evacuation

This inventory is the follow-on map after the exact-name foundation audit. Each row names the owner that should receive the crate and the condition that permits deletion from `snek`.

| Shadow group | Canonical owner | Delete when |
|---|---|---|
| `moq_wire`, `moq_wire_*`, `moq_lite`, `moq_ietf`, `moq_framing`, `ietf_*` | `moq-dev/moq` | The wire APIs graduate and remaining local consumers move to the pinned upstream interfaces. `moq_wire` also needs the local `moq_coding` module replaced by an upstream coding module. |
| `moq_session`, `moq_ietf_session`, `session_*`, `sessions_c`, `snek_moq_*` | `moq-dev/moq` | The session and generated binding APIs graduate together and the C, Kotlin and Python consumers use one upstream contract. |
| `moq_route`, `origin_*`, `moq_origin`, `moq_front`, `moq_net` | `moq-dev/moq` | `moq_route` no longer needs the four local `kixel_*` crates and the upstream route and origin APIs preserve their behavior. |
| `moq_relay`, `moq_reconnect`, `moq_redial`, `moq_dial`, `moq_dialer`, `moq_drain`, `moq_handoff`, `moq_rotate`, `moq_priority`, `native_moq`, `native_relay` | `moq-dev/moq` | The relay, reconnect, dial and native runtime families have one upstream implementation and their parity harnesses move with them. `native_relay` also depends on the local `worker::engine` until the worker row lands. |
| `moq_track`, `track_*`, `front_track` | `moq-dev/moq` | The track API graduates with the session stack, or every staying consumer has an external pin with matching wire contracts. |
| `moq_archive`, `moq_archive_objects`, `moq_model`, `moq_record`, `moq_data`, `moq_pace` | `moq-dev/moq` | Archive and model storage APIs are canonical and no consumer relies on frozen local `slab_store` MIR. |
| `moq_webrtc`, `webrtc_*`, `moq_quic`, `moq_quic_checks`, `kuic_*`, `qmux*`, `kongest` | `moq-dev/moq` | Upstream owns QUIC and WebRTC (retiring `kongest` together with `kuic_*`/`moq_quic`/`webrtc_rate`). Before deleting the local implementations, relocate `parity/kuic/src/harness.rs` (included by `parity/kuic_{ids,recovery,streams,wire}/src/lib.rs`) and `parity/qmux/src/{edge,explain}.rs` (included by `parity/kuic_streams/src/lib.rs`), then move the shared parity harnesses. |
| `moq_mux_core`, `mux_*`, `av1_sequence` | `moq-dev/moq` | The mux APIs and the `av1_sequence` fixture graduate together, with parity consumers moved off the local module. |
| `moq_mux_fmp4`, `flate` | `moq-dev/kodecs` | The exact codec crates graduate in `kodecs` and their size and native benchmarks move with them. |
| `moq_json`, `moq_msf`, `moq_jitter` | `moq-dev/moq` | Their existing Wave 1 retirement quests land first, then their parity and release fixtures move with the canonical crates. |
| `doorbell` | direct delete as obsolete | Remove the local thread-costs and coverage fixture, or replace it with a permanent fixture, before deleting the crate because `generated/doorbell` and `rattle/thread_costs` still import `Doorbell`. |
| `fanout` | `moq-dev/moq` | `parity/fanout` and `parity/relay` still compare the local `Publisher`/`Subscription` ring with moq's ring. Move those comparisons before deleting the local ring. |
| `wait` | `moq-dev/moq` | `parity/size/src/bin/wait-port.rs`, `rattle/moq_priority`, and the generated wait tests still use `Channel`, `Queue`, `WaitSet`, and ticket APIs. Move those consumers before deleting the local fixture. |
| `worker` | `moq-dev/moq` | `parity/worker`, `parity/relay`, and `native_relay` still use `worker::engine::{Engine, Message, Reader}` and `worker::queue`. Move those consumers before deleting the engine. |

The three foundations retired by this quest are `kio`, `paths`, and `rangemap`. `slab_store` remains local because the committed `slab_c`, `slab_node`, and `slab_py` bindings export its types, and `snek ffi` refuses to regenerate those bindings when the source crate is external. At commit [`9dd3241656ed`](https://github.com/moq-dev/moq/tree/9dd3241656edb30e1981e8c5eaa56519959e6092), the four kixel foundations still differ from the APIs consumed by `moq_route`:

- `kixel_net` added `Prefixes::push` and `Prefixes::listen` and made `path::MAX_BYTES` part of path validation. `moq_route/src/{api,moq,node}.rt` still uses the old prefix and path invariants, so it owns this migration.
- `kixel_node` replaced the node routing result with `Toward` and `Leg`, and added `Node::toward`, `Node::routable`, and `Node::standing` with `scope_view` limits. `moq_route/src/{api,calls,node}.rt` still matches the old `Filing`, `Gone`, and `Report` flow, so the `moq_route` retirement owns this migration.
- `kixel_relay` changed `Router` and `Peer` state to track `Reach` and `Standing`, added `Router::repaid`, and changed route selection to use `within_any`. `moq_route/src/node.rt` still consumes the old `Router::Way` and peer settlement behavior, so the `moq_route` retirement owns this migration.
- `kixel_route` added `Reach` messages and the `Close` conversion for route-stream errors. `moq_route/src/{api,calls,node}.rt` still serializes the old `Msg` set and maps the old `Error` variants, so the `moq_route` retirement owns this migration.

`moq_coding` remains local because `moq_wire/src/{api,calls,messages}.rt` imports its coding module, which upstream main removed. Wave 2 owns that blocker through `moq_wire`. The remaining rows are **tested** inventory and ownership planning. Rattle proofs continue to cover only the 64-bit MIR of crates that remain in this repository, while external resolution and workspace pruning are **tested**.
