# snek ffi: eight native languages without rust2

## Goal

`snek ffi` writes the bindings of a proven crate for the eight native languages `moq` ships (C, C++, Python, Kotlin, Swift, Go, Node and React Native), and packs them for each language's registry. It reads what Rattle's compiler says of the crate, and needs no `rustc_private`. With [`snek js`](/quest/m14/README.md) for the web, nothing here needs [rust2](https://github.com/kixel-ai/rust2) any more.

Non-goals: exporting a crate that is written in Rust, Dart/C# (deferred until requested), and publishing a package.

## Plan

- **Port, don't redesign.** rust2's generators and runtimes for these languages work and are tested. Only what feeds them changes: Rattle's `interface.txt` in place of `rust2-extract`, 11,703 lines on nightly `rustc`.
- **The path stays** `.rt` → MIR → `mir2rs` → `rustc`, with the glue around the safe functions that `mir2rs` writes. Rattle's proof ends at the MIR. The glue, the runtimes and each language's compiler are only tested.
- **Then the runtime and the glue move to Rattle,** once the languages have landed: [C functions in `mir2rs`](/quest/m13/c-functions-in-mir2rs.md), [handles and buffers](/quest/m13/ffi-runtime-handles.md), [borrows and threads](/quest/m13/ffi-runtime-borrows.md), and [the glue](/quest/m13/ffi-glue-in-rattle.md). The C ABI stays, so no binding changes, and the recorded calls test the new runtime. Decided 2026-12-24: ✅ prove them in Rattle, as the goal is pure Rattle (rejected: keep `snek-std` in Rust).
- **A type of its own for each difference:** where a language's own type would change a value or copy it, the binding gives a type of the shared runtime, and turning that into the language's own is a call that the caller writes. So lent bytes are `snek::bytes` in C++ and `rt.Bytes` in Go, text stays UTF-8 where a language has UTF-16, and a `u64` above 2^53 isn't a JavaScript number. What is the same on both sides, such as a `u32`, is the language's own. Decided 2026-12-24: ✅ this, for `snek ffi` and [`snek js`](/quest/m14/README.md) (rejected: converting without a word).
- **What a proof gives a binding:** `#[total]` proves that a function ends. That it is short, waits on nothing and calls nothing of the host isn't in that, so [`snek-ffi`](/README.md#leaf-calls) checks it on the MIR.
- **Hosts:** the bindings need no Rattle, but the four quests that move to it do. The rest works from the MIR and [the recorded calls](/README.md#what-is-tested) of each crate. `just ci` passes on ARM64 Linux and [on a Mac](/README.md#on-a-mac), so run it on `azure-arm`, `mini`, `fedora` or `desktop`, and leave `azure-x64` to proofs.

### Where rust2's parts go

Paths are those of rust2's [`4c9ccf9e`](https://github.com/kixel-ai/rust2/tree/4c9ccf9ea9084dae84224e42905ab7071a5cb441) unless a row says otherwise.

| In rust2 | What becomes of it |
|---|---|
| `ffi/ir`, `ffi/cli`, `ffi/c`, `ffi/std` | Ported to [`snek-ffi`](/snek-ffi) and [`snek-std`](/snek-std) |
| `ffi/cpp` | Ported by [C++ and one library of several crates](/quest/m13/rattle-ir-and-ffi-core.md) |
| `ffi/py`, `ffi/kt` | Ported by [Python and Kotlin](/quest/m13/ffi-python-and-kotlin.md) |
| `ffi/swift`, `ffi/go`, `ffi/runtime/go` | Ported by [Swift and Go](/quest/m13/ffi-swift-and-go.md). Dart and C# (deleted from rust2 on 2026-12-11) are dropped unless requested |
| `ffi/node`, and React Native, deleted that day too | Ported by [Node and React Native](/quest/m13/ffi-node-and-react-native.md) |
| `ffi/release`, `ffi/pack` | Ported by [the packager](/quest/m13/ffi-release.md) |
| `bench/ffi`, `ffi/tests`, `ffi/fixtures` | Each language's quest takes the tests and measurements that apply to a Rattle crate |
| `nightly/extract` | Dropped. `interface.txt` replaces it |
| `nightly/ts` | Its runtime moves to [`mir2js`](/quest/m14/README.md), and its compiler is dropped |
| `ffi/wasm`, `ffi/js`, `web/` | Dropped for `mir2js`, which needs no WebAssembly |
| `driver/pub`, `driver/lean` | Dropped, for Rattle and [`wasm2lean`](/wasm2lean). rust2 [deleted both](https://github.com/kixel-ai/rust2/pull/1596) already |
| `go/`, the translator to pure Go | Dropped, as Go stays covered by cgo. rust2 [deleted it](https://github.com/kixel-ai/rust2/pull/1353) already |
| `bench/build`, `bench/generation` | Dropped. They time rust2's own builds |
| `sh/` | Dropped. It is rust2's own CI, and `snek` and `swole` do that work here |

Decided 2026-12-23: ✅ drop `driver/pub`, `driver/lean`, `bench/build`, `bench/generation`, `sh/` and the pure-Go translator without a port (rejected: porting any of them).
Decided 2026-12-23: ✅ narrow `snek ffi` to the 8 languages `moq` ships, dropping Dart and C# unless requested (rejected: restoring Dart and C# from rust2 history).

**No decision covers these**, and they have nothing to do with Rattle: `vango/`, `release/` (`rust2-release`), `cancel/`, `step/`, `xtask/`, `nix/`, `site/`, `bench/lint`, and `cancel`, `lite`, `vango` and `vm` below `nightly/driver/`. rust2's own rule is that each project moves out once it earns a repository. [The last quest](/quest/m14/delete-rust2.md) lists those that still have users.
