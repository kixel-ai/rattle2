# [M] Split shipping [js] exports from test harnesses and add per-message moq_wire exports

## Goal

Stop shipping parity/test harness functions (`*_cases`, `*_trace`, etc.) in `snek js` packages (removing 57% of `moq_wire`'s MIR, 31% of `moq_track`'s, and 18% of `moq_route`'s before bundling while keeping full harness replay coverage in test builds), add tree-shakeable per-message `moq_wire` exports alongside the umbrella `read`/`write` functions, and add zero-copy header/span decoders for hot media payloads such as `Datagram`.

Non-goals: removing or breaking existing umbrella `moq_wire::messages::{read, write}` / `drafts::{read_draft, write_draft}` signatures, or altering `moq_wire::messages::Datagram`'s existing struct shape across native bindings.

## Plan

Decided 2026-12-25:
- ✅ Once the web-backend pick keeps `mir2js`, split shipping vs test-harness exports in `snek.toml` AND add additive per-message `moq_wire` exports right away rather than waiting for post-optimization measurement of umbrella `read` (rejected: keeping `[js]` inheriting all `[rs]` exports and relying solely on bundler tree-shaking; deferring per-message exports until after measuring umbrella `read`).
- ✅ Keep existing `moq_wire::messages::*` struct shapes for per-message exports, plus add zero-copy header/span decoders (`offset`, `len` into `&[u8]`) for hot media payloads like `Datagram` (rejected: keeping `payload.to_vec()` copies only; changing `moq_wire::messages::Datagram` to byte spans across all bindings).

- **Separate shipping vs test exports in `snek.toml` ([`mir2js/src/config.rs`](/mir2js/src/config.rs), `snek`, and [`rattle/snek_tables`](/rattle/snek_tables) / [`rattle/snek_file`](/rattle/snek_file)):**
  - Today `[js]` inherits every `[rs]` export unless listed in `refused`, pulling 31 parity/test harness exports into `moq_wire` (4.99 MB MIR vs 2.12 MB for its 13 API exports), 18 into `moq_track`, and 10 into `moq_route`.
  - Add an explicit shipping/test split in `snek.toml` (e.g., `test_exports` or excluding `[rs]` `interpreted` / harness entries from shipped `[js]` packages while emitting a separate test bundle for `mir2js`'s interpreter-replay suite). Update the Rattle manifest parser (`rattle/snek_tables`, `rattle/snek_file`) and re-prove it if new TOML keys are added so Rust and Rattle `snek` stay in lockstep.
  - Update `rattle/{moq_wire,moq_route,moq_track,qmux,moq_auth,moq_mux_core,slab}/snek.toml` so shipped `[js]` bundles contain only real library APIs and tests still replay every harness.
- **Per-message exports and zero-copy media payload spans in [`rattle/moq_wire`](/rattle/moq_wire):**
  - Export additive per-message functions in `moq_wire::messages` (`read_group`, `write_group`, `read_datagram`, `write_datagram`, `read_subscribe`, `write_subscribe`, `read_announce`, `write_announce`, `read_setup`, `write_setup`, etc.) and `moq_wire::drafts` so a bundler drops unused message variants, relay-only routing messages (`Offer`, `Claim`, `Floor`), and unused protocol drafts without duplicating wire logic (umbrella `read`/`write` delegate to the same helpers).
  - Add zero-copy header/span decoders for hot media payloads (e.g., `read_datagram_span` returning `subscribe`, `sequence`, `timestamp`, `payload_offset`, `payload_len`, `consumed` into the caller's `&[u8]` without `payload.to_vec()`, following `kuic_packet::read_layout`'s pattern) alongside the existing `Datagram` struct.
  - Prove `rattle/moq_wire`, record calls for every new export in `mir/calls.txt`, regenerate `mir/` (`just mir moq_wire`), and upload MIR (`just upload moq_wire`).
- **Proven vs tested & checks:**
  - **Proven** by Rattle: all new `moq_wire` per-message and zero-copy span functions (no panic, no OOB, termination, span bounds `payload_offset + payload_len <= bytes.len()`). **Tested only:** `mir2js` translation, manifest filtering, and bundler tree-shaking.
  - Verify umbrella `read`/`write` and every per-message export agree with Rattle's interpreter across Node, Bun, and headless Chromium, and verify `read_datagram_span` slices match `read_datagram`'s copied payload byte-for-byte.
  - Plant a bug in manifest test-export filtering (shipping a test harness or dropping a required API export) and in span bounds (`payload_offset` off by 1) and verify tests catch both.
  - Measure and report in [`README.md`](/README.md): whole shipped package vs `messages::read` alone vs player-message subset (`Setup`, `Announce`, `Subscribe`, `SubscribeUpdate`, `SubscribeResponse`, `Group`, `Datagram`, `Goaway`) vs single-function (`read_group`) minified+gzipped sizes beside `moq/js`.

## Closes

- [moq_wire: one read and write for all messages can't be tree-shaken](https://github.com/kixel-ai/rattle2/issues/173)

## Related

- [Compile MoQ's proven cores to TypeScript](/quest/m14/mir2js-collections-and-moq.md) - combines these splits with the remaining MoQ cores in the final report
- [Active-variant enums, GC drop elimination, and JS-specific lowering in mir2js](/quest/m14/mir2js/enums-and-gc-drops.md) - removes the 383-slot umbrella `Message` overhead too

## Hosts

- linux - editing and proving `rattle/moq_wire` (and `rattle/snek_tables`/`snek_file` if schema changes) requires x86-64 Linux
- x86_64
