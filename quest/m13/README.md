# snek ffi: seven native languages without rust2

## Goal

`snek ffi` writes the bindings of a proven crate for the seven native languages `moq` ships (C, C++, Python, Kotlin, Swift, Go and Node), and packs them for each language's registry. It reads what Rattle's compiler says of the crate, and needs no `rustc_private`. With [`snek js`](/quest/m14/README.md) for the web, nothing here needs [rust2](https://github.com/kixel-ai/rust2) any more.

Non-goals: exporting a crate that is written in Rust, Dart/C# (deferred until requested), and publishing a package.

## Plan

**Downstream audit:** On 2026-12-28 I audited this repository and its quest references, then re-checked [`rust2` `main`](https://github.com/kixel-ai/rust2/commit/6bfe7876d5de3c84f6455bcf120d5c0799dafa82) at `6bfe7876` (`build(ffi): switch instruction counts to SwoleSim (#1872)`). PR [#640](https://github.com/kixel-ai/snek/pull/640) removes the last in-tree runtime, generated binding and test consumers. The remaining outside users are:

- [`kixel-ai/code`](https://github.com/kixel-ai/code) still has the live `rust2` input in `flake.nix`, `rust2-ffi` exports for `rs/kcode-client` in `justfile`, and `@rust2/std` imports in its web client. Its [`drop-wasm-client` quest](https://github.com/kixel-ai/code/blob/main/quest/m0/drop-wasm-client.md) and `AGENTS.md` require deleting `rs/kcode-client` and moving the Web/PWA UI to `moq/js/net`. That migration must land before `rust2` can be removed as a usable dependency.
- [`moq-dev/moq`](https://github.com/moq-dev/moq) has no active source or build consumer. Its old 0.23 `rust2-wasm` and `ffi-exporter` plans were retired or rebased onto native Rattle/snek and UniFFI. The remaining lockfile and quest-note mentions are historical records and need no migration for this deletion.
- [`kixel-ai/swole`](https://github.com/kixel-ai/swole) has historical quest references to the former `vango` and `rust2` tools. Its current plan says those tools are archived and being retired, while `swole test` and `swole check` remain standalone, so it is not a blocking consumer.

The four commits after [`4c9ccf9e`](https://github.com/kixel-ai/rust2/commit/4c9ccf9ea9084dae84224e42905ab7071a5cb441) are rust2's own SwoleSim, Windows/WebKit, CI and quest-document updates. None adds a downstream consumer or changes a port represented in the table below. The current downstream `AGENTS.md` files no longer name `vango test`; that wording survives only in historical rust2/swole quest text, while the standalone rules now describe `swole test` and `swole check`.

The required ledger issue could not be filed in [`kixel-ai/rust2`](https://github.com/kixel-ai/rust2) because GitHub archived the repository on 2026-12-25 and locked its issues. The archive's existing parking record is [issue #2170](https://github.com/kixel-ai/rust2/issues/2170). **Verdict:** keep the archive and its ledger until `kixel-ai/code` lands `drop-wasm-client`; after that migration, no active consumer remains and deletion is safe.

- **Port, don't redesign.** rust2's generators and runtimes for these languages work and are tested. What feeds them changes to Rattle's interface (in the `.rpkg.zst` bundle), in place of `rust2-extract`, 11,703 lines on nightly `rustc`, and what is under them to proven Rattle.
- **The path** becomes `.rt` → MIR → LLVM, by [`mir2llvm`](/docs/mir2llvm.md#straight-to-llvm), with the runtime and the glue in Rattle and proven too. Rust is a poor intermediate for a language that is about correctness and quick builds: it adds rules that MIR doesn't have, and `rustc` to what is trusted. `mir2rs` stays for Rust callers and `crates.io` materialization. Rattle's proof ends at the MIR, and all after it is only tested.
- **Compiler infrastructure** is shared in [`rattle-lower`](/rattle-lower/src/mono.rs). Its frozen `LoweredUnit` gives `mir2rs`, `mir2llvm` and `snek-ffi` one program, layouts, effects and export schema. The next steps are leaf-outlined SIMD dispatch and zero-copy safe-ABI types (`&[T; N]`, scalar `&mut`, `NonZero`/`Range`).
- **As few intermediates as each language allows:** Python, Kotlin and Node load native modules, so theirs call the crate directly. C and C++ get a header over the library, with no C source in between. Swift and Go use that header, as cgo is Go's way into native code.
- **Order:** C, C++, Python and Go began on `mir2rs`, `rustc` and glue in Rust. [C's calls through `mir2llvm`](/rattle/c_abi/README.md#a-library-that-c-calls) and [types of our own](/docs/snek-ffi.md#language-bindings) are there, and so are [the runtime in Rattle](/rattle/ffi_runtime/README.md#who-may-use-a-handle) and the C functions over it, which C, C++ and Go use. [Python's extension](/docs/snek-ffi.md#python) is Rattle over the same runtime, with no C ABI of ours between, and is the pattern for Kotlin. [Node](/docs/snek-ffi.md#node) uses one such addon. [Libraries for every platform](/docs/mir2llvm.md#every-platform) are there, and so are [lines for a debugger](/docs/mir2llvm.md#lines-for-a-debugger).
- **Make costly operations explicit.** What a call returns is a type of ours, and the next call takes it as it is, without a copy. To turn it into the language's own `str` or `list`, or back, the caller writes a call. A number that is the same in both, such as a `u32`, needs none. Decided 2026-12-24: ✅ this, for `snek ffi` and [`snek js`](/quest/m14/README.md), since callers are LLMs, which can write a conversion but can't remove a hidden one (rejected: a `str` or a `std::string` in the signatures, documented as a copy).
- **What a proof gives a binding:** `#[total]` proves that a function ends. That it is short, waits on nothing and calls nothing of the host isn't in that, so [`snek-ffi`](/docs/snek-ffi.md#leaf-calls) checks it on the MIR.
- **Hosts:** the bindings need no Rattle, but the quests that write Rattle do. The rest works from the MIR and [the recorded calls](/docs/testing.md#what-is-tested) of each crate. `just ci` passes on ARM64 Linux and [on a Mac](/docs/testing.md#on-a-mac), so run it on `azure-arm`, `mini`, `fedora` or `desktop`, and leave `azure-x64` to proofs.

### Where rust2's parts go

Paths are those of rust2's [`4c9ccf9e`](https://github.com/kixel-ai/rust2/tree/4c9ccf9ea9084dae84224e42905ab7071a5cb441) unless a row says otherwise.

| In rust2 | What becomes of it |
|---|---|
| `ffi/ir`, `ffi/cli`, `ffi/c`, `ffi/cpp`, `ffi/std` | Ported to [`snek-ffi`](/snek-ffi) and [`ffi_runtime`](/rattle/ffi_runtime) |
| `ffi/py` | Ported, as [`snek-ffi/src/python.rs`](/snek-ffi/src/python.rs) and [`cpython_glue`](/rattle/cpython_glue/src/lib.rt) |
| `ffi/kt` | Ported to [Kotlin and JNI](/docs/snek-ffi.md#kotlinjvm-and-android) |
| `ffi/go`, `ffi/runtime/go` | Ported to [`go.rs`](/snek-ffi/src/go.rs), for what `moq_wire` and `slab` have |
| `ffi/swift` | Ported to [`swift.rs`](/snek-ffi/src/swift.rs) for `moq_wire` and `slab`. Dart and C# (deleted from rust2 on 2026-12-11) are dropped unless requested |
| `ffi/node` | Ported to [`native.rs`](/snek-ffi/src/native.rs), as [one addon in Rattle](/docs/snek-ffi.md#node) |
| `ffi/release`, `ffi/pack` | Ported to [`snek ffi pack`](/docs/snek-ffi.md#packing-a-release) and [`snek ffi publish`](/docs/snek-ffi.md#publishing-a-packed-ffi-release) |
| `release/` (`rust2-release`) | Lean core (`plan`, `bump`, `publish`, cached `cargo-semver-checks`, `policy` ceilings) now lives in `snek-release`; GitHub PR bot (`run`/`verify`) was dropped for now |
| `bench/ffi`, `ffi/tests`, `ffi/fixtures` | Each language's quest takes the tests and measurements that apply to a Rattle crate |
| `nightly/extract` | Dropped. Rattle's interface (`.rpkg.zst`) replaces it |
| `nightly/ts` | Dropped for the wasm32 web backend ([m14](/quest/m14/README.md)) |
| `ffi/wasm`, `ffi/js`, `web/` | Dropped for `snek js`, which writes wasm32 from Rattle's MIR |
| `driver/pub`, `driver/lean` | Dropped, for Rattle and [`mir2llvm` translation validation](/docs/mir2llvm.md#each-function-against-its-mir). rust2 [deleted both](https://github.com/kixel-ai/rust2/pull/1596) already |
| `go/`, the translator to pure Go | Dropped, as Go stays covered by cgo. rust2 [deleted it](https://github.com/kixel-ai/rust2/pull/1353) already |
| `bench/build`, `bench/generation` | Dropped. They time rust2's own builds |
| `sh/` | Dropped. It is rust2's own CI, and `snek` and `swole` do that work here |

Decided 2026-12-24: ✅ LLVM builds every native binding, with the runtime and the glue in Rattle, and `mir2rs` is for Rust callers (rejected: Rust in between, and Rattle's own compiler on x86-64 beside LLVM, which would be a second path to test).
Decided 2026-12-24: ✅ Go stays on cgo for now (rejected: translating MIR to plain Go).
Decided 2026-12-23: ✅ drop `driver/pub`, `driver/lean`, `bench/build`, `bench/generation`, `sh/` and the pure-Go translator without a port (rejected: porting any of them).
Decided 2026-12-23: ✅ narrow `snek ffi` to the 8 languages `moq` ships, dropping Dart and C# unless requested (rejected: restoring Dart and C# from rust2 history).
Decided 2026-12-28 (maintainer, `/quest-plan`): ✅ enforce [`VISION.md`](/VISION.md) by removing React Native in [PR #642](https://github.com/kixel-ai/snek/pull/642) (keeping 7 native languages: C, C++, Python, Kotlin, Swift, Go, Node, plus Web), and spike direct `mir2llvm` FFI trampolines over pre-proved `ffi_runtime` + `mir2llvm-tv` on `slab` in [the spike note](/docs/direct-mir2llvm-ffi-spike.md). The result was **no-go for a cutover**, because the Go criteria are unmet: no direct library was built, and writing the wrappers without `slab_c` was not tried, so the direct path is not disproven. `VISION.md` stays unchanged and bindings stay on generated `.rt` glue (rejected: keeping React Native and editing `VISION.md`; keeping per-language generated `.rt` glue crates unquestioned despite 37 glue dirs and AnTT's 3,000-function crate ceiling ahead of `m18`).
Decided 2026-12-30 (maintainer, `/quest-plan` 24h PR audit): ✅ convert the remaining committed generated FFI glue directories in [PR #828](https://github.com/kixel-ai/snek/pull/828) to `generated = { from = ..., lang = ... }`, migrate the Kotlin reader-pump coverage, and retire only the redundant `moq_auth_kt` shadow port. Plan [`bound-ffi-runtime-nodes-and-wait-proof.md`](/quest/m13/bound-ffi-runtime-nodes-and-wait-proof.md) (`[S]`, closes [`#720`](https://github.com/kixel-ai/snek/issues/720)), defer the differential API fuzzer of `m12` behind a real `moq-ffi` consumer (it was already built, in [#753](https://github.com/kixel-ai/snek/pull/753)), and leave direct `mir2llvm` FFI trampolines parked without an immediate re-spike.
Decided 2026-12-28 (maintainer, `/quest-plan`, PR `#659`): ✅ harden the shipping native FFI stack across four parallel quests — C/JNI `entering.rs`/`crossing` validation under `Facts::ALL` ([PR #683](https://github.com/kixel-ai/snek/pull/683)), link/load-time semantic ABI handshakes + `[[nodiscard]] snek_status` returns + Node/Kotlin contract checks ([PR #707](https://github.com/kixel-ai/snek/pull/707)), opaque non-forgeable `T_ref`/`T_mut`/`hold` borrows + `Loan::View` aliasing checks + safe-Go `Read`/`Write` removal ([PR #692](https://github.com/kixel-ai/snek/pull/692)), and Python `abi3`/`abi3t` `Value` alignment + `Exporter` `bf_releasebuffer` + `Kept.dispose` + `#![never_panics]` + stable-ABI `__init_subclass__` sealing ([PR #677](https://github.com/kixel-ai/snek/pull/677)) — leaving React Native removal to PR `#642` and the separate direct-trampoline spike to PR `#643` (rejected: leaving prose-only ABI/aliasing/alignment rules across FFI targets).
Decided 2026-12-27: ✅ port the lean core of `rust2-release` (`plan`, `bump`, `publish`) into `snek` under [m20](/quest/m20/README.md) and drop its PR bot for now (rejected: leaving `rust2-release` unowned or porting `run`/`verify`).

**No decision covers these**, and they have nothing to do with Rattle: `vango/`, `cancel/`, `step/`, `xtask/`, `nix/`, `site/`, `bench/lint`, and `cancel`, `lite`, `vango` and `vm` below `nightly/driver/`. rust2's own rule is that each project moves out once it earns a repository. [The m14 milestone](/quest/m14/README.md) records the remaining web work.
