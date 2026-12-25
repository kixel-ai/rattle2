# Porting sans-IO `moq-net` and `kixel-net` to Native Rattle

Trial audit mapping what blocks [Rattle](https://github.com/anthropics/rattle) from accepting `moq-net`'s sans-IO core (`--no-default-features`) and `kixel-net` (`--no-default-features --features _wire`), settling the `bytes::Bytes` and 12 remaining dependency boundaries, counting `#![never_panics]` proof obligations per module, and recommending the bottom-up port order.

## Scope, Snapshot, and Trust Boundary

- **Target snapshot:** `moq-dev/moq` commit `4b945b473ae158ba06e3b910572674bba13e6e74`:
  - `rs/moq-net` (`v0.22.3`, `--no-default-features`): **158 active non-test files**, **94,313 non-blank lines** (**71,030 code lines**, ~97k raw non-test LOC), **5,265 functions**, `#![forbid(unsafe_code)]`. `moq-tokio` owns the 15.9k LOC OS/socket runtime; neither `kuic` nor `moq-auth` is a dependency of `moq-net`.
  - `rs/kixel-net` (`v0.1.0`, `--no-default-features --features _wire`): **18 active non-test files**, **7,328 non-blank lines** (**5,217 code lines**, ~11.4k raw lines including inline `#[cfg(kani)]` / `#[cfg(test)]`), **481 functions**, `#![forbid(unsafe_code)]`.
- **Tools run:**
  - Pinned Rattle commit `3237c1496bb7566637d2bacf51c67d8c984d4e56`, executed strictly inside [`rattle/sandbox.sh`](sandbox.sh) (`--offline`) with pre-built `core`/`os`/`access`/`heap`/`global`/`alloc`/`std` interfaces and contracts.
  - `pingdotgg/ts-rattle`'s `tools/native` AST migrator at commit `c0af881d`.
- **What is proven vs tested:** This report records compiler and prover trial results, not finished proofs. When crates are ported, Rattle's proof covers its MIR (currently 64-bit `core`/`alloc` verdicts); `mir2rs`, crate-boundary wrappers, differential stand-in checks, and `rustc`/LLVM remain tested.

---

## 1. What Stops Rattle Today

We ran all 18 active files of `kixel-net` and all 158 active sans-IO files of `moq-net` through Rattle `3237c149` (`interface` and `bodies`, using minimal stand-in stubs for external crates) in Rust dialect, plus ran `tools/native` (`c0af881d`) across all 48 `kixel-net` and 394 `moq-net` source files and compiled a native `.rt` slice (`coding/{varint,decode,encode,version}`, `ledger`, `kixel-net/path/parts`, `kixel-net/rate`) cleanly to MIR (`bodies`, `rc=0`) and through `contracts` + `theorem` under `#![never_panics]`.

### 1.1 Hard Scaling Ceiling: AnTT's ~3,000-Function Crate Limit

Rattle's reference (`docs/REFERENCE.md`) documents a hard prover limit:

> *"Proofs of very large crates. One of 3,000 generated functions takes over half of AnTT's step limit, which `rattle` has no option to raise."*

Sans-IO `moq-net` has **5,265 source functions** before derives, closures, and monomorphization. **It cannot be proved as a single monolithic Rattle crate.** It must be split into bottom-up crates of roughly 150–900 functions each (see [Section 5](#5-recommended-bottom-up-port-order)). Both `kixel-net` (481 functions) and `moq-net`'s wire wedge (~755 functions) sit well below the ceiling.

### 1.2 Procedural Macros (Zero Proc-Macro Support in Rattle)

Rattle supports `macro_rules!` (and compiled `ietf/parameters.rs`'s `encode_params!`/`decode_params!` cleanly, including their `const` ascending-key assertions) but has **no procedural macros**:

| Proc macro | `kixel-net` sans-IO | `moq-net` sans-IO | Disposition |
|---|---|---|---|
| `#[derive(thiserror::Error)]` / `#[error(...)]` / `#[from]` | 7 types (`auth`, `goaway`, `identity`, `path/mod`, `route/mod`, `transport`, `transport/memory`) | 7 types in 5 files (`error`, `coding/{decode,encode,varint}`, `model/time`) | Keep it: [`rattle/thiserror`](thiserror/src/lib.rt) derives it. |
| `#[derive(num_enum::{FromPrimitive, TryFromPrimitive, IntoPrimitive})]` | 0 | 4 files (`ietf/{parameters,group}`, `lite/{announce,stream}`) | Replace with explicit `From`/`TryFrom` `match` arms (or a small `macro_rules!`). |
| `#[derive(serde::{Serialize, Deserialize})]` | 1 type (`auth.rs:132` `Token`); `path/{mod,prefix}.rs` are already manual | `stats*.rs` (5 files); `version.rs` is already manual | Keep `serde` in thin Rust wrappers outside Rattle. |
| `#[kio::machine]` / `#[kio::wrapper]` | 0 (`--no-default-features` erases `async` wrappers) | 0 (`--no-default-features` erases `#[cfg_attr(feature = "async", kio::wrapper)]`) | Not present in sans-IO builds; stays in thin Rust `async` glue. |

### 1.3 Language, Type-System, Borrowck, and Stdlib Blockers (Rust Dialect)

After removing proc-macro derives and providing crate stubs, **every remaining blocker** reported by Rattle `3237c149` across all 18 `kixel-net` files and 158 `moq-net` files falls into 10 narrow, concrete items:

| # | Blocker | Exact locations | Verbatim Rattle error / cause | Mechanical fix in native port |
|---|---|---|---|---|
| 1 | Unsized `str` as a trait argument (`RangeBounds<str>`, `BTreeMap::range::<str, _>`) | `kixel-net/src/route/prefix.rs:37, 53, 67, 68, 87, 113` | `not supported yet: str, a slice or a dyn as an argument of this trait`; `this has no size, so it has to be behind a reference` | Use Rattle's `OrdQuery` / `KeyRange<Path>` with `Bound<&str>` (or `Path` bounds). |
| 2 | `?Sized` type parameter instantiated with `str` | `moq-net/src/model/ordered.rs:71`, called at `model/broadcast.rs:621, 1551, 1586` | `a type parameter can't be str, a slice or a dyn, even with ?Sized, so write that type in its place, or make the pointer the parameter` | Replace `K: Borrow<Q>, Q: ?Sized` with Rattle's `K: HashKey<Q>, Q: HashQuery` (sized `&str` query + proved `keeps_eq`/`keeps_hash`). |
| 3 | `hashbrown::Equivalent` & `Borrow<[u8]>` lookups | `moq-net/src/stats.rs:2304, 2430, 2710`; `auth/tokens.rs:327` | `expected &TrackKey, found &TrackRef`; `Bytes doesn't implement BorrowSlice<u8>` | Implement Rattle's native `HashKey<Q>` / `HashQuery` (or keep `stats`/`auth/tokens` in thin Rust). |
| 4 | Layout-exact `size_of` const assertion on enums | `kixel-net/src/path/mod.rs:34` | `computing this constant panics or allocates` on `const _: () = assert!(size_of::<Repr>() == INLINE + 2);` (Rattle's enum niche/tag layout differs from `rustc`) | Remove layout-exact `const assert!` from Rattle source; assert target layout on the `mir2rs`-generated Rust side. |
| 5 | Overriding a provided RPITIT trait method | `kixel-net/src/transport.rs:783` (`fn metrics(&self) -> impl Metrics`) | `delete this override: the trait's method is final, as is any provided one that is async or returns impl Trait` | Use an associated type `type Metrics: Metrics`, drop the default body, or keep `kixel-net::transport` in thin Rust. |
| 6 | Unsized coercion `Arc<[T; N]>` → `Arc<[T]>` | `kixel-net/src/route/relay.rs:167, 174` | `expected ArcSlice<Hop>, found Arc<[Hop; 2]>` (and `[Hop; 1]`) | Construct via `Arc::from([a, b].as_slice())` or `Vec<Hop>`. |
| 7 | Nested arbitrary `self` receiver | `moq-net/src/model/cache.rs:1862` (`fn attach(self: &mut Arc<Self>, ...)`) | `not supported yet: a self that isn't Self, a reference to it or a pointer like Box<Self>` | Change to associated function `attach(this: &mut Arc<Self>, ...)`. |
| 8 | Generic-dependent associated `const` | `moq-net/src/model/group/log.rs:181, 184, 187`; `model/group.rs:98, 101, 110` | `a constant can't depend on a generic parameter` (`size_of::<Segment<T>>()`, `kio::Producer::<T>::HEAP`) | Convert to `const fn link() -> usize` / `const fn segment_heap() -> usize`. |
| 9 | Missing `Default` on `btree_map::Iter` | `moq-net/src/util/by_id.rs:63–64` | `Iter<u64, T> doesn't implement Default` | Wrap in `Option<btree_map::Iter<'_, u64, T>>` + `.into_iter().flatten()`. |
| 10 | Disjoint field borrows through a `Box` | `moq-net/src/stats.rs:3406–3410` | `this is mutably borrowed while it is already borrowed` (`tagged.resolved.get_mut()` + `tagged.activity_name = ...`) | Reborrow once (`let tagged = &mut **tagged;`) before borrowing fields. |

Additionally, Rattle checks `#[cfg(test)]` modules unconditionally because a build proves a crate both with and without `test`. Rust unit-test modules that pull `proptest`, `klaw`, `tokio`, or `serde_json` must remain in the outer Rust test harness (outside the `.rt` crate).

**Notable constructs that Rattle `3237c149` accepted cleanly with zero changes:**
- Rust 2024 `if let ... && ...` / `while let ... && ...` let-chains (149 sites in `moq-net`, 4 in `kixel-net`).
- Rust 2024 `impl Iterator + use<'_, V>` precise capturing (`util/window.rs`).
- `slice::{split_first_chunk, split_at_checked, copy_from_slice, copy_within}` (`coding/`).
- `BTreeMap::{first_entry, last_entry, first_key_value, range_mut, pop_first}` (`ledger.rs`).
- `std::sync::{OnceLock, Mutex, RwLock, Arc, Weak}`, `AtomicU64`, `SendCell<T>` (`Box<dyn BorrowMut<T> + Send + Sync>` + `RefUnwindSafe`/`UnwindSafe` in `util/cell.rs`), `env!("CARGO_PKG_VERSION")` (via `--env`), and `model/time.rs` / `model/ordered.rs` / `model/slots.rs` / `model/frame/safe.rs` / `util/{window,shrink,by_id,cell}.rs`.

### 1.4 Additional Native-Rattle (`.rt`) & `tools/native` (`c0af881d`) Findings

Running `tools/native` (`c0af881d`) across all 48 `kixel-net` files and 394 `moq-net` files — after adding `moq-net`/`kixel-net`'s `Cargo.toml` features and `kani`/`verus_*`/`loom` cfgs to `strip.rs` — succeeded (`rc=0`):
- `kixel-net`: `strip` 13/48 changed, `drops` 34/48 changed, `dyns` 10/48 changed (`Drop` added to `Net`, `Orphan`, `Stats`, `WireSource`), `calls` 8/48 changed.
- `moq-net`: `strip` 169/394 changed, `drops` 250/394 changed, `dyns` 78/394 changed (`Drop` added to `ErasedGroup`, `ErasedLease`, `ErasedRecv`, `ErasedSend`, `ErasedSession`, `Expiry`), `calls` 78/394 changed.

Compiling the resulting native `.rt` files (`coding/`, `ledger`, `parts`, `rate`) uncovered **four gaps in `tools/native`, which `just migrate` closes,** plus **five native-Rattle rules**:

1. **`tools/native` gaps:**
   - **Hardcoded feature/cfg table (`strip.rs`):** takes conditions as `--on` and `--off`, each a `NAME` or `feature=NAME`, and refuses one that isn't given (for `_wire`, `async`, `unsafe`, `_fuzz`, `_archive`, `_relay`, `test-support`, `kani`, `verus_only`, `verus_keep_ghost`, `verus_keep_ghost_body`, `loom`).
   - **`mod.rs` renaming:** native `.rt` refuses `foo/mod.rt` and requires `foo.rt` (`coding.rt`, `ietf.rt`, `lite.rt`, `model.rt`, `path.rt`, `route.rt`). `strip` renames `dir/mod.rs` → `dir.rt`.
   - **Mixed `cfg_attr(..., expect(...))`:** `tools/native` leaves `#[cfg_attr(not(any(feature = "async", test)), expect(dead_code, ...))]` intact, which triggers `outside a .rs file, the only condition is cfg(test)` (34 hits in `coding/` + `version` alone). `strip` erases a `cfg_attr`'s lints (`allow`/`expect`/`warn`/`deny`/`forbid`).
   - **`: Sized` supertraits:** native `.rt` rejects `: Sized` (`every type has a size`; e.g., `coding/decode.rs:12` `pub trait Decode<'a, V>: Sized`). `strip` removes it from traits and type parameters. A `where` clause of only `Sized` stays, and Rattle names it.
2. **Native-Rattle semantic rules to account for during porting:**
   - **Lawful `Ord`/`Eq`/`Hash` across stand-in boundaries:** `.rs` (Rust dialect) derives `LooseOrd`, which native `.rt` `BTreeSet`/`BTreeMap`/`HashMap` reject (`ledger.rs:61` `BTreeSet<(Instant, u64)>` failed until `Instant` was compiled as native `.rt`). **Every stand-in crate whose types appear as keys in native collections (`kio::clock::Instant`, `kixel_net::Path`, `NodeId`, `Identity`) must be native `.rt` (or use `std::lang::rust::native`), never plain `.rs` derives.**
   - **Strict private-in-public visibility:** `pub fn` inside a private module cannot mention a `pub(crate)` type (`coding/decode.rs:144, 172` and `coding/encode.rs:67, 77` naming `Form`). Change to `pub(crate) fn` or make the type `pub`.
   - **Linear-by-default generic parameters:** unconstrained type parameters cannot be dropped (`coding/version.rs:21, 28` needs `V: Drop`; handled by `tools/native bounds` once fed compiler errors).
   - **`Cow<'a, str>` → `std::borrow::CowStr<'a>`:** 31 sites across `ietf/`, `lite/`, and `kixel-net/path/{parts,prefix}`.
   - **`const_eval` (`--codegen-interface`) required during `contracts`/`theorem`:** constants calling library `const fn`s (`ledger.rs:19` `Duration::from_secs(1)`, `ledger.rs:39` `size_of::<(u64, Run)>()`) require `--codegen-interface` for `core..std` during proof steps (`const_eval = True`).
   - **Wire-wedge coupling, which the [wire codecs](/rattle/moq_wire/README.md#wire-codecs) untangle:** `ietf/{object,properties}` and `lite/{datagram,ietf}` import `model/time.rs` (`Timestamp`, `Timescale`) and `model/object.rs` (`Properties`, `Property`, `TrackProperties`, `Value`); `setup.rs` (`PeerImplementation`) and `lite/setup.rs` (`PeerSetupState`) embed small `kio` state wrappers beside pure codecs; `ietf/request_update.rs` imports `crate::auth`; and `route.rs` (4 fns) re-exports `kixel_net::route::*`. Including `model/time.rs` + `model/object.rs` in Stage 2 (`moq-wire`), deferring `route.rs` to Stage 3 (`kixel-net-route`), and keeping the three tiny stateful wrappers in Stage 6 makes `moq-wire` 100% `kio`-free (only `kio-clock` is needed for `ledger.rs` and `kixel-net/rate.rs`).

---

## 2. Settling the `bytes::Bytes` Boundary

Scanning all 158 sans-IO files of `moq-net` and 18 files of `kixel-net` reveals a sharp split between the wire layer and the frame-cache model:

### 2.1 Wire Layer ([done](/rattle/moq_wire/README.md#wire-codecs)): Pure Slices + `Vec<u8>`, Zero `bytes` in Rattle

| Module | `bytes` usage in sans-IO code |
|---|---|
| `coding/decode.rs` | **0.** `Decoder<'a>` already reads `&'a [u8]`. |
| `coding/encode.rs` | 1 convenience method: `Encode::encode_bytes` (`Vec::new()` → `encode` → `Bytes::from(buf)`). `Encoder<'a>` already writes `&'a mut Vec<u8>`. |
| `coding/varint.rs` | 2 public wrappers (`decode_quic<R: Buf>`, `encode_quic<W: BufMut>`). Core `read`/`write`/`size`/`zigzag`/`unzigzag` are pure `&[u8]` / `&mut Vec<u8>`. |
| `path.rs`, `route.rs`, `ledger.rs`, `version.rs`, `error.rs` | **0.** |
| `ietf/` (3 of 30 files) | `datagram.rs:156` (`Bytes::copy_from_slice(r.rest())`), `properties.rs:218` (`Bytes::copy_from_slice`), `object.rs:124` (`data.slice_ref(bytes)` for nested Immutable Properties). |
| `lite/` (3 of 22 files) | `auth.rs:32` and `ietf.rs:155,191` (`Bytes::copy_from_slice`); `datagram.rs:85` (`buf.slice(buf.len() - r.remaining()..)`). |
| `setup.rs` | `parameters: Bytes` built via `Bytes::copy_from_slice` (3 sites). |

**Settled decision, which the [wire codecs](/rattle/moq_wire/README.md#wire-codecs) follow:** **Do not write a `bytes::Bytes` stand-in for the wire crate.**
- Keep every Rattle wire decoder on borrowed `&'a [u8]` (which also eliminates `ietf/object.rs:124`'s `Bytes::slice_ref` — borrowed sub-slices are already `&'a [u8]`) and every encoder on `&mut Vec<u8>` (with owned opaque payloads as `Vec<u8>` or borrowed `&'a [u8]`).
- For `lite/datagram.rs`, decode `(DatagramHeader, usize)` (the consumed header byte length) in Rattle; the 3-line Rust wrapper executes zero-copy `buf.slice(used..)` on the caller's `bytes::Bytes`.
- The thin Rust shell around the `mir2rs` wire crate provides `encode_bytes` (zero-copy `Bytes::from(vec)`), `decode_quic<R: bytes::Buf>`, `encode_quic<W: bytes::BufMut>`, and `Datagram::decode(Bytes)`.

### 2.2 Frame Storage & `model/` (Noting [moq-dev/moq#13170](https://github.com/moq-dev/moq/issues/13170)): Native `StreamSlab` + `SliceRef`

Inside `moq-net`'s `model/` (94 `Bytes` / 4 `BytesMut` / 3 `Buf` references), `bytes::Bytes` is not merely a convenience type — it is the direct cause of three workarounds documented in [moq-dev/moq#13170](https://github.com/moq-dev/moq/issues/13170):
1. `model/frame/segment.rs` uses raw-pointer `unsafe` `Segment` + `Arc<Segment>` → `Filled` → `Bytes::from_owner` (double-`Arc` + vtable) behind `Mutex<Option<Bytes>>` to stream a frame while readers read `[0..published)`, falling back to per-chunk `Bytes::copy_from_slice` when `feature = "unsafe"` is off (`model/frame/safe.rs:33`).
2. `coding/reader.rs:631` copies whole small frames (`<= COPY_WHOLE = 2048`) to avoid pinning a 64 KiB `BytesMut` backing buffer.
3. 1-to-N fanout bounces `Bytes`'s shared atomic refcount cache line across cores on every clone/slice/drop.

**Settled decision for `model/`:** **Do not port or wrap `bytes::Bytes` into Rattle `model/`.** Instead, implement the split append-only **`StreamSlab` + 12-byte `SliceRef { slab: u32, offset: u32, len: u32 }`** design from [moq-dev/moq#13170](https://github.com/moq-dev/moq/issues/13170) natively in Rattle:
- Rattle's separation-logic borrows and ghost prefix tokens prove the logical split at `published` (shared immutable `[0..published)` vs exclusive mutable `[published..cap)`) directly — replacing both `frame/segment.rs`'s `unsafe` + Verus external axioms and `frame/safe.rs`'s copy fallback with one zero-`unsafe`, Rattle-proved slab implementation.
- **Done:** [`rattle/slab`](/rattle/slab/README.md#slabs) is that store. `published` is proved with exact counts of readers in contracts, not with tokens, and a `SliceRef` is `Drop` and not linear, since `mir2rs` can't give safe Rust a linear type.
- Convert `SliceRef` ↔ `bytes::Bytes` only at the outer Rust API / transport boundary (until `kuic` and `moq-uring` adopt shared slabs directly).

---

## 3. Dependency Strategy Matrix (All 13 Sans-IO Dependencies)

| # | Dependency | Sans-IO usage (`moq-net` / `kixel-net`) | Strategy | Rationale & Boundary |
|---|---|---|---|---|
| 1 | `bytes` | 22 / 2 files (`Bytes`, `BytesMut`, `Buf`, `BufMut`) | **Thin Rust wrapper (wire) + Native `StreamSlab`/`SliceRef` (`model/`)** | Settled in [Section 2](#2-settling-the-bytesbytes-boundary). Eliminates `bytes` from Rattle completely. |
| 2 | `kixel-net` | 12 files in `moq-net` (`path`, `route`, `identity`, `node`, `rate`, `clock`, `auth::Grant`, `goaway`, `transport`) | **Native Rattle (core + route) + Thin Rust (`transport`)** | Pure sans-IO core (`path`, `identity`, `node`, `rate`, `auth::Grant`, `route`, `goaway`) ports cleanly (~312 fns) and gives native lawful `Ord`/`Eq`/`Hash` for `Path`/`NodeId`/`Identity`. Leave `transport` (`bytes::Buf` traits + in-memory channels, 169 fns) in thin Rust. |
| 3 | `kio` | 57 / 9 files (`clock::{Instant,Wall,Deadline,Deadlines}`, `Waiter`, `Shared`, `Producer`, `Consumer`, `Queue`, `Tasks`, `Park`, `Mutex`) | **Native Rattle ([`wait`](/rattle/wait/README.md#waiting)) + Differentially tested native `kio-clock` stand-in** | [`wait`](/rattle/wait/README.md#waiting) is the native Rattle `Wait` concurrency core (`Poll::Pending(Wait)`, `WaitKey`, internal linear `WokenTicket` draining, `Leveled` locks). `kio` itself takes its design and not its code. `clock::{Instant, Wall, Deadline, Deadlines}` becomes a tiny native `.rt` stand-in (lawful `Ord`!) differentially tested against `kio::clock`. |
| 4 | `flate2` | 1 file (`moq-net/src/model/flate.rs`, `Compress`/`Decompress` via `zlib-rs`) | **Native Rattle ([`flate`](/rattle/flate/README.md#deflate))** | Rattle's own `examples/zlib` with sync flush and a kept window. Its round trip, output bound and window are proven, it reads and refuses what `zlib-rs` does but for frames that stop inside a block, and on moq's tracks it writes 1.4 to 8.5 times as fast and as small. What it allocates for a frame is [bounded by what the frame gave](/rattle/flate/flate_inflate/src/flow.rt), not by what it declares. `flate::bound` and the segments are [proved too](/rattle/moq_data/src/flate.rt). [`rattle-model`](/model/src/flate.rs) calls it, and has no `flate2`. |
| 5 | `hashbrown` | 3 files (`model/ordered.rs`, `model/group/content.rs`, `stats.rs:2304` `Equivalent`) | **Native Rattle `std::collections::HashMap` + injected `SeededState`** | Rattle's `std::collections::HashMap` is **already** `hashbrown` (`library/third_party/hashbrown`), and Rattle's `HashKey`/`HashQuery` replaces `hashbrown::Equivalent` with proved `keeps_eq`/`keeps_hash` laws. **Security & confinement requirement:** Rattle's `HashMap::new()` uses a fixed seed vulnerable to hash-flooding DoS, while `RandomState::new()` is `#[partial] #[unconfined]` (calling `linux::getrandom`, which `mir2rs` refuses). Key peer-keyed maps by a [tag](/rattle/moq_data/src/seeds.rt) from `DefaultHasher::new_with_keys(self.key0, self.key1)`, since `HashMap`'s contracts say nothing for a hasher with keys, using random keys injected from Rust (same deterministic boundary as `rand`). |
| 6 | `rangemap` | 12 files in `moq-net` (`model/{delivered,record,resume,skipped,skips,track*,subscription/window}`) | **Small native Rattle crate** | Pure safe `BTreeMap`-backed coalescing intervals (~400–600 LOC for `RangeSet`, `RangeMap`, `RangeInclusiveSet`, `RangeInclusiveMap`; note `util/window.rs` already implements the `VecDeque` twin). Native `.rt` enables proving disjointness/coalescing invariants directly; differentially test against `rangemap`. |
| 7 | `arrayvec` | 2 non-test sites in `moq-net` (`ietf/namespace.rs:34`, `model/group.rs:3020,5679`) + 1 in `kixel-net` (`path/mod.rs:479`) | **Small native Rattle helper (or `Vec::with_capacity`)** | Only 3 non-test sites total (`ArrayVec<u8, 4096>`, `ArrayVec<Entry, N>`, `ArrayString<4096>`). A ~60-line native `ArrayVec`/`ArrayString` (or stack `[u8; N]` + `len: usize` with invariant `len <= N`) avoids an external dependency and keeps zero-alloc stack paths. |
| 8 | `rand` | **0** files in sans-IO `moq-net`; 2 sites in `kixel-net` (`identity.rs:82` `u128`, `node.rs:30` `0..(1<<53)-1`) | **Thin Rust / injected entropy boundary** | Sans-IO `moq-net` does not call `rand` at all. In `kixel-net`, pass random bytes (`[u8; 16]` / `u64`) or an entropy trait from Rust (`rand` / `kio::clock::rng`) into pure Rattle constructors (`Identity::from_bytes`, `NodeId::from_random_u64`), keeping Rattle crates deterministic and `#[total]`. |
| 9 | `serde` | 5 files in `moq-net` (`version.rs`, `stats*.rs`); 3 in `kixel-net` (`auth.rs`, `path/{mod,prefix}.rs`) | **Thin Rust around Rattle** | Proc-macro derives are unsupported and serialization is a Rust/JSON boundary concern, not a wire-protocol invariant. Implement `Serialize`/`Deserialize` on the thin Rust wrapper types delegating to Rattle `as_str()` / `TryFrom<&str>`. |
| 10 | `url` | 1 file (`moq-net/src/auth/tokens.rs`, 36 mentions; dead code without `async` except token query rewriting) | **Thin Rust around Rattle** | RFC 3986 URL / query-string rewriting belongs in Rust `url` beside the dialer/reconnect layer, never inside Rattle. |
| 11 | `tracing` | 11 files in `moq-net` (27 macro calls; 0 in `kixel-net`) | **No-op `macro_rules!` stand-in (or return structured events to thin Rust)** | Keep Rattle crates confined (zero IO / global subscriber state). Provide a 10-line `macro_rules!` no-op `tracing` stub for `trace!`/`debug!`/`info!`/`warn!`/`error!` during porting (expanding to `{}` so match arms parse), or emit structured diagnostic enums at the Rust boundary where needed. |
| 12 | `thiserror` | 5 files in `moq-net`, 7 types in `kixel-net` | **Keep**, from [`rattle/thiserror`](thiserror/src/lib.rt) | Its derive takes the same attributes. |
| 13 | `num_enum` | 4 files in `moq-net` (`ietf/{parameters,group}`, `lite/{announce,stream}`), 0 in `kixel-net` | **Delete / manual `From` + `TryFrom`** | Proc macro unsupported; only 6 small wire enums total — explicit `match` arms are cleaner to prove bijective in Rattle. |

---

## 4. `#![never_panics]` Proof-Obligation Counts & Panic Audit

### 4.1 Static Per-Module Proof-Obligation Census

Counted on the exact AST-stripped sans-IO sources (`moq-net --no-default-features`, 158 files; `kixel-net --no-default-features --features _wire`, 18 files). A function is counted as **needing proof** under `#![never_panics]` if its body contains any native-Rattle proof-generating operation: unchecked integer/shift/div arithmetic (`arith`), slice/array indexing (`idx`), narrowing/float `as` cast (`cast`), or explicit panic / panicking collection precondition (`panic`: `unwrap`, `expect`, `panic!`, `assert!`, `unreachable!`, `split_at`, `copy_from_slice`, `copy_within`, `remove`/`insert`/`swap_remove`/`drain`/`truncate`). Functions can have more than one category.

#### `moq-net` (`--no-default-features`)

| Module | Files | Non-blank LOC | Code LOC | Functions | Needs proof | % | Arith | Idx | Cast | Panic/Coll |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `coding` | 5 | 781 | 638 | 63 | 23 | 37% | 17 | 5 | 13 | 3 |
| `ietf` | 30 | 5,333 | 4,035 | 261 | 49 | 19% | 40 | 6 | 10 | 4 |
| `lite` | 22 | 5,285 | 4,181 | 295 | 67 | 23% | 46 | 5 | 26 | 19 |
| `path` | 1 | 102 | 80 | 9 | 2 | 22% | 0 | 0 | 1 | 1 |
| `route` | 1 | 65 | 51 | 4 | 2 | 50% | 2 | 0 | 0 | 0 |
| `ledger` | 1 | 456 | 362 | 35 | 14 | 40% | 7 | 0 | 0 | 11 |
| `version` | 1 | 277 | 231 | 32 | 1 | 3% | 1 | 0 | 0 | 0 |
| `error` | 1 | 621 | 389 | 19 | 6 | 32% | 6 | 0 | 2 | 0 |
| `setup` | 1 | 304 | 248 | 20 | 5 | 25% | 2 | 0 | 3 | 0 |
| **Wedge subtotal** | **63** | **13,224** | **10,215** | **738** | **169** | **23%** | **121** | **16** | **55** | **38** |
| `model/time` | 1 | 430 | 295 | 40 | 12 | 30% | 8 | 0 | 8 | 2 |
| `model/flate` | 1 | 226 | 156 | 13 | 8 | 62% | 8 | 3 | 2 | 1 |
| `model/frame` | 5 | 1,975 | 1,600 | 134 | 45 | 34% | 32 | 5 | 11 | 13 |
| `model/cache` | 2 | 3,041 | 2,161 | 235 | 39 | 17% | 30 | 2 | 3 | 15 |
| `model/group` | 4 | 7,047 | 5,320 | 426 | 119 | 28% | 85 | 6 | 61 | 20 |
| `model/track` | 26 | 27,956 | 21,324 | 1,484 | 433 | 29% | 319 | 20 | 15 | 211 |
| `model/resume` | 7 | 6,127 | 4,809 | 281 | 87 | 31% | 59 | 15 | 4 | 33 |
| `model/subscription` | 3 | 2,855 | 2,112 | 188 | 57 | 30% | 50 | 9 | 1 | 12 |
| `model/origin` | 1 | 11,437 | 8,300 | 522 | 136 | 26% | 95 | 11 | 3 | 64 |
| `model/broadcast` | 1 | 1,730 | 1,180 | 120 | 22 | 18% | 7 | 1 | 0 | 15 |
| `model/front` | 1 | 1,673 | 1,238 | 55 | 27 | 49% | 15 | 0 | 0 | 17 |
| `model/bandwidth` | 1 | 1,435 | 946 | 81 | 18 | 22% | 12 | 3 | 2 | 7 |
| `model/datagram` | 1 | 811 | 603 | 67 | 17 | 25% | 9 | 3 | 4 | 8 |
| `model/meta` | 1 | 297 | 220 | 34 | 1 | 3% | 0 | 0 | 1 | 0 |
| `model/(other)` | 19 | 4,409 | 3,303 | 281 | 100 | 36% | 65 | 7 | 4 | 57 |
| `util` | 7 | 736 | 572 | 68 | 14 | 21% | 9 | 3 | 0 | 10 |
| `stats` | 6 | 4,583 | 3,411 | 242 | 71 | 29% | 53 | 8 | 11 | 19 |
| `auth` | 4 | 4,059 | 3,154 | 246 | 87 | 35% | 51 | 7 | 0 | 52 |
| `goaway` / `lib` / `clock` / `transport` | 4 | 262 | 111 | 10 | 0 | 0% | 0 | 0 | 0 | 0 |
| **Total `moq-net` sans-IO** | **158** | **94,313** | **71,030** | **5,265** | **1,462** | **28%** | **1,028** | **119** | **185** | **594** |

#### `kixel-net` (`--no-default-features --features _wire`)

| Module | Files | Non-blank LOC | Code LOC | Functions | Needs proof | % | Arith | Idx | Cast | Panic/Coll |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `path` | 3 | 1,249 | 811 | 104 | 26 | 25% | 21 | 15 | 4 | 4 |
| `route` | 6 | 3,260 | 2,430 | 142 | 53 | 37% | 32 | 8 | 2 | 33 |
| `goaway` | 1 | 371 | 250 | 24 | 9 | 38% | 8 | 0 | 1 | 0 |
| `auth` | 1 | 156 | 122 | 16 | 0 | 0% | 0 | 0 | 0 | 0 |
| `identity` | 1 | 113 | 87 | 13 | 0 | 0% | 0 | 0 | 0 | 0 |
| `node` | 1 | 51 | 39 | 7 | 1 | 14% | 1 | 0 | 0 | 0 |
| `rate` | 1 | 46 | 28 | 6 | 1 | 17% | 1 | 0 | 1 | 0 |
| `transport` (stays in Rust) | 2 | 2,041 | 1,435 | 169 | 53 | 31% | 47 | 5 | 5 | 7 |
| `lib` / `clock` | 2 | 41 | 15 | 0 | 0 | 0% | 0 | 0 | 0 | 0 |
| **Total `kixel-net` sans-IO** | **18** | **7,328** | **5,217** | **481** | **143** | **30%** | **110** | **28** | **13** | **44** |

### 4.2 Empirical `#![never_panics]` Calibration (`rattle theorem` with `default_tactic = auto`)

To calibrate the static table above against Rattle's actual prover, we compiled a 7-module native `.rt` slice (`coding/{varint,decode,encode,version}` excluding the `bytes::Buf`/`BufMut` wrappers, `ledger`, `kixel-net/path/parts`, and `kixel-net/rate` — **112 source functions**, including the manual `Display`/`From` replacements for `thiserror`, plus compiler-generated derives and closures) under `#![never_panics]` with `pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic` via `rattle contracts` + `rattle theorem` (with `--codegen-interface` for `const_eval`) inside `rattle/sandbox.sh --offline` on `azure-x64`:

| Module in trial crate | Trial `fns` / static `needs proof` | Actual `rattle theorem` unclosed items | Dominant unclosed goal kinds |
|---|---:|---:|---|
| `coding/varint` | 15 / 9 | **8** | **100% value-preserving `as` casts** (`to_halves`, `from_halves`, `read_*`, `write_*`, `zigzag`, `unzigzag`) + 1 `overflow_neg` in `unzigzag`. Zero slice/overflow goals left in `read_*`/`write_*`; `size` closed automatically. |
| `coding/decode` | 22 / 6 | **7** | `len - buf.len()` struct invariant (`self.buf.len() <= self.len`), `slice(1)?[0]`/`slice(2)?` length postcondition on `Decoder::slice`, `buf.len() + 1` in `varint`, `unwrap_err` in `str`. |
| `coding/encode` | 16 / 5 | **4** | **`Encoder::fill` alone emits 24 goals** (raw `Prefix` handle arithmetic + `copy_from_slice`/`copy_within`); `discard` (2), `since` (1), `bytes` (`v.len() as u64` abstract `usize` width). |
| `coding/version` | 11 / 1 | **1** | `Versions::encode`: `self.0.len() as u64` (`len < 2^64` under target-independent `usize`). |
| `ledger` | 35 / 14 | **17** | 10 one-sided `BTreeMap::range`/`range_mut` `is_backward` goals; 5 twin-index `expect`s (including 1 closure) + `revision` overflow; **2 derived `#[derive(Debug)]` impls** (`Ledger`, `Changes`) because `BTreeMap::fmt`/`BTreeSet::fmt` do not promise `never_panics`. |
| `kixel-net/path/parts` | 7 / 5 | **4** | `escaped` (`bytes[..at]`), `Parts::{next, next_back}` (UTF-8 char-boundary `after_ascii` + bounds), `escape` (`segment.len() + 2` overflow in `with_capacity`). |
| `kixel-net/rate` | 6 / 1 | **1** | `Rate::scaled`: `not_nan_mul` + 3 float-cast goals on `self.0 as f64 * factor.max(0.0)`. |
| **Trial total** | **112 / 41** | **42 items** | 39 source functions + 1 closure + 2 `#[derive(Debug)]` impls (~65% of source functions auto-closed with zero manual proof; closely tracks the static census of 41). |

**Five actionable takeaways that shrink manual proof work dramatically:**
1. **Eliminate `as` casts in codecs by construction:** Every single unclosed goal in `coding/varint` (8/8 functions) is native Rattle checking that `as` is lossless. Replacing widening `as` with `u64::from`/`u32::from`, narrowing `as` with byte extraction/masking (`& 0xff` / `to_be_bytes`), `usize as u64` with `u64::try_from` (also keeping crates target-independent across 32-bit/64-bit `usize`), and `zigzag` casts with `cast_unsigned`/`cast_signed` discharges nearly all of `coding/varint` without manual AnTT proofs.
2. **Factor one `BTreeMap` half-open range lemma + handle `Debug`:** 10 of 17 unclosed items in `ledger` are identical one-sided `BTreeMap::range(..=k)` / `range(k..)` / `range_mut(..k)` calls where `auto` doesn't unfold `specs.key_ranges.is_backward`. One shared lemma discharges all of them across `ledger`, `kixel-net::route`, and `model/`: [`one_sided`](rangemap/specs/Lemmas/OneSided.antt), in `rattle/rangemap`. **We couldn't reproduce this in small native crates:** there `auto` proves such calls by itself, for number, newtype, enum, tuple and generic keys, and only a derived `Ord` without `#[total]` leaves their `-ends` goals open. So check that first. Mark `#[derive(Debug)]` impls over `BTreeMap`/`BTreeSet` with `#[partial]` / `panics_only_if` (or keep `Debug` formatting in thin Rust) since stdlib collection `Debug` does not prove `never_panics`.
3. **Closure-scoped `Encoder::with_prefix`:** `coding/encode.rs:152–199` generated 24 of the 28 goals in `coding/encode` because raw `Prefix { body, kind }` carries no proof connecting `prefix.body` to `self.buf.len()`. Replacing the raw handle with a closure-scoped `with_prefix(&mut self, kind, f)` (or linear token tied to `self.buf.len()`) turns a caller-contract precondition into a local invariant, and adding `ensures { result.len() ≡ len }` to `Decoder::slice` closes `u8`/`u16` automatically.
4. **Refined boundary newtypes (`below!`) and shared UTF-8 / twin-index lemmas:**
   - Newtypes (`VarInt62`, `Path` with `len <= 4096` / `parts <= 32` / valid escapes / UTF-8, `Timestamp <= 2^61 - 1`, `Timescale`, `NodeId`) check bounds once at crate entry and propagate preconditions automatically.
   - Reuse the `after_ascii` UTF-8 boundary lemma (from [`rattle/paths`](/rattle/paths/README.md)) across `kixel-net/path/{parts,mod,prefix}` and `moq-net/ietf/namespace`, and replace `segment.len() + 2` with `saturating_add(2)`.
   - Factor one reusable ghost-bijection helper for synchronized maps/arenas (`ledger` `runs`↔`ages`↔`changes`, `model/ordered` `map`↔`nodes`, `model/slots`, `route/node/outbox`).
5. **Non-poisoning `Mutex<T, Leveled>` and integer scaling:** Replace `std::sync::Mutex::lock().unwrap()` (poison panics in `auth.rs` / `skips.rs`) with Rattle's non-poisoning `Mutex<T, Leveled>` + `m2/wait-core.md`, and keep float scaling (`Rate::scaled`) either integer fixed-point or behind explicit `MaybeNan<f64>` bounds.

### 4.3 Real Panic Audit

Auditing every explicit `unwrap`/`expect`/`panic!`/`assert!`/`unreachable!` site across the 158 sans-IO `moq-net` files and 18 `kixel-net` files — plus subtle arithmetic in wire paths (`model/flate.rs:98` `bound`, `ietf/object.rs:161` delta encode, `ietf/parameters.rs:148` delta encode, `lite/compress.rs:258` `varint_size`, `coding/encode.rs:168` `fill`, `kixel-net/path/{parts,mod,prefix}`) — found **zero remotely triggerable panics** at commit `4b945b47`:
- `moq-net` enforces `#![cfg_attr(not(test), warn(clippy::panic))]`; every audited site in wire decoding paths is either a verified internal structural invariant (e.g., `lite/subscribe.rs:1327`, `ledger.rs:115,150,214,292,308,324`), a compile-time `const` assertion (`ietf/parameters.rs:350, 399`), or guarded by an explicit upstream bound (`model/flate.rs:98` `flate::bound(inflated)` is guarded by `inflated <= MAX_CACHE_BYTES` at `model/group.rs:67`; `lite/compress.rs:258` `varint_size` is only reachable on `lite-07+` where `Form::LeadingOnes` accepts all `u64`).
- The only non-invariant panics are intentional caller-contract APIs (`Path::from_static`, `Timestamp::new_const`, `Buf::advance`), `auth.rs`'s `std::sync::Mutex::lock().unwrap()` poison unwraps (which cannot occur in Rattle since Rattle locks do not poison), and internal API misuse if a caller passes a `Prefix` from a different `Encoder` to `Encoder::fill` (internal/pub-crate misuse, not peer-triggerable).
- **Result:** No vulnerability report under `moq`'s `SECURITY.md` is warranted from this trial.

---

## 5. Recommended Bottom-Up Port Order

Each stage is sized to stay well under Rattle's ~3,000-function AnTT limit, minimizes dependency stand-ins, and subsumes existing Kani/Verus proofs incrementally:

| Stage | Crate(s) in `rattle2` | Scope & Modules | Est. fns | Replaces / Subsumes | Unlocks |
|---|---|---|---:|---|---|
| **0. Prereqs** | Toolchain, `mir2rs`, `wait-core` | the [toolchain](/docs/proving.md#proving-a-crate) (done, with the 4 fixes from §1.4), [`mir2rs`](/docs/mir2rs.md#what-the-translator-covers) (done), [`paths`](/rattle/paths/README.md) (done), and [`wait`](/rattle/wait/README.md#waiting) (done) (`wait-core` is needed starting at Stage 3/4; `kio-clock` is built in Stage 1) | — | `mir2c`, `kio` `&Waiter` primitives | All native ports |
| **1. `kixel-net-core` + `kio-clock`** ([done](/rattle/moq_wire/README.md#wire-codecs)) | [`kio`](/rattle/kio), [`kixel_net`](/rattle/kixel_net) | Native `.rt` `kio-clock` stand-in (`Instant`, `Wall`, `Deadline`, ~25 fns, differentially tested against `kio::clock`) + `kixel-net::{path/{parts,mod,prefix}, auth, identity, node, rate}` (146 fns, minus `serde` derives; entropy injected at Rust boundary) | ~170 | `path` Kani harnesses | Lawful `Instant`/`Path`/`Prefix`/`NodeId`/`Identity` for `moq-wire` |
| **2. `moq-wire`** ([done](/rattle/moq_wire/README.md#wire-codecs)) | [`moq_coding`](/rattle/moq_coding), [`moq_framing`](/rattle/moq_framing), [`moq_ietf`](/rattle/moq_ietf), [`moq_lite`](/rattle/moq_lite), and [`moq_wire`](/rattle/moq_wire) for Rust to call | `coding/{varint,decode,encode,version,codes}` (63), `model/time.rs` (40), `model/object.rs` (2), `path.rs` (9), `ledger.rs` (35), `version.rs` (32), `error.rs` (19), pure `setup.rs` (~17), pure `ietf/` codecs (~253, excluding stateful `ietf/request_update`), pure `lite/` codecs (~285, excluding `PeerSetupState`) | ~755 | 12 Kani harnesses in `coding/{varint,decode}`, `lite/{group,message}`; Verus `model/time.rs` & `lite/group.rs` | `#[total]` wire safety + round-trip proofs; zero `bytes`/`kio` wait deps |
| **3. `kixel-net-route`** ([done](/rattle/moq_route/README.md#routes)) | [`kixel_route`](/rattle/kixel_route), [`kixel_relay`](/rattle/kixel_relay), [`kixel_node`](/rattle/kixel_node), [`moq_net`](/rattle/moq_net) | `kixel-net::{route/{prefix,reader,relay,node}, goaway}` (166) + `moq-net::{route, goaway}` (14) | 214 | The route and claim steps of the 28 Kani harnesses, for any length; the rule of Agda's `route-algebra`, [proven equal to a translation of it](/rattle/moq_route/README.md#the-rule-of-the-agda-proof), but not its convergence | Proved path-vector router |
| **4. `moq-model-data`** | [`rangemap`](/rattle/rangemap) (done), [`slab`](/rattle/slab/README.md#slabs) (done), [`moq-model-data`](/rattle/moq_model/README.md#groups-and-frames) (done) | The byte budget and eviction policy of `model/cache` + native `StreamSlab`/`SliceRef` replacing `model/frame` (134), `util` (68) + `model/{ordered,slots,skipped,skips,delivered,record,expiry,pace,bytes,clock,weak_cache}` (206) + `model/flate` pure `bound`/framing checks (~8), whose codec is [`flate`](/rattle/flate/README.md#deflate) (done) | ~701 (3 crates) | Verus `model/cache` & `model/frame` proofs; removes `frame/segment.rs` `unsafe` + `moq-dev/moq#13170` | Zero-`unsafe` proved frame cache & accounting |
| **5. `moq-model-state`** | 5 crates (469–795 fns each): `moq-group` (728), `moq-track-core` (~795), `moq-track-io` (~689), `moq-resume` (469), `moq-origin` (650) | `model/{group,broadcast,datagram,meta,bandwidth}` (728); what of `model/cache` acts on tracks and groups (session budgets, floors, fill holds, reader records, encoders, wakers, sibling pools, flights, arrivals and lost groups, front-shedding, [#35](https://github.com/kixel-ai/rattle2/issues/35)); `model/track` (1,484, split into state/demand/fill/miss core vs producer/consumer/subscriber/cursor IO); `model/{resume,subscription}` (469); `model/{origin,front,announced,follow,idle,request_queue,rival,standby}` (650) | 3,331 (5 crates) | `klaw` invariants on `Wait` + `StreamSlab` | Full proved sans-IO MoQ pub/sub core |
| **6. Keep in Thin Rust** | Outer Rust crates (do not port) | `kixel-net::transport` (169), `moq-net::stats` (242), `moq-net::auth` (246, incl. `auth/tokens.rs` `url` parsing; plus `ietf/request_update` 8 and `PeerSetupState`/`PeerImplementation` ~13 `kio` wrappers), `serde` impls, `tracing` sinks, `rand` CSPRNG, `async`-gated `coding/{reader,writer,stream}`, and the IO of `moq-tokio` and `moq-uring` | ~514 `moq-net` + 169 `kixel-net` | — | Minimal trusted Rust shell around `mir2rs` |
| **7. Session drivers** (one path [of `lite`](/rattle/moq_session/README.md#sessions) and [of `ietf`](/rattle/moq_ietf_session/README.md#one-path-of-moq-transport) done) | [`session_parts`](/rattle/session_parts), [`session_streams`](/rattle/session_streams), [`lite_parts`](/rattle/lite_parts), [`session_tracks`](/rattle/session_tracks), [`moq_session`](/rattle/moq_session), [`ietf_tracks`](/rattle/ietf_tracks), [`moq_ietf_session`](/rattle/moq_ietf_session), and [19 to 21 more](#6-session-drivers) | `lite/{session,publisher,subscriber}` and `ietf/{session,publisher,subscriber}`, which `kio` tasks drive today | — | The `async` streams under them | Sessions that no peer can crash, stall or fill |

Stage 5 started with one single-owner [track engine](/rattle/moq_track/README.md#tracks) for the tracks, groups and the rest of `model/cache`, in place of its crates on `Wait` and locks. It takes 77% to 96% fewer instructions than `moq-net`, also for one reader, so the rest of the stage should build on it. It does [what `model/track` does](/rattle/moq_track/README.md#beside-moq-net) for one worker, and says what sessions need.

`kuic` and `moq-auth` are not dependencies of `moq-net`, so they are out of scope here. [KUIC_PORTING.md](KUIC_PORTING.md) has the trial of `kuic`, and [AUTH_PORTING.md](AUTH_PORTING.md) the one of `moq-auth`.

---

## 6. Session Drivers

This page kept the drivers of `lite/` and `ietf/` in Rust, since they are `kio` tasks. [One path of a `moq-lite` session](/rattle/moq_session/README.md#sessions) shows that they needn't be, and its [announcements](/rattle/moq_session/README.md#sessions) bear that out. What the path says for a port:

- **The proof is cheap.** `session_parts`, `session_tracks` and `moq_session` have 2,909 lines of code without their cases and their edge to Rust, 109 of contracts and ghost state, and 177 of AnTT: 0.1 lines of proof for each line of code. The [engine's parts](/rattle/moq_track/README.md#tracks) took 1.4. Types carry most of it, for a linear `Half` can't be forgotten, and the rest are the bounds of loops.
- **Deadlines and rights cost more of it.** Tokens, probes and GOAWAY added 1,767 lines of code, 134 of contracts and ghost state, and 296 of AnTT, 0.2 lines for each. That is for contracts about what a session means, such as that a drain ends in time.
- **It does what was asked.** No bytes from a peer cause a panic, each step ends, a session has a bound, and a stream ends once.
- **It is no slower**, with 44% to 82% fewer instructions than `moq-net` for a group, though it also does less.

And against it:

- **The proof doesn't say that an answer is right.** Mistakes passed it, [28 that we know of](/rattle/moq_session/README.md#sessions), and one of them stopped both sides for good. Tests found six, and reviews and their fixes the rest. Announcements had [twelve more](/rattle/moq_session/README.md#sessions). So each part needs `klaw` on two endpoints that run out of streams and of room, a talk with `moq-net` in both directions, and a review against the draft.
- **A contract of progress finds what these miss.** "Nothing left to write means that nothing is owed" can't be proven of code that drops something in the midst of a message, and so it found three of the twelve.
- **The engine comes first.** Most of `lite` needs changing subscriptions and datagrams. The [engine](/rattle/moq_track/README.md#tracks) has them now.
- **`ietf` fits too, but shares less than it seems to.** [One path of it](/rattle/moq_ietf_session/README.md#one-path-of-moq-transport) has 2,624 lines of code in `ietf_tracks` and `moq_ietf_session`, 74 of contracts and ghost state, and 164 of AnTT: again 0.1 lines of proof for each. Requests, updates and aliases are new code. Fetches that join, namespaces and PUBLISH still weren't tried.

So port them, in this order. "Lines" are `moq-net`'s, of code, at `e0c7a57f`, without tests and benchmarks. Three parts of `lite` that are done whole took 0.6 to 0.82 lines of ours for each of these, so we plan with three quarters, and with at most 1,000 lines for each crate. That is an estimate from three parts, and both paths left out the hardest of what they touch. For `ietf` it gives 13,000 lines, of which 2,600 are there.

| Part | Lines | Crates | Needs | Ready to plan |
|---|---:|---:|---|---|
| `lite`: tokens, probes, bandwidth, GOAWAY, and who may open what | 2,497 | [`session_control`](/rattle/session_control) | | [Done](/rattle/moq_session/README.md#sessions) |
| `lite`: announcements of version 07 in both directions | 3,094 | [`session_answer`](/rattle/session_answer), [`session_asks`](/rattle/session_asks), [`session_routes`](/rattle/session_routes) | | [Done](/rattle/moq_session/README.md#sessions), in 2,526 lines |
| `lite`: what tracks a broadcast has, in both directions | 198 | [`session_lists`](/rattle/session_lists) | [`moq_session`](/rattle/moq_session) | [Done](/rattle/moq_session/README.md#sessions), in 895 lines |
| `lite`: subscriptions with any ranges that change, in both directions | 5,947 | [`session_ranges`](/rattle/session_ranges), [`session_serve`](/rattle/session_serve), and 1 to 2 more | the engine | Those we serve are [done](/rattle/moq_session/README.md#sessions), in 1,636 lines. [Those we ask for](/quest/m11/moq-lite-session/ranges-asked.md) are planned |
| `lite`: groups with timestamps, compression, and headers alone | 1,536 | [`session_frames`](/rattle/session_frames), and more in [`session_tracks`](/rattle/session_tracks) | the engine, [`flate`](/rattle/flate/README.md#deflate) | [Done](/rattle/moq_session/README.md#sessions), in 919 lines |
| `lite`: fills and what a track says of itself | 2,107, with the FETCH of old versions | 1 | the engine | What a track says of itself is [done](/rattle/moq_session/README.md#sessions), and the rest comes with [the ranges we ask for](/quest/m11/moq-lite-session/ranges-asked.md) |
| `lite`: datagrams | 793 | [`session_datagrams`](/rattle/session_datagrams) | [`track_datagrams`](/rattle/track_datagrams) | [Done](/rattle/moq_session/README.md#sessions), in 877 lines with [the session's part](/rattle/moq_session/src/datagrams.rt) |
| `ietf`: one path as steps | | [`ietf_tracks`](/rattle/ietf_tracks), [`moq_ietf_session`](/rattle/moq_ietf_session) | | [Done](/rattle/moq_ietf_session/README.md#one-path-of-moq-transport), in 2,624 lines |
| `ietf`: setup, requests and their updates | 4,071 | 3 | that path | |
| `ietf`: namespaces | 1,696 | 1 to 2 | setup and requests | |
| `ietf`: SUBSCRIBE and TRACK_STATUS, beyond that path | 4,855 with it | 2 | setup and requests, [`track_subscriber`](/rattle/track_subscriber) | |
| `ietf`: PUBLISH and the list of tracks | 1,473 | 1 | namespaces | |
| `ietf`: groups with timestamps, subgroups that begin late, and datagrams | 1,577 with that path | 1 | that path, [`track_datagrams`](/rattle/track_datagrams) | |
| `ietf`: fetches that join or stand alone | 3,780 | 3 | SUBSCRIBE | |

864 more lines are helpers of several parts. `lite` before version 07 isn't planned for now. `moq-net` keeps those versions for clients that are deployed, so a relay on our session couldn't serve them. FETCH is one of them: 07 replaced it by ranges with an end. The rest of `ietf` isn't planned yet either. Mounts and grants of a single path aren't planned either: [our origin](/rattle/moq_origin/README.md#origins) leaves mounts out.

**What the path of `ietf` leaves out**, and what a peer sees of that:

- FETCH, PUBLISH, TRACK_STATUS, namespaces and the list of tracks are refused as `NOT_SUPPORTED`. A SUBSCRIBE that wants a fill gets the groups after it, and the fill's stream is reset after its header, as `moq-net` does with one that it can't serve. So a subscriber that joins gets no group from its middle.
- Datagrams, timestamps and compression. Nothing but the data of an object reaches the engine: its properties, which have the timestamps, are read past.
- Subgroups. It sends each group as subgroup 0, whole and in order. It stops a stream with another subgroup or one whose first object isn't the group's first, and that group is lost.
- Range filters are refused as `INVALID_FILTER`. An update may change the range, the priority and whether it is paused. It holds for the groups that start after it, and only a pause cuts those under way.
- Tokens, what a peer may do, and its paths. `session_control` should fit, but wasn't tried.
- GOAWAY is read and checked, and nothing follows from it.
- The draft has no message for a group that won't come, so a reader waits for one until the track ends. How old a group may get, and the order of groups, could now come from [`track_subscriber`](/rattle/moq_track/README.md#tracks), which `ietf_tracks` doesn't use yet.
- Drafts before 23.

**What they share:**

- `session_parts`: `half`, `pipe`, `inbox`, `cover`, `timers` and `share` know no protocol, and both sessions run on them. A `Pen` is the only way to write into a `pipe`, so no crate gets past the rules of its own messages. `share` has how many streams of a kind there may be, and whose turn it is.
- `session_streams`: the table of streams, the queue of those that have work, how many there may be of each kind, and who waits for one. It asks a role for its pipe, whether that has bytes, and whether it needs its stream any longer. Its limits are proven there, once, for any role. The roles stay an enum of each protocol, and so does what each does with its time.
- `session_edge` and `session_checks`: what Rust calls a stream or a track, and two endpoints for random scripts. The Rust tests and the models in `klaw` share [their transport](/generated/session_model.rs) too. With the table, that took 1,699 of 9,449 lines of code and 145 of 509 of AnTT out of both sessions, and 1,372 of 5,542 out of their models and tests of endpoints. What they share has 1,355, 111 and 772.
- `lite_parts` and `ietf_tracks` have the messages of each. `moq_framing` has the SETUP of either.
- `session_control`: `access` and `leave` know no protocol but how long a grant of `lite` is. Neither needs [`moq_auth`](/rattle/moq_auth), which decides for a relay what a token grants, before a session hears of it, nor [`moq_pace`](/rattle/moq_pace), which has no bitrates. `moq-net` doesn't have the first either.
- `session_tracks`: `GroupOut`, one group on its way to a peer, is the same for both but for its `Framing`, and costs `lite` nothing. Which groups went out is a `cover` in both.
- **Not shared:** the calls at the edge to Rust that go right on to the engine. Each is three lines, and a layer between would need as many. Nor is the end of a session, where each closes for its own reasons.
- **Not shareable:** what a SUBSCRIBE is. `lite` numbers its ranges, says START, END and DROP for each, and can answer several updates at once. `ietf` has one filter, answers each update by itself, says nothing of a group that won't come, and ends with a count of streams. Neither are what a group's bytes are, nor what comes in on a stream, as only `ietf` has to wait for a name before it knows whose group it is.
- The engine, the route layer, and the drivers in Rust, which only see streams and bytes.
