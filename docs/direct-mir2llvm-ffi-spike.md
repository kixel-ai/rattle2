# Direct `mir2llvm` FFI trampoline spike

Decided 2026-12-28 on `azure-arm` (`aarch64`, Linux). **No-go for a cutover.**

No direct library was built, for C or for CPython, so the Go criteria are unmet. **Writing the wrappers
without the generated `slab_c` crate was not tried**, so this does not disprove the direct path. Bindings
stay on the generated `.rt` glue.

## Direct lowering result

The original hand-written probe used `mir2llvm::translate` with `rattle/slab`'s package and
interface. Its binding was deliberately small. The export map named the requested symbol,
`handles` contained `slab::cache::Cache`, and the `push` case described `slab::arena::GroupId` as
`[u64; 2]`. `Facts::ALL` and the host target were enabled.

| Probe | Result |
|---|---|
| Export `slab::cache::impl-Cache::allocated` with `Cache` marked as a handle | **Emitted** a 1,556-byte LLVM module with `slab_Cache_allocated`. This accepts an existing address only. |
| Export `slab::cache::impl-Cache::push` with `Cache` marked as a handle and `GroupId` as `[u64; 2]` | **Emitted** a 273,185-byte LLVM module. The slice borrow is lowered, but no handle allocation or lifetime guard is added. |
| Export `slab::cache::impl-Cache::new` with `Cache` marked as a handle | **Refused** because `Cache` has no C representation. The error is `a struct needs repr(C), and nothing else in it`. |
| Export `slab::cache::impl-Cache::new` with `Cache` marked as a pointer | **Refused** because `Cache` is not one address. The error is `it isn't one address, and nothing more`. |
| `snek c slab` without a generated binding | **Refused** because `rattle/slab/snek.toml` has no `[c]`. |

The direct `push` and receiver probes show that a naïve direct export can lower target methods once
their ordinary argument descriptions are available. The constructor is refused in that mode because
`slab::cache::Cache` is a hidden Rattle object and the target package has no operation that creates
the `Handle<Cache>`. Marking the hidden value as a C handle or pointer cannot supply that operation.

A wrapper has to supply it, with `ffi_runtime::call::handle` and the borrow and cleanup paths. Copying
those bodies out of the proven `slab_c` package would only translate the generated path again, so no
test here does that. `ffi_runtime` and `ffi_free` also have no packages of their own to join, since
neither names exports.

Option A would require a new proven type-erased `ffi_runtime` core with storage, drop and vtable
operations, plus LLVM trampolines and a new validation surface. The time-boxed spike did not build
that core. Option B needs those packages and a backend that writes wrapper MIR from
`LoweredUnit`. Neither exists, so neither option is ready for a safe cutover.

## Measurements

Direct build latency and call latency were not measured, since there is no direct library.

For the generated baseline, the clean-worktree measurements were as follows. The first run
populated the shared build cache. The repeat was warm-cache and did not include a one-line source
edit.

| Operation | First observed wall | Warm wall / user / system | Output |
|---|---:|---:|---|
| `rattle/snek.sh ffi slab --lang c,python` | 11.276 s | 0.472 / 0.275 / 0.084 s | C and Python glue, headers and package files |
| `rattle/snek.sh c slab_c --level 3` | 1.756 s | 2.040 / 1.814 / 0.206 s | `libslab_c.so` 81,752 bytes, `libslab_c.a` 94,296 bytes |
| `rattle/snek.sh prove --check rattle/slab_c rattle/slab_py` | 24.521 s | 0.953 / 0.801 / 0.332 s | 6 proof steps ran and 63 were reused on the first run |

The generated C glue has 11 `.rt` files and 1,213 `.rt` lines. It contains 12 `begin()` calls,
23 `end()` calls, 24 `call::take` calls, 3 closure-based lends and 22 `is_none()` guards. The
generated Python glue has 13 `.rt` files and 1,678 `.rt` lines. It contains 4 real `begin()` calls,
27 real `end()` calls, 4 `call::take` calls and 36 closure bodies. Text in error messages is
excluded from those counts.

## What is proven and what is tested

Rattle proves the MIR of `slab`, `ffi_runtime`, `ffi_free` and generated `slab_c`. `slab_py` is
conditional on its 66 foreign-code axioms.

MIR to LLVM lowering, LLVM optimization and the C and Python callers are tested. This spike makes no proof claim about a direct trampoline that was not emitted or about CPython's ABI.

## Obligation inventory

A direct path would take over each of these unproven. The spike emitted no wrapper, so none was validated
there.

| Obligation | Existing generated path |
|---|---|
| `Borrow::begin` and `Near::begin` preconditions | Rattle proves generated `slab_c` MIR, including its `IsSome` and `IsThere` guards |
| `end()` and rollback on every error path | Rattle's linear checker checks generated bodies. The C glue has 23 explicit `end()` calls |
| Single free and ownership transfer through `free_with` and `Owned` | Rattle proves `ffi_runtime` and `ffi_free`. The C glue calls `ffi_free::free` four times |
| Target preconditions, nulls and enum validity | Generated Rattle glue and `c_export` supply the checks, and Rattle proves the generated MIR |
| Callback, CPython refcount and exception behavior | `slab_py` is conditional on its 66 foreign-code axioms and its runtime suites are tested |

## Translation validation

`mir2llvm-tv` validates functions that have a corresponding MIR item. The
`an_untracked_public_trampoline_is_rejected` control appends an externally callable
`slab_c_trampoline` to an otherwise valid module. TV rejects it with
`anyone can call it, and it isn't an export`. This establishes fail-closed handling for an
unlisted public function. It does not inject or distinguish a missing `Borrow::begin`, a dropped
`end()` or an omitted `free_with` operation. No direct C trampoline in this spike reached the point
where those obligations could receive fault-injected controls.

The existing TV controls still catch arithmetic, layout, aliasing, memory-access and trap mutations
in emitted LLVM. They do not establish a linear-cleanup theorem for a function outside the MIR
input.

## Runtime suites

The existing generated libraries passed the replay, misuse and sanitizer suites.

- `quest gate bash -euc 'snek-ffi/test.sh slab handles'` passed the `slab` recorded-call replay under AddressSanitizer and the shared `boundary_c` and `lent_c` handle-lifetime misuse run. The handle test does not exercise `slab_c`-specific misuse cases.
- `quest gate bash -euc 'snek-ffi/python/test.sh'` passed the full newest, oldest and free-threaded Python suite. The slab replay reported `slab agrees: 55 steps and 93 cases`, and `test.py` passed its 20-test run on each supported interpreter mode.

These are tests against Rattle's interpreter and the host runtimes. They do not test a direct library
because none was emitted.

## Decision and follow-up boundary

The mandatory Go criteria are not satisfied. Generated C and Python replay, misuse and sanitizer
tests pass, but no direct C or CPython library exists, no direct latency is measured and no
fault-injected validation covers a wrapper's linear obligations. The result is **no-go** for cutting over `snek-ffi` and **no VISION.md revision**
from this spike.

No glue was deleted. The current checkout tracks 7,011 lines in `snek-ffi/src/rattle` plus
`snek/src/glue.rs`, and 61,727 lines in 27 language glue directories matching the generated C,
Python, Kotlin and Node families. A successful future cutover could remove roughly 68,738 lines and
those 27 generated directories after a replacement runtime is proven. This spike removes zero lines
of glue. The current m18 consumers retain the generated path and its AnTT surface. A future cutover
quest needs the `LoweredUnit` wrapper synthesizer, direct C and CPython validation, direct runtime
latency and fault-injected linear-obligation checks.
