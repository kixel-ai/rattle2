# [M] Export the real APIs, their answers, and what is total

## Goal

What is committed for each crate has all that a binding needs: the MIR of the functions that a caller wants and not only of our tests, recorded answers for them, and which of them Rattle proved to end. Then no other quest from `m13` to `m15` needs Rattle for these crates.

## Plan

**Exports**

- A crate's MIR holds only what its `exports` name, since [`print.sh`](/rattle/print.sh) gives `mirtext` that list. [`moq_auth`](/generated/moq_auth/mir2rs.toml), [`moq_route`](/generated/moq_route/mir2rs.toml) and [`kuic_base`](/generated/kuic_base/mir2rs.toml) list only scripts for tests, so `Scope::authorize` isn't in the MIR at all. `slab`, `moq_track` and `moq_mux_core` already list their API.
- Choose what a caller of `moq_auth`, `moq_route`, `kuic_base` and `moq_wire` needs, from what `moq` calls in the originals. Export that, and prove them again.
- Many of these take types of another crate, such as `Prefixes` of `kixel_net`. [The auth and media cores](/quest/m9/mir2rs-ffi-browser-parity.md) make such types and parameter names cross.

**Answers**

- The interpreter's answers are for whole scripts today, one hash or text for each input. Also record the single calls of each script, one a line: the function, its arguments and its result. Every language then replays the same file, and a failure names the call.
- Cover each export of these seven crates, `boundary`, `spike`, `comb`, `h264_transform` and `wire_simd` at least once, and fail if one has no call. [`mir2js`](/quest/m14/mir2js-core-spike.md) and [`mir2llvm`](/quest/m15/mir2llvm-spike.md) translate the last three, whose scripts aren't in the MIR. `varint`'s answers are single calls already.

**`total`**

- [`mirtext`](/rattle/mirtext/src/interface.rt) prints a function's clauses, but no attribute, so neither `#[total]` nor `#![total]` reaches us. Print one line, `total`, in each `public_fn` that has either, methods included.
- A function with only `total_if` ends under a condition, so it doesn't get the line. Neither does one marked `#[partial]` in a crate with `#![total]`.
- [`interface.rs`](/mir2rs/src/interface.rs) reads the line, and still refuses one that it doesn't know.
- Test it on [`boundary`](/rattle/boundary) with a function of each kind: total by itself, by its crate, only under a condition, and `#[partial]`.

**Planted bugs:** a `mirtext` that also prints `total` for `total_if`, a recorded call with a wrong result, and an export that no call covers. See each fail.

## Required

- [Auth and media cores in every language](/quest/m9/mir2rs-ffi-browser-parity.md) - lets types of another crate cross, and adds names and doc comments to `interface.txt`

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64 - `fedora` and `desktop` do, so leave `azure-x64` free
