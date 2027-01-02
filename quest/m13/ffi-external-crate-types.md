# [S] Resolve exported [external] crate types in snek ffi and retire rattle/slab_store

## Goal

Let `snek ffi` resolve exported types from pinned `[external]` crates using commit-verified source bytes from `external::resolve_cached` / `Externals::files()` (preserving byte-for-byte binding parity with local copies and failing closed with `run snek fetch --sources` when cached sources are absent), explicitly settle the `snek fetch` vs MIR-only host contract for `generated` glue crates whose source crates export `[external]` types ([`snek/src/ffi.rs:479-509`](/snek/src/ffi.rs#L479-L509), [`snek/src/main.rs:2146-2150`](/snek/src/main.rs#L2146-L2150)), and retire the local shadow port `rattle/slab_store` onto `[external.slab_store]`.

Non-goals: changing `mir2rs` Cargo crate linking (`#960`), downloading external Git repositories implicitly during offline commands, or changing the generated C/C++/Python/Kotlin/Swift/Go/Node ABI for `slab`.

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-import` for [`#985`](https://github.com/kixel-ai/snek/issues/985)):
- ✅ Plan as an unblocked `[S]` quest in `m13` rather than an immediate `[XS]` fix PR, because `snek fetch` (without `--sources`) invokes `glue::write_all` -> `ffi::names()` on MIR-only hosts (`snek/src/ffi.rs:479-480`, `snek/src/main.rs:2146-2150`), so resolving `[external]` sources requires deliberately settling the `snek fetch` vs MIR-only host contract, reading verified bytes via `Externals::files()`, resolving transitive externals, and retiring `rattle/slab_store` cleanly (rejected: blind `[XS]` fix requiring `~/.cache/snek/git/<rev>` unconditionally and breaking MIR-only `snek fetch`; waiting on closed `kixel-ai/snek#816` or orthogonal `mir2rs` issue `kixel-ai/snek#960`).

Verified baseline on `main`:
- [`snek-ffi/src/rattle/types.rs:67-80`](/snek-ffi/src/rattle/types.rs#L67-L80) explicitly rejects any exported type where `self.names.is_outside(path)` is true, and records resolved crate names into `self.crates` (emitted into generated `deps = [...]` at [`snek-ffi/src/rattle.rs:301-306`](/snek-ffi/src/rattle.rs#L301-L306)).
- [`snek-ffi/src/rattle/names.rs:15-67`](/snek-ffi/src/rattle/names.rs#L15-L67) (`Names::add`, `add_outside`, `is_outside`, `file`) reads `.rt` `mod`/`use` trees from disk via `std::fs::read_to_string`.
- [`snek/src/ffi.rs:479-509`](/snek/src/ffi.rs#L479-L509) (`fn names`) runs `manifest.declared(...)` on an unresolved `Manifest` (which misses transitive `[external]` dependencies of external crates) and calls `names.add_outside(&module_name(&it))` for every `manifest.outside(&it)` crate because plain `snek fetch` runs `glue::write_all` on MIR-only hosts ([`snek/src/main.rs:2146-2150`](/snek/src/main.rs#L2146-L2150), [`snek/src/cmd/fetch.rs:5-11`](/snek/src/cmd/fetch.rs#L5-L11)).
- [`snek/src/external.rs:76-153`](/snek/src/external.rs#L76-L153) and [`snek/src/external.rs:265-296`](/snek/src/external.rs#L265-L296) already implement commit-checked per-file Git SHA-1 blob verification (`Tree::cached`, `Externals::files`, `resolve_cached`, `resolve`).
- [`quest/m14/README.md`](/quest/m14/README.md) (2027-01-01 Agent deferral decision) had to retain `rattle/slab_store` during PR `#917` solely because [`rattle/slab/snek.toml:1-6`](/rattle/slab/snek.toml#L1-L6) exports `slab_store::store` types (aliased as `slab::store`) into `generated` glue crates ([`rattle/slab_c/snek.toml:1-4`](/rattle/slab_c/snek.toml#L1-L4), `slab_kt`, `slab_node`, `slab_node_raw`, `slab_py`, `slab_pyraw`).

Implementation steps:

1. **Settle the `snek fetch` vs MIR-only host contract (`snek/src/cmd/fetch.rs`, `snek/src/main.rs`, `snek/src/ffi.rs`):**
   - Trace every caller of `glue::write_all`, `glue::stage_for_names`, and `ffi::names()` (`snek fetch`, `snek c`, `snek rs`, `snek js`, `snek ffi`, `snek ffi pack`, `snek test`).
   - Make the contract explicit and fail-closed: only require cached external `.rt` sources when a crate's exported FFI surface actually references an `[external]` crate (or have `snek fetch` fetch the external sources needed by `generated` glue crates), and fail closed with an actionable `run snek fetch --sources` error whenever required cached commits are absent on disk. Document the chosen contract clearly in `docs/` and CLI error text.
2. **Resolve verified `[external]` bytes in `Names` and `snek/src/ffi.rs`:**
   - Extend `Names` ([`snek-ffi/src/rattle/names.rs`](/snek-ffi/src/rattle/names.rs)) to parse `.rt` `mod`/`use` trees from commit-verified in-memory `BTreeMap<String, Vec<u8>>` bytes supplied by `Externals::files()` rather than raw unverified `fs::read_to_string` over cache paths.
   - Run `external::resolve_cached` before building `Names` in [`snek/src/ffi.rs:479-509`](/snek/src/ffi.rs#L479-L509) so transitive `[external]` dependencies of external crates resolve cleanly.
   - Verify `self.crates` ([`snek-ffi/src/rattle.rs:301-306`](/snek-ffi/src/rattle.rs#L301-L306)) emits valid `deps = [...]` in generated `snek.toml` (handling aliases such as `slab::store` and external crate names cleanly across all 7 languages).
3. **Retire `rattle/slab_store` and verify parity + negative controls:**
   - Switch `rattle/slab` onto `[external.slab_store]`, update remaining `rattle/slab_store` test and doc references ([`snek/tests/consumer.rs:513-593`](/snek/tests/consumer.rs#L513-L593), [`scripts/quest_paths_test.py:224`](/scripts/quest_paths_test.py#L224) / `309` / `438` / `556`, and [`rattle/moq_session/README.md`](/rattle/moq_session/README.md) line 37), and delete local shadow port `rattle/slab_store`.
   - Verify byte-for-byte binding parity across all generated `slab` crates (`slab_c`, `slab_kt`, `slab_node`, `slab_node_raw`, `slab_py`, `slab_pyraw`) and headers/packages before vs after retirement.
   - Add unit/integration tests covering: (a) transitive external type export parity, (b) missing cached external commit failing closed with `run snek fetch --sources`, and (c) tampered external blob failing closed against commit SHA-1 verification.
4. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** `rattle/slab` and its generated glue crates remain **proven** by Rattle/AnTT (`snek prove --check`; refresh committed MIR via `just mir --upload` if `sources.sha256` updates).
   - **Tested only:** `snek-ffi` unit tests, `just test-external`, binding byte-parity and negative controls, `just fix`, and `nix develop --command quest gate just ci`.

## Closes

- [snek ffi: export types of a pinned [external] crate](https://github.com/kixel-ai/snek/issues/985)

## Related

- [m14 README](/quest/m14/README.md) - deferred `rattle/slab_store` retirement onto `#985`
- [Port snek-ffi C/C++/Go/Swift to Rattle](/quest/m24/rattle-snek-ffi-c-cpp-go-swift.md) - Wave 3 native-Rattle port carries forward external-crate type resolution

## Hosts

- linux - runs `just test-external`, `snek prove --check`, and `just ci`
- x86_64
- aarch64
