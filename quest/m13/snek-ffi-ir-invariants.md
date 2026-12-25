# [S] Tighten snek-ffi IR invariants, remove silent fallbacks, and fix u128/i128 is_exact

## Goal

Make invalid `snek-ffi::ir` return/loan states and cross-table index mixups unrepresentable via branded type IDs and a typed `ReturnSpec`, eliminate silent `String::new()` fallbacks on mismatched `(Access, Form)` pairs in `snek-ffi/src/call.rs`, and fix the live `u128`/`i128` `is_exact` divergence in `snek-ffi/src/collect.rs` while keeping serialized `api.json` byte-compatible.

Non-goals: severing `snek-ffi` from `mir2rs` onto `rattle-ir::ExportSchema` (owned by [`mir2rs-on-rattle-ir.md`](/quest/m13/mir2rs-on-rattle-ir.md)) or porting language glue to Rattle (owned by [`ffi-glue-c.md`](/quest/m13/ffi-glue-c.md) and [`ffi-glue-direct.md`](/quest/m13/ffi-glue-direct.md)).

## Plan

Culprit PR for the `is_exact` `u128`/`i128` divergence: [PR #253](https://github.com/kixel-ai/rattle2/pull/253).

Decided 2026-12-25:
- ✅ Brand `RecordId`/`EnumId`/`ObjectId`/`SliceId` (using `#[serde(transparent)]`) and replace parallel `Function::loans` + `holds` + `is_group()` `unreachable!` with a typed `ReturnSpec` preserving byte-identical `api.json` serialization, while fixing `snek-ffi/src/collect.rs`'s `u128`/`i128` `is_exact` bug immediately rather than waiting behind `m9/graduate` (rejected: deferring `snek-ffi::ir` cleanup until all 8 language backends land).

Implementation:

- **Fix live `u128`/`i128` `is_exact` divergence ([`snek-ffi/src/collect.rs`](/snek-ffi/src/collect.rs)):**
  - Match [`mir2rs/src/surface.rs`](/mir2rs/src/surface.rs) by treating `Surface::Scalar(name)` with `name.ends_with("128")` as non-exact (`!name.ends_with("128")`) so `Function::rebuilds` accurately classifies `Vec<u128>`/`Vec<i128>` until `mir2rs-on-rattle-ir.md` deletes the duplicate helper.
- **Branded IDs and typed `ReturnSpec` ([`snek-ffi/src/ir.rs`](/snek-ffi/src/ir.rs), [`snek-ffi/src/collect.rs`](/snek-ffi/src/collect.rs), [`snek-ffi/src/abi.rs`](/snek-ffi/src/abi.rs), language emitters):**
  - Replace raw `usize` payloads in `Type::{Record, Enum, Object, Slice}` with `#[serde(transparent)]` newtypes (`RecordId`, `EnumId`, `ObjectId`, `SliceId`) and typed `Index` lookups on `Api` so indices cannot be mixed across tables.
  - Replace `Function::{ok, err, holds, loans}` and `is_group()`'s `unreachable!("a group is a tuple")` with a typed `ReturnSpec` storing each return slot paired with its `Option<Arg>` loan (and explicit `Group(Vec<ReturnSlot>)` vs single/tuple/result forms) so `loans` length mismatch and non-tuple groups are unrepresentable; keep `api.json` serialization byte-identical via serde adapter.
- **Eliminate silent `String::new()` fallbacks ([`snek-ffi/src/call.rs`](/snek-ffi/src/call.rs)):**
  - If `snek-ffi/src/call.rs` still exists (not yet retired by [`ffi-glue-direct.md`](/quest/m13/ffi-glue-direct.md)), return `Result<String>` from `call` / expression emission and refuse invalid `(Access, Form)` combinations loudly instead of emitting `String::new()`.
- **Proven vs tested & verification:**
  - **Proven:** only input Rattle MIR (64-bit). **Tested only:** `snek-ffi` IR, collectors, and generated bindings.
  - Verify committed `api.json` locks stay byte-identical (`snek-ffi/tests/committed.rs`), add unit tests covering `Vec<u128>` `rebuilds` classification and invalid `(Access, Form)` refusal (if `call.rs` remains), and run `just ci` on `linux` or `macos`.

## Related

- [Write the C functions of snek ffi in Rattle](/quest/m13/ffi-glue-c.md) - also edits `snek-ffi/src/ir.rs` and `snek-ffi/src/collect.rs`
- [Write the Python extension of snek ffi in Rattle](/quest/m13/ffi-glue-direct.md) - eventually retires `snek-ffi/src/call.rs`
- [Migrate mir2rs onto rattle-ir's shared middle-end and sever snek-ffi from mir2rs](/quest/m13/mir2rs-on-rattle-ir.md) - removes `snek-ffi`'s `mir2rs` dependency and duplicated `is_exact`

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
