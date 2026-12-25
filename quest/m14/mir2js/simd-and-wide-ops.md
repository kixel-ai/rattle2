# [M] Scalarized stdlib byte scans and fast 64-bit arithmetic in mir2js

## Goal

Eliminate the 10–20× slowdown from lane-emulated SIMD byte scans across MoQ's cores (`core::cmp::scalars`, `core::slice::ascii::runs`, and `rbsp::start_code::find`) and close `mir2js`'s 3–25× wide-integer slowdowns (`varint::size` at 22 ns vs 6 ns `moq/js`, `varint::written` at 280 ns vs 11 ns WASM) through boundary-safe 53-bit range extensions on `rattle-ir`'s shared range analysis, inline `number` fast-paths, and unboxed `(lo, hi)` 32-bit pair lowering for true 64-bit loops.

Non-goals: implementing WASM `simd128` kernels (handled by [`mir2llvm --target wasm32`](/quest/m13/llvm-wasm32.md) and [the WASM sidecar quest](/quest/m14/mir2js-wasm-sidecar.md)) or changing Rattle's MIR proof boundary.

## Plan

- **Replace the 3 stdlib SIMD entry points and route `rbsp` through `rattle-ir`'s proven scalar-peer hook:**
  - Auditing all seven MoQ MIRs shows zero user SIMD outside `rbsp::start_code::find` (`moq_mux_core`); 100% of SIMD in `slab`, `moq_auth`, `moq_track`, `qmux`, `moq_wire`, and `moq_route` comes from `core::cmp::scalars::impl-InLanes-for-{u8,i8}::marks_of_{step,two}`, `core::slice::ascii::runs::{is_ascii_*, change_case*}`, and `core::str::utf8::automaton::skip_valid` (already stubbed to `return 0` in [`mir2js/src/emit.rs`](/mir2js/src/emit.rs)).
  - Replace the outer entry points `core::slice::ascii::runs::{is_ascii, change_case}` and `core::cmp::scalars` bulk search/eq/cmp (`impl-Searched-for-{u8,i8}::has`, `eq_by_blocks`, `partial_cmp_by_blocks`) with tight scalar / `Uint8Array.prototype.indexOf` helpers pinned by MIR hash (deleting 16–39 vector functions per crate and cutting 4 KiB scan time from 4.6–9.1 ns/byte to ~0.4–0.6 ns/byte).
  - Lower `rbsp::start_code::find` (and `wire_simd` when targeting JS) via `rattle-ir`'s `mir/peers.txt`-verified scalar-peer hook from [the shared range and scalar-peer quest](/quest/m13/rattle-ir-ranges-and-peers.md) to its proven scalar twin (`rbsp::start_code::rest`).
- **Extend `rattle-ir`'s shared range analysis with boundary-safe field summaries:**
  - Honor [`Repr::valid`](/rattle-ir/src/syntax.rs) bounds on newtypes (`NonZero`, `below!`).
  - Add whole-program field-range summaries joining values stored to `(Type, variant, field)` so heap loads of bounded internal `usize`/`u64` fields (`BTreeMap` node counts, `VecDeque` lengths, `Decoder.pos`) do not reset to `Range::ANY`.
  - **Export-boundary soundness rule:** any field of a struct or enum type reachable from an export's parameters (including slice or `Vec` element types constructed by a JavaScript caller, such as `Edit::new(&[EditEntry])` in [`rattle/moq_mux_core/src/edit.rt`](/rattle/moq_mux_core/src/edit.rt)) or shared across packages through `js_std` **must keep its full type range** (or its boundary-validated `Repr::valid` range), never narrowed from program-internal stores alone.
  - Raise or specialize past `MOST_CALLS = 8` for small hot helpers so call fan-in does not widen plain indices to `rs.Wide`.
- **Inline `number` fast-paths for wide comparisons and adds ([`mir2js/src/ops.rs`](/mir2js/src/ops.rs)):**
  - For wide comparisons against safe constants (`u64 < 64` in `moq_coding::coding::varint::size`), emit inline `typeof a === "number" && a < 64` (unsigned limbs are always `>= 2^53`) rather than calling `rs.lt(a, 64)`.
  - Emit inline `typeof a === "number" && typeof b === "number"` fast-paths for hot wide comparisons and sums/differences where one or both operands may exceed `2^53`.
- **Dual-register `(lo, hi)` Int32 scalarization for true-64-bit loops:**
  - In loops carrying wide integers whose range escapes `SAFE` and that execute wrapping/bitwise operations (`wrapping_mul`, `xor`, shifts, rotates — such as FNV-1a in `varint::written`), represent the local as two unboxed `Int32`/`Uint32` locals `(x_lo, x_hi)` using `Math.imul` and `>>> 0`, converting to/from `rs.Wide` via `rs.join(hi, lo)` only at loop boundaries. This removes per-iteration `{ hi, lo }` object allocations without relying on `BigInt`.
- **Proven vs tested & checks:**
  - **Proven** by Rattle: the input MIR (and `mir/peers.txt` scalar-peer equivalence theorems). **Tested only:** scalar stdlib replacements, range summaries, inline fast-paths, and `(lo, hi)` loop lowering.
  - Replay all recorded calls for `varint`, `moq_mux_core`, `moq_auth`, `moq_wire`, `moq_route`, `qmux`, `slab`, `mir2js/tests/wide.mjs`, `bounds.mir`, and `programs.rs` in Node, Bun, Chromium, and Node debug builds, including caller-constructed `EditEntry` inputs with `>= 2^53` `Limbs64` fields.
  - Add targeted differential and unit tests covering byte search boundary indices, ASCII `0x80` boundaries, `Repr::valid` bounds, export-parameter struct fields like `EditEntry.duration` not unsoundly narrowed from internal stores alone, signed/unsigned fast-path comparisons, and `(lo, hi)` multiply/add carry propagation (without `mir2js/tests/planted.py`, deleted by [`delete-mutants`](/quest/m9/test-purge/delete-mutants.md)).
  - Measure `just js-bench` (`varint::size`, `varint::value`, `varint::written`) and 4 KiB byte/`rbsp` scans in V8 and Bun and update [`README.md`](/README.md).

## Required

- [Shared range analysis and verified scalar-peer selection in rattle-ir](/quest/m13/rattle-ir-ranges-and-peers.md) - lifts `bounds.rs`/`range.rs` into `rattle-ir` and supplies `mir/peers.txt`-verified scalar-peer lowering

## Related

- [Active-variant enums, GC drop elimination, and JS-specific lowering in mir2js](/quest/m14/mir2js/enums-and-gc-drops.md) - sharpens range facts further via `miropt` inlining and JS lowering
- [Compile MoQ's proven cores to TypeScript](/quest/m14/mir2js-collections-and-moq.md) - final V8/Chromium/Bun speed report
- [Call a proven loop in place of lanes where a target has no vector registers](https://github.com/kixel-ai/rattle2/issues/239) - adjacent scalar-peer work for `mir2rs` / `mir2llvm`

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
