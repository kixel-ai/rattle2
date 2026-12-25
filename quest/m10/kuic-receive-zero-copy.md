# [S] Drain kuic_receive after a gap with one copy

## Goal

Bytes that waited behind a gap in `rattle/kuic_receive` move into the stream with one copy and no temporary per-page allocation, with `fill`'s contract and the 1 KiB page design unchanged.

Non-goals: changing `kuic_buffer`'s 1 KiB page layout, changing `fill`'s proven contract, or changing `kuic_buffer/src/lib.rs`'s public Rust API.

## Plan

- Triage: Plan — exposing kuic_buffer::Assembler's existing private proven next and advance (whose specs are already public) lets kuic_receive::arriving::fill avoid a per-1 KiB-page allocation and extra copy without changing the page design or fill's contract; measure fill's share of the benchmark before churning proofs (alternatives: read_into Vec spare room, which requires initialized clearing; fold into the unrelated [L] quest/m10/kuic-connection.md; close as unshipped tuning).
- **Measure first:** profile `fill`'s actual share of `just rs-bench kuic_streams` (`packets[1 stream, 1000 in flight, 1 in 10 lost/4096/port]`) before editing proofs across dependents. The 4.2 M `memset` reported in the issue is likely not `fill`'s, since `Assembler::read` allocates via `Vec::with_capacity` and `extend_from_slice`. PR #208's advisor already accepted the 15% regression as a trade-off for 1 KiB pages, so this is low-priority tuning rather than a bug; if `fill`'s allocation and double-copy share is negligible in the profile, stop and drop this quest instead of churning proofs.
- **Expose `next` and `advance` in [`kuic_buffer`](/rattle/kuic_buffer/src/assembler.rt):** make `Assembler::next` (borrows a contiguous slice from the front piece or current 1 KiB page) and `Assembler::advance` (drops the consumed prefix) `pub` in Rattle. Their specs (`InOne` and `Next` in [`State.antt`](/rattle/kuic_buffer/specs/State.antt)) are already `pub`. Keep [`kuic_buffer/src/lib.rs`](/kuic_buffer/src/lib.rs)'s public Rust API unchanged.
- **Remove the extra copy in [`fill`](/rattle/kuic_receive/src/arriving.rt):** replace `while let Some(next) = later.bytes.read(u32::MAX as usize)` with `later.bytes.next(u32::MAX as usize)`, copy directly into `reading.push(bytes)` ([`Receiving::push`](/rattle/qmux_half/src/receiving.rt)), capture `bytes.len()`, and call `later.bytes.advance(count)`.
- **Check other `Assembler::read` loops:** inspect [`kuic_handshake`'s crypto receive loop](/rattle/kuic_handshake/src/crypto.rt) for the same pattern; adopt `next` + `advance` there only if it stays simple (crypto handshake frames are off the data hot path).
- **Update proofs and MIR:** adapt `arriving-fill-fill-preserved` in [`Arriving.antt`](/rattle/kuic_receive/proofs/Arriving.antt) from `Reads` to `Next` + `advance` while keeping `fill`'s contract unchanged. Re-prove and refresh/upload MIR for `kuic_buffer`, `kuic_receive`, and any other direct dependents of `kuic_buffer` (`kuic_spaces`, `kuic_send`, `qmux_half`, `kuic_handshake`) affected by the interface change.
- **Verify:** re-run `just rs-bench kuic_streams` (`packets[1 stream, 1000 in flight, 1 in 10 lost/4096/port]`) to confirm the before/after delta, run `kuic_buffer` and `kuic_receive` parity/translation tests (debug, release, ASan, Miri), and pass `just ci`.

## Closes

- [kuic_receive allocates and copies twice for each page that waited behind a gap](https://github.com/kixel-ai/rattle2/issues/222)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
