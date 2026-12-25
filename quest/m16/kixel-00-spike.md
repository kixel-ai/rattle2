# [M] Spike Rattle-first kixel-00 wire, auth-scope, and 0-RTT link core

## Goal

Build and prove a compact Rattle-first prototype of `kixel-00-wip`'s core link seam (unified `SETUP`, split multicast/unicast `AUTH` scopes, bounded 0-RTT optimistic stream buffering, and partitioned stream-type/datagram namespace demux), compile that single `.rt` crate through `mir2rs` (Rust), `snek js` (plain TypeScript), and `snek ffi` (C and Python), and report observed edit-to-proof turnaround, TypeScript bundle size, and direct-consumption ergonomics to decide whether `kixel-00-wip` and `moq-lite-08-wip` should be authored Rattle-first directly in `moq-dev/moq` once [`m9/graduate`](/quest/m9/graduate/README.md) lands.

Non-goals: shipping production `kixel-00-wip` or `moq-lite-08-wip` crates inside `rattle2`, implementing full gossip routing or unicast forwarding, or editing `moq-dev/moq`.

## Plan

Decided 2026-12-24 (`/quest-plan`):
- ✅ Run this spike in `rattle2` first and hold full `kixel-00-wip` / `moq-lite-08-wip` epics until observed numbers confirm Rattle-first workflow and `snek js` bundle size; if `go`, build production crates directly in `moq-dev/moq` via [`m9/graduate`](/quest/m9/graduate/README.md) rather than as shadow ports here (rejected: planning full epics upfront before spike data; building production Wave 2 shadow ports in `rattle2`).

**Prototype scope (`rattle/kixel_link_spike`, ~600–900 LOC `.rt`):**

- No `#![targets(..)]`, so proof goals hold for both 32- and 64-bit `usize` (while `core`/`alloc` verdicts remain 64-bit x86-64 Linux). Use `#![total]` and `#![never_panics]`.
- Follow the `kixel-00-wip` wire seam from `moq`'s `quest/0.23/kixel-net/wire.md`:
  - Unified `SETUP` encode/decode (`Node ID`, `Cost`, `Priority`, `Token`, service capability flags) and stream-type / datagram-context namespace demux (`0x00..0x0F` Kixel link control, `0x10..0x1F` unicast `stream`/`datagram`, `0x20..0x2F` MoQ data plane).
  - Split `AUTH` prefix grant scopes separating multicast (`publish`/`subscribe`) from unicast (`dial`/`accept`), including re-grant and revocation transitions.
  - Bounded 0-RTT optimistic first-flight stream buffer holding early peer opens until `SETUP` arrives, flushing permitted streams or shedding rejected ones.

**Prove (Rattle MIR only, 64-bit `core`/`alloc`):**

1. **Hostile wire safety & round-trip:** `#![total]` and `#![never_panics]` on arbitrary peer bytes, plus `decode(encode(frame)) == Ok(frame)` for `SETUP`, `AUTH`, and stream/datagram headers.
2. **Cross-service scope confinement:** a session holding only multicast grants (`publish`/`subscribe`) can never produce a unicast `Dial` or `Accept` permit—including through 0-RTT optimistic streams or across `AUTH` renewal/revocation.
3. **Bounded 0-RTT memory:** buffered 0-RTT bytes and stream count stay within caller-configured `max_early_bytes` and `max_early_streams` under arbitrary hostile opens, and return to `0` upon `SETUP` acceptance or rejection.

**Test and measure (tested only: `mir2rs`, `snek js`, `snek ffi`, and target runtimes):**

- Record call transcripts (`calls.txt`) and verify identical results across Rattle's interpreter, `snek rs` (`mir2rs` in debug, release, ASan, `wasm32`, `armv7`), `snek js` (Node, Bun, headless Chromium), and `snek ffi` (C and Python smoke calls).
- Measure and document in `README.md` (separating proven MIR claims from tested backends):
  1. **Edit-to-proof turnaround:** incremental `just prove` (`snek prove`) wall time for adding or modifying a `SETUP` / `AUTH` wire field, testing whether Rattle-first iteration is viable during active draft design; report `snek check` separately as trial turnaround (not proof time).
  2. **TypeScript bundle size:** full and tree-shaken gzipped output of `snek js` for `kixel_link_spike` beside `moq/js/net`'s equivalent framing/session footprint (for `@kixel/net`).
  3. **Direct Rust consumption ergonomics:** wrap the generated `mir2rs` API in a small throwaway Rust driver matching `rs/kixel-net`'s link-driver call shape, noting any friction in types, slices, or `snek` workflow.
- End with a clear go/no-go recommendation. If `go`, file a follow-up issue in `moq-dev/moq` (citing the observed measurements and [`m9/graduate`](/quest/m9/graduate/README.md)) to author `kixel-00-wip` and `moq-lite-08-wip` Rattle-first when `0.23` opens `phase = "breaking"`.

## Required

- [Compile MoQ's proven cores to TypeScript](/quest/m14/mir2js-collections-and-moq.md) - needed so `snek js` compiles collections (`BTreeMap`/`Vec`/`String`) and yields realistic TypeScript bundle numbers

## Related

- [Graduate proven crates into owning repositories](/quest/m9/graduate/README.md) - provides the standalone multi-repo toolchain if this spike recommends authoring `kixel-00-wip` directly in `moq-dev/moq`
- [snek ffi: eight native languages without rust2](/quest/m13/README.md) - native binding pipeline exercised by the C and Python smoke check

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
