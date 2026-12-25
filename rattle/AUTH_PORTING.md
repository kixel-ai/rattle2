# Porting sans-IO `moq-auth` to native Rattle

A trial of what stops [Rattle](https://github.com/anthropics/rattle) from taking `moq-auth`'s claims, grants, paths, wire decisions, rates and leases, what it would leave to prove, and which authorization theorems to aim for.

**The port is done:** [`moq_auth`](moq_auth), with all seven theorems below and the contracts on leases and the wire proven. [The README](/rattle/moq_auth/README.md#authorization) says what is proven and what is only tested.

The rest of this file is from the trial before it, which shipped no port and no proof. Every "proves" below is about a throwaway slice on stand-ins, which isn't in this repository.

## Result

- **Port it.** With proc macros, tests and serde gone, the slice needs one edit to compile in Rattle's Rust dialect, and four more kinds of edit to compile as native Rattle.
- **Panic freedom is nearly free.** The mechanical migration leaves 29 of 150 functions open under `#![never_panics]`. The same code in native idiom leaves **none**, with the default tactic and no proof by hand.
- **The work is in the prefix sets.** The lease and link contracts we tried also prove by themselves. What needs real proofs is that `Prefixes` means what it says: its order, how it reduces, `covers`, `rooted` and `rebase`.
- **We found no panic that a peer's path, a token's claims or an auth server's grant can cause** in these modules.

## Scope

- **Source:** `moq-dev/moq` at `f202ec52f4ed79b1f88422e94bfc18b2d07e5789`, `rs/moq-auth` 0.22.3 with no features. Its [`path/strip.rs`](https://github.com/moq-dev/moq/blob/f202ec52f4ed79b1f88422e94bfc18b2d07e5789/rs/moq-auth/src/path/strip.rs) and `kixel-net`'s `path/parts.rs` are byte for byte what [`paths`](paths/README.md) proves.
- **Rattle:** `3237c1496bb7566637d2bacf51c67d8c984d4e56`, only inside [`sandbox.sh`](sandbox.sh) `--offline`, on x86-64 Linux.
- **The slice:** 162 functions in three crates.

| Crate | Functions | What it is |
|---|---:|---|
| `moq_auth` | 100 | `claims`, `grant`, `path`, `rate`, `lease`, and `access`, `refusal`, `tier` and `token_id`, which they need. A script deleted proc macros, tests and what is generic over serde. By hand: `error`, the decisions of `wire`, and `lease`'s clock. |
| `moq_net` | 50 | `kixel-net`'s `parts` and `prefix`, by the same script, and a `Path` with one representation |
| `kio` | 12 | Stand-ins for `Shared`, `Instant` and `Wall`. The clock always reads zero, and a poll that isn't ready parks nothing. |

`lease`'s clock is behind the `client` feature. We took `Clock::new`, what `poll_due` decides, and `failed`, with the time and the jitter as arguments. The timers and `reported` weren't tried. Neither was `mir2rs`, so nothing here says that it can translate the result.

## 1. What stops Rattle

### Proc macros

The unmodified crate stops at its first proc macros, in either dialect.

| Macro | Where | What to do |
|---|---|---|
| `Serialize`, `Deserialize`, `#[serde(..)]` | `access`, `claims`, `grant`, `rate`, `refusal`, `token_id`, `wire` | Keep in thin Rust |
| `#[serde_with::skip_serializing_none]`, `#[serde_as]` | `wire`, `refusal` | The same |
| `thiserror::Error` | `error`, `rate`, `refusal`, `token_id` | [`rattle/thiserror`](thiserror/src/lib.rt) derives it. The port wrote `Display`, `Error` and `From` by hand |
| `kio::wrapper` | 4 `poll_*` in `lease`, only with `async` | Goes away with the feature |

### The language and the library

These are all that was left. Lines are of the source above. Number 6 is only in our stand-in, and 7 stops a proof and not the compiler.

| # | Dialect | Where | Rattle says | Edit |
|---|---|---|---|---|
| 1 | Both | `rate.rs:17` | `only a const fn can be called here`: `Option::expect` is a trait's method | `match` with a `panic!` arm |
| 2 | Native | `token_id.rs:64` | `this has no size`: `type Target = str` | Delete the `Deref`, and call `as_str()` |
| 3 | Native | `prefix.rs:155` | `a value that can't be dropped is lost here` | Return `impl Iterator<Item = &str> + Drop` |
| 4 | Native | `prefix.rs:382`, `398` | `I::IntoIter doesn't implement Drop` | `where I: IntoIterator<..> + Drop, I::IntoIter: Drop` |
| 5 | Native | `claims.rs:168`, `174` | The same, of an `impl IntoIterator` | Name the parameter, or take a `Prefixes` |
| 6 | Native | `kio`'s stand-in | `MutexGuard<T> has no method unwrap` | Delete the `unwrap`, as nothing is poisoned |
| 7 | Proof | `prefix.rs:172` | `this impl owes Ord's total`, and five more laws | Delete `Ord` and `PartialOrd`, and sort by `order` |

**Number 7 is the one that matters.** Nothing above `Prefix` can be proven until its written `Ord` is, and the port doesn't need the impl: sorting and searching take `order` as a closure. The laws come back in [section 5](#5-the-theorems), as lemmas about `order`.

### Gaps in `just migrate`

The trial found three, which `just migrate` has closed since. We haven't run the trial again.

- **It kept tests.** 39 of the 47 errors that it stopped at were `#[kio::test]` in test modules. It now drops them.
- **It took one crate with no dependencies.** We ran its steps (`migrate strip` and `drops`) for each crate, and then Rattle on all three. Now `--dep` names them.
- **`bounds` couldn't bound an `impl Trait` or `I::IntoIter`,** so numbers 3 to 5 are by hand. Now it does.

`strip` and `drops` did the rest: 24 types got `#[derive(Drop)]`.

### Using `paths`

`moq_auth` and `moq_net` can both stand on it, after three edits, with which it still proves:

- `strip_prefix` and `is_segment` become `pub`.
- `Parts` gets `Drop`, or no caller can stop early.

## 2. The boundary

| Thin Rust | Native Rattle |
|---|---|
| `axum`, `reqwest`, `tokio`: `client`, `serve` | |
| `jsonwebtoken`, `base64`, `pkcs8`: `key`, `set`, `algorithm`. Signatures, `kid` lookup, and the check of `exp` and `nbf`. | `Scope::allows`, `Claims::{validate, authorize}` |
| serde: reads a document's fields, refuses unknown ones, `null` and arrays | `Grants::decode`, `alias::{read, written}`, `link`, seconds to `Wall` and back |
| Reading the clock and the random jitter | `Grant::validate(now)`, `Clock::{new, due, failed}` with both as arguments |
| `kio::Shared`, wakers, `Drop` of `Producer` and `Consumer` | `State::{end, renew}` and the re-check flag, on `&mut self` |
| `Display` of errors with a cause, `Debug` of `Grant` | Error enums |

- **Read the `Instant` first, then the `Wall`, and pass that one pair to both `Grant::validate` and the deadline.** `Grant::deadline` reads them in that order, so that a pause shortens the grant. A later `Instant` with an older `Wall` would extend it, and the contract on `Clock::deadline` would still hold. No proof here covers the order: it is trusted Rust.
- **No hash map is inside.** `mounts` is a `BTreeMap`. If `set` moves in later, its `kid` index needs a [`SeededState`](GUIDE.md#collections-and-lawful-traits) with keys from Rust, and so do the session tables in `serve`. Neither is worth moving now: a wrong `kid` only picks a key whose signature then fails.
- **serde stays trusted.** That an unknown field is refused is `deny_unknown_fields`, which no proof here would cover, and it is what stops a misspelled `root` from widening a token. Keep moq's fuzz targets and corpus on it.

## 3. What `#![never_panics]` asks

**Static** counts functions with an unchecked operator, an index, an integer `as` or a call that can panic, as in [PORTING.md](PORTING.md#41-static-per-module-proof-obligation-census). **Migrated** and **native** are what `rattle theorem --trial` leaves open with `auto` as the only tactic.

| Module | Functions | Static | Migrated | Native |
|---|---:|---:|---:|---:|
| `claims` | 16 | 0 | 2 | 0 |
| `grant` | 12 | 0 | 2 | 0 |
| `path`, `path/strip` | 4 | 2 | 1 | 0 |
| `wire` | 8 | 1 | 5 | 0 |
| `rate` | 5 | 0 | 0 | 0 |
| `lease` | 27 | 4 | 4 | 0 |
| `lease`'s clock | 4 | 1 | 1 | 0 |
| `access`, `error`, `refusal`, `tier`, `token_id` | 24 | 0 | 0 | 0 |
| **`moq_auth`** | **100** | **8** | **15** | **0** |
| `path` | 4 | 1 | 1 | 0 |
| `path/parts` | 7 | 4 | 3 | 0, by `paths` |
| `path/prefix` | 39 | 6 | 10 | 0 |
| **`moq_net`** | **50** | **11** | **14** | **0** |

"Migrated" counts closures and derived impls by themselves, so a function can count twice. `kio`'s stand-in had 2 more, both about its generic poll and its `Debug`.

**Counting syntax is a poor guide here.** It predicts 8 for `moq_auth`, and 7 of those are open. The other 8 come from calls that only a contract shows may panic. PORTING.md's modules are mostly arithmetic, where the two agree.

| Open in | Why | What closed them |
|---|---|---|
| 7 | `collect` and closures over a generic or our own iterator | A `for` loop, then `Prefixes::from_vec` |
| 8 | `a + b` on lengths and counters | `saturating_add`, or count down from `MAX_PARTS` |
| 6 | An index into a `str` or slice | `paths`, and joining segments in place of cutting |
| 3 | `Iterator::count` on `Parts` promises nothing | A loop, `depth` |
| 3 | `format!` of a type whose `Display` may fail | Format its `as_str()`, or leave the cause out |
| 2 | `expect("waited for a close")` | `let Some(..) else { return Poll::Pending }` |
| 1 | `Duration::mul_f64` | Jitter in thousandths, `saturating_mul`, then `/ 1000` |
| 1 | `Debug` of a `BTreeMap` | No `Debug` on `Grant` and what holds it |
| 1 | `Vec::splice` | `Prefixes::from_vec` |

The first column counts functions, and 3 of the 29 have two causes.

**How far to trust the zero.**

- The whole of `just prove` passes on it too, and not just the trial.
- Four bugs planted in the migrated slice and six in the native one are all refused.
- Both native versions answer as the Rust does on every string of up to 5 characters for parsing and up to 3 for the rest, over four characters: 537,174 answers. With a wrong `Prefix::contains` they don't.
- It is about panics only. **Under `#![total]`, 16 functions are open:** 12 that walk a path, since [`paths`](paths/README.md) leaves termination unchecked, `from_iter` over any iterator, and 3 that lock a `Mutex` with no level.
- It rests on the stand-in for `kio`, and says nothing of running out of memory.

## 4. Panics from untrusted input

We read each `unwrap`, `expect`, index, slice and unchecked operator outside tests in the modules above. None can be reached by a peer's path, a token's claims or an auth server's grant.

| Site | Why it holds |
|---|---|
| `path.rs:17`, `rest[i + 2..]` | `rest.get(i + 1)` was there |
| `path/strip.rs:14`, `rest[1..]` | `rest` starts with `/`. Proven in `paths`. |
| `prefix.rs`, the slices of `rebase` and `covering` | Each ends where a segment does |
| `prefix.rs`, the index in `contains` | The path is longer than its prefix there |
| `lease.rs:268`, `321`, `442`, `expect` | `poll` is ready only after the check, and keeps the lock from then on |
| `lease.rs:402`, `expect` | Only on a lease that was just made (`client`) |
| `lease.rs:249`, `454`, `+= 1` | A `u64`, one for each call |
| `wire.rs`, seconds rounded up | A `Wall` ends in 2554 |
| `lease.rs`, the backoff | At most 2^16 seconds before the cap, and a jitter from 0.75 to 1.25 |
| `rate.rs:17`, `expect` | A constant |

- `kio`'s locks ignore poison. `serve` unwraps three `std` locks, and stays in Rust.
- The client reads at most 1 MiB of a grant. We didn't check what bounds a token before it is verified.

## 5. The theorems

`grants S p` says that some member of the set `S` starts the path `p`, segment by segment, where `partition` of [`paths`](paths/proofs/Agreement.antt) gives the segments. `r ++ q` joins two paths.

### Prefix confinement and delegation

| # | Theorem | Tested on |
|---|---|---:|
| 1 | `Prefix::matches` is "starts with", by segments | 9,889 |
| 2 | `covers A B` is true exactly if `grants B p → grants A p` for all `p` | 18,225 |
| 3 | `rooted S r = Ok T` implies `grants T (r ++ q) ↔ grants S q`, and `T` grants nothing outside `r` | 742,798 |
| 4 | `grants (rebase S r) q ↔ grants S (r ++ q)` | 1,167,560 |
| 5 | `reduce` (collecting, `insert`) grants what its members did | 136,242 |
| 6 | `authorize claims path = Ok it` implies `grants it.publish q ↔ grants claims.publish (path ++ q)` from the claims' root, and the same for `subscribe` | 717,784 |
| 7 | `allows scope claims` and `authorize claims path = Ok it` imply that whatever `it` grants, `scope` does, **in the same role** | 286,442 |

**In the trial, all seven were tested and none was proven.** Now [`kixel_net`](kixel_net/src/prefix.rt) proves 1 to 5 and [`moq_auth`](moq_auth/src/claims.rt) 6 and 7. We ran moq's own code against a separate splitter on short strings over `a`, `b`, `.`, `/` and `\`, and four planted mistakes, in `contains`, `rebase`, `strip_prefix` and the roles of `allows`, each fail it. For number 2 it compares members and not paths. **Don't leave out number 5:** without it our test passed a `contains` that drops `aa` beside `a`.

Prove them in this order:

1. **`order` is a total order on segment lists,** and a member's subtree comes right after it. This replaces the six laws of `Ord`, and is the largest proof.
2. **The invariant of `Prefixes`:** sorted by `order`, and no member starts another. `from_vec` makes it, and theorem 5 says that it loses nothing. State it as a `ghost` field, so that each method may use it.
3. **`covering` finds a member if one starts the path.** This needs 1 and 2, and gives theorems 1 and 2.
4. **Theorems 3 and 4,** by induction on segments. `agreement` and `aligned_implies_prefix` already split a path at a prefix.
5. **Theorem 6** from `strip_prefix`'s contract in `paths`, one case for each way that `path` and the root overlap. **Theorem 7** follows from 2, 3 and 6.

`normalize` and `strip_prefix` disagree in one known case, which [`paths`](paths/README.md#argument-for-all-strings) calls `Remainder`: a final separator leaves an empty part. `authorize` normalizes both sides first, so state theorem 6 over normalized paths.

**A malformed root doesn't always fail closed.** `rooted` refuses it for a set that isn't empty, so `allows` is false, and so does `authorize` from a path above the root. But at the root or beneath it, `authorize` uses `rebase`, which never parses the root: with root `demo/*` and `publish: [""]`, moq's own code refuses the path `""` and grants all of `demo/*`, read literally. A key with a scope refuses such a root, through `allows`. Without one, `Key::sign` refuses a stray `\` but not a `*`, and `Key::verify` checks neither. A port must keep that, or check the root first and say that it differs.

### Leases and the wire

We wrote these as contracts on the slice. **`auto` proved each with no help, on the stand-in clock,** and refused each of six bodies that we broke, one in each function but `renew`. `just prove` passes on them too.

| Function | Contract |
|---|---|
| `Clock::deadline` | If it gives an instant, that is `now + (expires - wall)`, where a past expiry counts as now. That `now` was read before `wall` is assumed. |
| `Clock::due` | Once the expiry has come, the answer is `Expired`, also if a re-check is due. Neither it nor `failed` moves the expiry. |
| `Clock::failed` | With a jitter of at most 1,250 thousandths, the delay is at most 75 seconds |
| `State::end` | The first reason stays. The grant doesn't change. |
| `State::renew` | After the end, the grant doesn't change |
| `link` | A link whose `peer` is false is an error, and a link is never read as another |
| `Grant::validate` | A valid grant with a re-check has an expiry |

- **"No expiry" has two causes.** `deadline` gives `None` if the grant has none, and also if the expiry is past the clock's range. The contract above says nothing of the second. A port should tell the two apart.
- **Not covered:** that a driver polls `due` at all, and that a session stops when its lease does. Those are in Rust.
- `Rate::from_bps` should carry its bound (`0 < bps < 2^53`) as an invariant, so that no caller proves it.

## 6. In what order

| Step | Functions | Needs |
|---|---:|---|
| 1. Export `strip_prefix`, `is_segment` and a `Parts` with `Drop` from `paths`, and prove that it ends | | |
| 2. `Prefix` and `Prefixes`, with theorems 1 to 5 | ~40 | 1. [`kixel_net`](/rattle/kixel_net) has `kixel-net`'s prefixes, without those theorems, so share that crate. |
| 3. `rate`, `tier`, `token_id`, `refusal`, `access` | ~30 | |
| 4. `claims`, `path` and the decisions of `wire`, with theorems 6 and 7 | ~30 | 2, 3 |
| 5. `Grant::validate`, the lease's clock and state, with the contracts above | ~40 | 3, and a clock compared with `kio`'s |

All of it is one or two crates, far below what Rattle can prove at once: proving the slice took seconds. The counts are from the slice.

Before step 4 ships, run moq's own `claims/algebra.rs` and `corpus.json` on the translation, as [`kongest`](/rattle/kongest/README.md#inside-moq) does.
