# Concurrency engine (killing Arc<Mutex<T>>), kuic, moq-auth, moq-archive, and untrusted parsers

## Goal

Replace `moq`'s lock-heavy shared state with empirically benchmarked Rattle concurrency architectures (single-owner `&mut self` Track Engine with linear `Owed<T>`, per-worker engines vs a proven lock-free fanout ring, and leveled locks for `moq-hls`) while porting and proving `kuic`'s bottom-up core, `moq-auth`'s seven authorization theorems, `moq-archive`'s security core, `kixel_relay` follow-ups, and untrusted media/transport parsers in parallel.

## Plan

- **Concurrency track:** Spike and benchmark all three concurrency designs empirically against `moq-net` and `moq-hls` (single-owner Track Engine with linear `Owed<T>` replacing Stage 5's lock-heavy design, per-worker engines joined by queues, a [proven lock-free fanout ring](/README.md#fanout) with eviction/max-age/route switches, and `Mutex<T, Leveled>` on `moq-hls`'s re-entrant drop-lock hazard, which [refuses it](/README.md#locks)).
- **QUIC & mux track:** Port `kuic` bottom-up (`varint` + `range_set` → `frame` + `packet` + `transport_parameters`, `assembler` + `send_buffer` on `rattle/slab`, and `kuic::connection::mux`/`qmux` as [a single verified core](/README.md#qmux) (done) to [replace `js/qmux`](/quest/m14/mir2js-collections-and-moq.md)).
- **Auth, archive, routing & parsers track:** Prove `moq-auth`'s [prefix sets and all seven authorization theorems](/README.md#authorization) (done), `moq-archive`'s [security core](/README.md#archive-core) (done, with [the rest](https://github.com/kixel-ai/rattle2/issues/75) to follow), `kixel_relay` session leave and Agda route-convergence alignment, and the untrusted bitstream/container parsers of [`kodecs-h265` and `kodecs-rtmp`](/README.md#kodecs-parsers) (done) and [`moq-mux`](/README.md#media-parsers) (done, with [AV1 sequence headers](https://github.com/kixel-ai/rattle2/issues/76) to follow).
