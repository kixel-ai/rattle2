# Porting sans-IO `kuic` to native Rattle

What stops [Rattle](https://github.com/anthropics/rattle) from accepting `kuic`, `moq`'s QUIC stack, how much there is to prove, where Rust has to stay, and which parts to prove first. It follows [PORTING.md](PORTING.md), which does the same for `moq-net` and `kixel-net`.

**This records compiler and prover measurements.** The first six targets [below](#6-what-to-prove-first) and the queue of connection IDs are since ported and proven, in [`rattle/kuic_varint`](kuic_varint), [`rattle/kuic_base`](kuic_base), [the crates of the wire](../README.md#quic-wire), [`rattle/kuic_buffer`](kuic_buffer), [those of IDs, tokens and settings](../README.md#quic-ids-and-settings) and [those of recovery](../README.md#quic-recovery). `connection/mux` with the `streams` that it drives is ported too, [as QMux](../README.md#qmux), and so are the `streams` and `datagram` [of QUIC](../README.md#quic-streams), and [a connection](../README.md#quic-connection), on one path or several, which [Rust can call](../README.md#a-connection-for-rust).

## Summary

- All of `kuic` but its two crypto provider files compiles, as Rust after fixing 5 constructs and as native Rattle after about 110 small edits.
- With no proofs written, Rattle's automatic tactic leaves **481 functions open, with 1,205 goals**, and Rattle can't yet state 8 more. 104 seconds is enough to check the whole crate.
- `kuic` has about 3,120 generated functions, and Rattle's reference says that a crate of 3,000 takes over half of AnTT's step limit, so it has to be split. We propose six crates of 198 to 804, once the imports that tie them together are cut.
- The existing crypto traits are the right boundary: `rustls` and `rind` stay in Rust.
- We read the panics on the paths that take a peer's bytes and found none that a peer can reach. That is a reading, not a proof.
- Start with varints, range sets and packet and frame parsing, then `assembler` and `send_buffer`.

## Scope and trust

- **Target:** [`moq-dev/moq@f202ec52`](https://github.com/moq-dev/moq/tree/f202ec52f4ed79b1f88422e94bfc18b2d07e5789/rs/kuic), `kuic` 0.1.3 with default features and no tests: 70 files, 25,037 lines of code and 1,761 functions.
- **Tools:** Rattle `3237c149`, run only in [`sandbox.sh`](sandbox.sh) with `--offline`, and this repository's [`migrate`](../README.md#proving-a-crate).
- **Compiled:** every file, with `crypto/rustls.rs` and `crypto/provider.rs` replaced by stubs. The 13 `thiserror` types were written out by hand, and 16 dependencies were stand-ins with the right signatures. `rustc` accepts the same tree, so an error below is Rattle's and not the harness's. A type error planted in a stand-in is refused.
- **Measured:** the `theorem` step reported what is open. It wrote no theorem, so nothing about `kuic` is proven.
- **What would stay tested after a port:** Rattle's proof covers its MIR. `mir2rs`, the Rust wrapper, the stand-ins' contracts, `rustls`, `rind` and `rustc` are tested at most.

## 1. What stops Rattle

### As Rust (`.rs`)

After the `thiserror` types and dependencies above, 8 errors at 5 constructs were left:

| Construct | Where | Rattle's error | Fix |
|---|---|---|---|
| Generic associated type with an inferred argument | `connection/mod.rs:350, 356` | `these generic arguments don't fit` | `<R::Paths<_>>::new(` |
| Two-phase borrow through a `Box<dyn>` | `connection/mod.rs:4922` | `this is borrowed while it is mutably borrowed` | Bind the argument first |
| `&mut dyn Buf` as a type parameter | `packet.rs:817` | `a type parameter can't be str, a slice or a dyn, even with ?Sized` | Copy the bytes, then `ConnectionId::new` |
| `btree_map::Range::default()` | `range_set/btree_range_set.rs:152` | `this type or trait has no member default` | An `Option`, flattened |
| Disjoint fields borrowed through a `Box` | `connection/streams/admission.rs:297, 347, 373` | `this is mutably borrowed while it is already borrowed` | `let line = &mut **line;` first |

### As native Rattle (`.rt`)

`migrate strip` changed 71 places and `migrate drops` 209. The rest is by hand, except about 28 bounds that `migrate bounds` added over 3 rounds:

| Edit | Count |
|---|---:|
| `+ Drop` on a returned `impl Iterator` | 27 |
| `+ Drop` on a trait object, or as its supertrait | 21 |
| `+ Drop` on a trait's or associated type's parameter | 9 |
| `+ Drop` on an `impl FnMut`, `AsRef`, `RangeBounds` or `IntoIterator` argument | 14 |
| `?Sized` removed from an `impl Trait` argument | 5 |
| `lock().unwrap()` to `lock()`, as Rattle's `Mutex` can't be poisoned | 4 |
| `Deref<Target = [u8]>` to `DerefSlice` (`ConnectionId`, `ResetToken`) | 2 |
| `PartialEq<u64>` for `TransportParameterId` to a method | 1 |

A map's key also has to be a native type with a lawful `Eq` and `Hash`, so a stand-in can't be a `.rs` crate if its types are keys. Contracts refuse calls into a `.rs` root too, as those may do any IO.

### In the contracts and the prover

| Problem | Where | Way around it |
|---|---|---|
| A handwritten `Eq` or `Ord` owes a proof of its laws (10 in all) | `transport_error::Error`, `token::ResetToken`, `assembler::Buffer` | Derive it, or compare with a plain method. `Buffer`'s order only serves one `take_while`. Keep `ResetToken`'s comparison constant-time behind the crypto boundary. |
| Rattle fails with `internal error: an impl doesn't have its trait's members` | `Queue<K, D>` in `connection/streams/schedule.rs` | Give the map a named key type. A generic type that derives `Drop` and holds a `BTreeMap` with a tuple key triggers it. |
| No proof for a generic associated type in another's bound (99 errors) | `Route::Paths<T>` | Two plain associated types, one for path states and one for connection IDs, with `Path` generic over its state only |
| No proof for a trait constant whose type is an associated type | `Route::ZERO` | A function |
| Raw pointers owe a proof by hand | `replace_inner` in `connection/forward.rs:28`, 2 places | `Option::take`, or `std::slot::Slot` |
| 6 more statements that Rattle can't generate yet: 4 want `'static` bounds or `Unconditional` | `packet.rs` (`cid_parser`), `connection/packet_builder.rs` (2), `connection/streams/state.rs:57`, `coding.rs`, a static in `connection/spaces.rs` | Name the type or add the bound, crate by crate |

So `Route`, which lets one connection type serve one path or many, is the costliest thing to carry over. The port needs no such trait: [`Route`](kuic_route/src/route.rt) is a plain struct of one path with its IDs. [`Core`](kuic_core/src/core.rt) has the one in use inline, and the others in a `Vec`, which is empty for one path. What only several paths do is in [`kuic_multipath`](kuic_multipath).

### `just migrate` on the untouched crate

In the trial it exited in about 4 seconds at a `#[path]` module, which only a test uses. Without that file it stopped after 21 seconds at `cfg(not(test))` and `cfg_attr(test, …)`, which `strip` left behind. It also couldn't strip `?Sized` from an `impl Trait` argument, bound one, or take a crate's dependencies.

It does all of these since. `strip` now takes the untouched crate and leaves the 70 files above, with no condition, `?Sized` or test. We haven't run Rattle on them again.

## 2. The crypto boundary

`crypto.rs` already hides the provider behind traits (`Session`, `ClientConfig`, `ServerConfig`, `PacketKey`, `HeaderKey`, `HmacKey`, `HandshakeTokenKey` and `AeadKey`), so the boundary exists. Port the traits, and keep `crypto/rustls.rs` and `crypto/provider.rs` in Rust.

What still crosses it, and has to move:

| Leak | Where | Move |
|---|---|---|
| `rustls` types | `config/{client,server,endpoint}`, `ConnectError::Tls` in `endpoint.rs`, `CertificateDer` in `connection/{mod,forward}.rs` | To the Rust wrapper. The core holds a session and an opaque error. |
| `rind::constant_time::verify` | `connection/packet_crypto.rs:40`, `token.rs:379` | A `verify` on a crypto trait. Rattle proves nothing about timing. |
| Randomness | `entropy.rs`, `cid_generator.rs`, `token.rs`, `transport_parameters.rs` | A seed handed in by Rust, expanded by the proved [`rand_pcg`](rand_pcg) where it needn't be secret. Tokens, reset keys and connection IDs need the provider's secure bytes. |
| Wall clock | `token.rs`, `endpoint.rs:1105`, `connection/mod.rs:5692` | An argument, as `Instant` already is |

A proof then takes the traits' contracts as given. State only what the core uses: `decrypt` fails or returns the payload in place, shorter by the tag; `encrypt` writes only its buffer, and asks for a nonce that its key never had ([`SealingKey`](/README.md#the-key-that-seals) keeps that); `tag_len` and `sample_size` are constant and bounded; none panic. The Rust side has to be tested against those, bad lengths included. Secrecy and authenticity stay assumptions.

### Other dependencies

| Crate | Plan |
|---|---|
| `bytes` | Borrowed `&[u8]` for parsing, as in [PORTING.md](PORTING.md#2-settling-the-bytesbytes-boundary). `assembler` and `send_buffer` hold received and unsent buffers, so give them the slab from [`rattle/slab_store`](/rattle/slab_store) and convert to `Bytes` in Rust. |
| `kongest` | Done: [`rattle/kongest`](kongest) |
| `kio` | Done: [`rattle/kio`](kio)'s clock, and [`wait`](wait) in place of `Waiter` |
| `slab`, `lru-slab`, `tinyvec` | Small native crates over `std::slot::Slots` |
| `rustc-hash` | Native, for the maps in the next section only |
| `siphasher` | Done: [`siphash.rt`](kuic_tokens/src/siphash.rt), tested against the crate. It signs connection IDs in `cid_generator.rs`. |
| `fastbloom` | Rust, behind the `TokenLog` trait that already hides it |
| `qlog`, `tracing` | Rust, and macros that do nothing |
| `thiserror` | [`rattle/thiserror`](thiserror/src/lib.rt), by the same attributes |

### Hash maps

`kuic` already picks its hashers by who chooses the key, and a port must not lose that: Rattle's `HashMap::new()` has a fixed seed.

- **Seed:** the maps that use the standard `HashMap`, since most of their keys come from peers. In `endpoint.rs` these are `connection_ids_initial`, `incoming_connection_remotes`, `incoming_attempt_remotes`, `outgoing_connection_remotes` and both levels of `ResetTokenTable`. `token_memory_cache.rs`'s `lookup` uses it too, keyed by the server's name. Done: they are [`Routes`](kuic_tables/src/routes.rt), one table whose names start with their kind, and [`TokenCache`](kuic_tables/src/tokens.rt). So are the demux's pins and its queue's sources. All are [`Names`](moq_dial/src/names.rt), which hashes a SipHash-2-4 tag of the name and compares the name, as `SeededState::tag` does, but with a hash that is proven here and a key that the caller draws.
- **Can stay unseeded:** the `FxHashMap`s. Their keys are connection IDs that we issue, our own handles, or stream IDs, which the stream limits bound. Make "the key is below the limit" an invariant, so this doesn't rest on a comment.

## 3. How much there is to prove

Two counts, both under `#![never_panics]`:

- **Static:** functions with an operator, index, `as` cast or panic that would owe a goal. 618 of 1,761 (35%): 314 have arithmetic, 233 an index, 178 a cast and 261 a panic, with overlap. This one includes the real crypto files.
- **Measured:** what `theorem` leaves open with `auto` as the default tactic and no contracts, invariants or proofs. 481 functions (24 of them derived impls) and 1,205 goals. Another 8 errors are the statements that Rattle can't generate, from section 1.

The measured count comes from one trial per module, as Rattle prints only the first 100 errors. Together they give 489 errors, exactly what one run over the whole crate reports.

Of the 1,180 goals that we could sort by name, 45% are arithmetic overflow, 23% ask that a call is allowed (mostly a library function's or closure's precondition), 16% are explicit panics, 6% are indices and 6% are `as` casts.

**Read 481 as a floor:**

- The stand-ins promise that they never panic and ask nothing, so a call like `Bytes::split_to` owes no goal here and will later.
- Each function was checked as if those it calls were fine. Fixing one with a `requires` moves the goal to its callers.
- `auto` proves only that nothing panics or overflows. What the code should do is extra.

### By proposed crate

| Crate | Code lines | Functions | Generated | Static | Open | Goals |
|---|---:|---:|---:|---:|---:|---:|
| `kuic-wire` | 4,322 | 332 | 677 | 103 | 70 | 220 |
| `kuic-buffer` | 1,258 | 120 | 198 | 69 | 60 | 146 |
| `kuic-recovery` | 3,189 | 275 | 517 | 78 | 57 | 135 |
| `kuic-streams` | 4,408 | 352 | 597 | 151 | 120 | 230 |
| `kuic-connection` | 8,604 | 483 | 804 | 150 | 102 | 319 |
| `kuic-endpoint` | 2,448 | 133 | 235 | 55 | 54 | 135 |
| Rust (crypto, entropy, qlog) | 808 | 66 | 91 | 12 | 18 | 20 |
| **Total** | **25,037** | **1,761** | **3,119** | **618** | **481** | **1,205** |

"Generated" counts closures and derived impls too. The Rust row's open count is of our stubs, not of the real files.

### The largest modules

| Module | Functions | Static | Open | Goals |
|---|---:|---:|---:|---:|
| `connection` | 180 | 96 | 62 | 241 |
| `endpoint` | 76 | 36 | 32 | 92 |
| `connection/streams/state` | 94 | 43 | 27 | 65 |
| `connection/streams/schedule` | 49 | 36 | 25 | 46 |
| `frame` | 84 | 33 | 22 | 72 |
| `connection/streams/admission` | 29 | 20 | 21 | 44 |
| `connection/assembler` | 37 | 22 | 20 | 62 |
| `connection/paths` | 87 | 18 | 19 | 35 |
| `connection/streams/lease` | 45 | 21 | 19 | 36 |
| `connection/spaces` | 77 | 21 | 16 | 29 |
| `connection/multipath` | 92 | 30 | 16 | 27 |
| `connection/mux` | 59 | 11 | 11 | 23 |
| `packet` | 42 | 12 | 10 | 43 |
| `connection/slots` | 13 | 9 | 10 | 19 |
| `connection/send_buffer` | 16 | 8 | 9 | 26 |
| `connection/streams/send` | 58 | 9 | 9 | 15 |
| `transport_parameters` | 17 | 10 | 8 | 25 |
| `cid_queue` | 10 | 9 | 7 | 23 |
| `range_set` (both) | 24 | 7 | 6 | 18 |
| `token` | 19 | 4 | 4 | 23 |
| `varint` | 18 | 5 | 2 | 2 |

A few functions hold much of it: `Conn::transmit_on` has 52 goals, `Endpoint::handle_first_packet` 30 and `Conn::populate_packet` 25. Split those before proving them.

### Check on a slice

As a second check, `varint`, `coding`, `range_set`, `assembler` and `send_buffer` went through `contracts` and `theorem` as a crate of their own, with separately written stand-ins. It left 37 functions open, where the whole crate leaves 38 in the same modules. The static count for it is 49.

## 4. Panics

There are 215 explicit `unwrap`, `expect`, `panic!`, `assert!` and `unreachable!` sites outside tests. We read those that a peer's bytes reach first:

| Path | Why its panics hold |
|---|---|
| `varint` decode | The length is checked before each read, and the tag has 2 bits |
| `packet` header and number | The sample length is checked before the header is decrypted. `PacketNumber`'s length comes from 2 bits. |
| `frame` ACK ranges and receive timestamps | The iterators unwrap what `scan_ack_blocks` and `scan_receive_timestamps` already parsed, with checked subtraction |
| `cid_queue::insert` | `frame` refuses a `retire_prior_to` above the sequence, so the new ID is always found |
| `token` decode | Sizes are split with checks, and the payload is authenticated before parsing |
| `endpoint` first packet, `connection` Retry | The header's kind is checked on dispatch, a Retry is refused unless it is longer than its 16-byte tag, and only the first is accepted |

**We found no panic that a peer can trigger**, so there is nothing to report under `moq`'s security policy. The other sites state invariants inside `streams`, `connection` and `endpoint`, such as "a scheduled stream is open". We listed those but didn't trace each one.

What the reading shows is that the safety of a parser often rests on a check in another function. That is what to put in a contract:

- `scan_*` should return a type that says it was scanned, so that `AckIter` and `ReceiveTimestamps` owe nothing.
- `VarInt`'s bound of 2^62 should be its type invariant. That removes 3 `unsafe` blocks that skip the check in `send_buffer.rs` and `connection/mod.rs`, one in `stream.rs`, and most `VarInt::from_u64(..).unwrap()`s. The fifth and last `unsafe` is `replace_inner`.
- `NewConnectionId` should carry `retire_prior_to ≤ sequence`. In [`kuic_frame`](kuic_frame/src/control.rt) it does.

## 5. The split

Rattle's reference says that a crate of 3,000 generated functions takes over half of AnTT's step limit, which can't be raised. `kuic` has 3,119, before any proof is written. The whole-crate trial finished, but it wrote no theorem and AnTT hit one of its limits on the way, so it isn't evidence that one crate would work.

| Step | Crate | Modules | Needs |
|---|---|---|---|
| 1 | `kuic-wire` | `varint`, `coding`, `range_set`, `stream`, `path`, `limits`, `shared`, `transport_error`, `frame`, `packet`, `transport_parameters`, `token`, `cid_generator`, the `crypto` traits | Clock |
| 2 | `kuic-buffer` | `assembler`, `send_buffer`, `slots`, `sent_packets`, `receive_timestamps`, `rate`, `cid_queue`, `cid_state` | 1, the slab |
| 3 | `kuic-recovery` | `spaces`, `paths`, `mtud`, `bandwidth_probe`, `ack_frequency`, `keep_alive`, `packet_crypto`, `timer`, `state`, `stats` | 2, `kongest` |
| 4 | `kuic-streams` | `streams/*`, `datagram`, `waits` | 2, `wait` |
| 5 | `kuic-connection` | `connection`, `multipath`, `mux`, `packet_builder`, `forward`, `route` | 3, 4 |
| 6 | `kuic-endpoint` | `endpoint`, `config`, the token caches | 5 |
| | Rust | `crypto/{rustls,provider}`, `entropy`, `qlog`, the public API | 6 |

All of these are over the 1,000 lines that [GUIDE.md](GUIDE.md) suggests for quick proofs, and all but `kuic-buffer` by far, so split them again as each is ported. `varint`, `coding` and `range_set` alone make a good first crate. `schedule`, `admission` and `lease` can leave `streams`, and `mux` and `multipath` can each leave `connection`. We haven't tried any of these splits.

Imports to cut first, best done in the Rust upstream:

- `spaces` uses `StreamsState`, and `streams` uses `Retransmits` from `spaces`. Move the retransmit queues down to `kuic-buffer`.
- `sent_packets` uses `SentPacket` from `spaces`. Move that type down too, or make the container generic, as `slots` is.
- `bandwidth_probe`, `paths`, `packet_crypto` and `spaces` use `Conn`, `Route` or `StreamsState`. Pass what they need as arguments.
- The `mtud` and `ack_frequency` settings live in `config`. In the port, the plain settings are in [`kuic_settings`](kuic_settings), below all that uses them.

In the port, the first three are cut too: [`kuic_resend`](kuic_resend) has the queues, [`kuic_sent`](kuic_sent) has `SentPacket`, and [`kuic_probe`](kuic_probe), [`kuic_spaces`](kuic_spaces) and [`kuic_paths`](kuic_paths) take the streams as a trait and the rest as arguments. Step 3 became seven crates, and step 4 four, beside the three that it shares with QMux: [`kuic_receive`](kuic_receive), [`kuic_send`](kuic_send), [`kuic_stream_state`](kuic_stream_state) and [`kuic_streams`](kuic_streams). Step 5 begins with [`kuic_keys`](kuic_keys), every key of a connection, [`kuic_loss`](kuic_loss), what `connection` has of recovery: what an ACK does, finding losses, and the timer, [`kuic_frames_out`](kuic_frames_out) and [`kuic_packets_out`](kuic_packets_out), what it sends, [`kuic_packets_in`](kuic_packets_in), how it reads what comes, and [a connection](../README.md#quic-connection) in six crates: [`kuic_life`](kuic_life), [`kuic_handshake`](kuic_handshake), [`kuic_route`](kuic_route), [`kuic_core`](kuic_core), [`kuic_multipath`](kuic_multipath) and [`kuic_conn`](kuic_conn). [`kuic_connection`](kuic_connection) is that for Rust, with [`kuic_crypto`](kuic_crypto) and [`kuic_provider`](kuic_provider) for its TLS. Step 6 is [`kuic_tables`](kuic_tables), [`kuic_demux`](kuic_demux), which has `kuic-sock`'s part of it, and [`kuic_endpoint`](../README.md#an-endpoint-for-rust). So all of `kuic` that does no IO is ported, but for `qlog`, the crypto providers, and [several paths in the endpoint](../quest/m10/kuic-endpoint-multipath.md).

## 6. What to prove first

In order. Each takes a peer's bytes or numbers, and is small enough to prove on its own.

| Target | Open / goals | Prove | Rattle's primitive |
|---|---:|---|---|
| **1. `varint`, `coding`** ([done](kuic_varint)) | 3 / 3 | Never panics; decoding what was encoded gives it back; at most 8 bytes are read | `VarInt` with an invariant. `from_be_bytes` in place of casts. |
| **2. `range_set`** ([done](kuic_base)) | 6 / 18 | Ranges stay sorted, disjoint and apart; `insert` and `remove` are union and difference; the array and tree versions agree | [`rattle/rangemap`](/rattle/rangemap)'s invariants, which are the same ones. The tree version should be that crate. The array one is an inline array that spills to a `Vec`, as its ranges are plain numbers. |
| **3. `frame`, `packet`, `transport_parameters`** ([done](../README.md#quic-wire)) | 40 / 140 | Never panics on any bytes, always ends, reads only its input; what `scan_*` accepts, the iterators can walk | Borrowed slices, with `#[total]` on each decoder. `chunks` for "the rest of the input". `zlib`'s pattern of checking the slack once suits writing a packet, not parsing. |
| **4. `assembler`** ([done](kuic_buffer)) | 20 / 62 | Bytes come out in order, once, and are those that arrived; memory stays within the granted window; both stores behave alike | `Slots` for the dense store's bytes, which then needn't be zeroed. Its bitmap stays, as code has to ask what has arrived, and is proved to match the full slots. `chunks` for merging runs, `zlib`'s slack loop for copying them. |
| **5. `send_buffer`** ([done](kuic_buffer)) | 9 / 26 | Sent, unsent and acknowledged ranges partition the stream; `get` returns only what is retained; an acknowledgement frees only what it covers | `rangemap` for `acks` and `retransmits`, the slab for segments |
| **6. `spaces`, `slots`, `sent_packets`** ([done](../README.md#quic-recovery)) | 28 / 50 | A packet number is accepted at most once; numbers sent only grow; the bytes in flight are the sum of what is outstanding | `Slots` for each 64-entry chunk, with its mask proved to match. `Dedup` is pure bit arithmetic, so prove its window against a set of numbers. |
| **7. `cid_queue`** ([done](kuic_cids)), **`endpoint` maps** ([done](../README.md#an-endpoint-for-rust)) | 39 / 115 | The queue always has an active ID; an ID routes to one connection | An array of `Slot`s for the queue, [`Names`](moq_dial/src/names.rt) for peers' keys |

`assembler` is the best single target: a peer picks the order, overlap and size of what goes in, its goals are the most of any small module, and it had no Kani proof or `klaw` model. The first two come before it because every other crate needs them.

These would replace Kani harnesses that `kuic` has for `varint`, `range_set`, `packet`, `frame`, `token`, `transport_parameters`, `send_buffer::fit`, `paths`, `spaces` and `keep_alive`, most of which bound their inputs. The `klaw` models of `cid_queue`, `cid_state`, `send_buffer`, `paths` and `streams` give ready statements of what to prove.
