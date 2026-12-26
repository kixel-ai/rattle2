# Low-level and non-advertised Rattle features

Features in the pinned Rattle checkout (`~/.cache/rattle2/<commit>/src/rattle`) that `GUIDE.md` and `SKILL.md` omit or only mention in passing. **Trans.** says whether `mir2rs` translates it to Rust (`yes`, `partial`, or `native` for Rattle's x86-64 binary only).

## Atomics and lock-free concurrency (avoiding mutexes)

| Feature | Trans. | Path / API and caveats |
|---|---|---|
| Generic `Atomic<T>` | yes | `core::sync::atomic::Atomic<T>` (`AtomicBool`, `Atomic{I,U}{8,16,32,64,size}`, `AtomicPtr<T>`): `load`, `store`, `swap`, `compare_exchange`, `compare_exchange_weak` (never spurious), `fetch_{add,sub,and,nand,or,xor,not,max,min,update}` / `try_update`. Prefer single-owner per worker over lock-free rings where possible; target atomics at one-shot cells, counters, and audio rings. `Relaxed` is acquire-release in Rattle and `mir2rs` (up to 4.2% extra cost on ARM64; only `SeqCst` differs); bit/min/max `fetch_*` are CAS loops (`#[partial]`); 64-bit atomics require a 64-bit target theorem. |
| Atomic invariants & history protocols | yes | `AtomicInvariant { each, latest }` (`keeping_each`, `keeping_only_latest`, `keeping_either`, `updating`, `exchanging`) and `history_row` / `accessing` (see `core/tests/threads/ring`) for lock-free rings and release-acquire protocols proved by hand. |
| `KeyedOnce<K, T>` & `Suits<K>` | yes | `core::sync::{KeyedOnce, Suits}`: lock-free write-once cell whose `get()` proves `T-Suits.suits key value` with zero runtime key overhead (`Seen<K>`). |
| `SetOnce<T>` & `TakeOnce<T>` | yes | `core::sync::{SetOnce, TakeOnce}`: non-blocking atomic once-init (`set`, `set_with`, `get`, `get_mut`, `into_inner`) and single-consumer atomic take (`new`, `take`) in `core` (no futex). |
| `Once`, `OnceLock<T>`, `LazyLock<T, F>`, `Barrier` | yes | `std::sync::{Once, OnceLock, LazyLock, Barrier}`. Partial (no levels); memory-safe. |
| `os::lock` & `os::semaphore` | yes | `os::lock::RawLock` (starvation-free Dice & Kogan Fissile Lock) and `os::semaphore` (weighted reader/writer semaphore). |
| `Mutex<dyn Trait>` / `RwLock<dyn Trait>` / `ArcTail` | yes | `RefMutex`, `MutexGuardDyn`, `RefRwLock`, `RwLock*GuardDyn`, `ArcTail` / `WeakTail` (e.g. `Arc<Mutex<dyn Trait>>`). |
| `Condvar::listen` → `Listener` | yes | Call `listen()` while holding a `Leveled` mutex, `unlock()`, then `listener.wait()` — preserves leveled lock ordering, though `Listener::wait` is partial (use `std::sync::promise` for total waiting). No contract promises a wake, so copy `rattle/doorbell/src/sleepers.rt`. |
| `std::sync::promise` & `Promise::spawn` | partial | `with_brand`, `Condvar::promise` → linear `Promise<'a, B>`, `Waiter<'a, B>` (`split`, `finds_set`, `sleep`, `wait`), `Flag<B>`. `Promise::spawn` transfers debt to a spawned `FnOnce(Self) + OnAccount + Send + 'static` (`spawn` is `native` only). |
| `acquiring` / `releasing` & `OnAccount` | yes | Thread account triples (`partial_triple`, `total_triple`, `acquiring`, `releasing`, `core::marker::OnAccount`) let custom functions and closures transfer lock or promise debt across calls. |
| `std::thread::Scope::defer` (`Deferred`) | native | `Scope::defer` / `defer_without_panics` return a type-erased `Send` closure borrowing `'env` that can be sent to a long-lived worker pool while the scope waits until every `Deferred` runs or drops. Also `spawn_detached`, `spawn_endless`, `join(f1, f2)`. |
| Raw `#[thread_local] static` | yes | Zero-initialized, no drop, `unsafe` access; `mir2rs` emits zeroed `std::thread_local!` statics (`mir2rs/src/emit.rs`). |
| Ordered thread-locals (`ThreadLocal<T>`, `access::thread_local!`) | native | `os::thread_local::ThreadLocal<T>`, `std::thread_local!` with `#[uses(A, B)]` exit-order proofs, and `access::thread_local!` (`total` `replace`, usable in destructors). |

## Confinement, OOM-abort freedom and allocators

| Feature | Trans. | Path / API and caveats |
|---|---|---|
| `specs/Allows.antt` & `limited_to` | yes (MIR) | Fine-grained effect allowlists per module path (`no_more`, `heap_aborts`, `fallible_allocations`, `allocations`, `calls_named [...]`, `unrestricted`) and `spec { λ run. limited_to (..) this-clauses run }`. Can ban `panics`, `heap_aborts` (`runs_out_of_heap`), `system_calls`, `spawns`, `waits`, `wakes`, `map_pages`. |
| Fallible allocation APIs | yes | `Box::try_new_in`, `Vec::push_within_capacity` (no effects), `Vec::try_reserve*`, `BTreeMap::try_put`, `BTreeSet::try_put`, `Slots::try_with_capacity` (`try_grow` counts as `allocations`), `alloc::alloc::try_allocate_bytes`, and our `FallibleDeque` and seeded `FallibleMap` ([`rattle/fallible_collections`](/rattle/fallible_collections)) for `VecDeque` and `HashMap`. Pair with `no_more` / `fallible_allocations` to prove zero OOM aborts. |
| `core::alloc::Allocator` & `#[global_allocator]` | yes | Verified receipt-based `Allocator` (`allocate`, `deallocate`, `allocate_zeroed`, `reallocate`) on `Vec<T, A>` and `Box<T, A>`. `alloc::global_allocator!` works through `mir2rs`. |
| `arena::Arena<P>`, `arena::local::Arena<P>`, `Arena::from_block` | yes | Lock-free CAS `arena::Arena<P>`, single-threaded `Cell`-based `arena::local::Arena<P>`, and bare-memory `unsafe Arena::<NoParent>::from_block(start, size)`. `reset()` reclaims all blocks including leaked ones. Not in std bundle; copy symlinked files with `cp -RL`. |
| `bump::PerThread` & `heap::Heap` | native | `bump::PerThread` (global per-thread bump, `map_pages`); `heap::Heap` (verified mimalloc-style segmented slab allocator with `heap::trim` and `heap::release_kept`). |
| `Zeroable` & `Vec::zeroed` | yes | `alloc::vec::Zeroable`, `Vec::zeroed(len)`, `Vec::one_zeroed()`, `ExtendZeroed`: obtains OS zero pages lazily (>4 MiB without `memset`) under Rattle's `heap::Heap`; `mir2rs` delegates to Rust's `std::alloc::alloc_zeroed`, which may clear eagerly depending on the Rust allocator. Aborts if memory runs out: it has no fallible form, nor have `VecDeque` and `HashMap`. |

## Slices, slots, arithmetic, SIMD and verified `asm fn`

| Feature | Trans. | Path / API and caveats |
|---|---|---|
| `core::slice` fast/disjoint helpers | yes | `get_disjoint_mut` (`usize`, `Range`, `RangeInclusive` with write-back proofs), `words::{find_byte, rfind_byte}` (32-byte SIMD + SWAR with exact specs; for one search, not for a loop over a peer's bytes), `are_bytes` (injects `< 256`), `copy_chunk_at`, `split_{first,last}_chunk{,_mut}`, `array_windows`. |
| Bulk trait fast-paths | yes | `PartialEq::{eq_in_bulk, contains_in_bulk}`, `PartialOrd::partial_cmp_in_bulk`, `Ord::cmp_in_bulk`, `Clone::{clone_in_bulk, fill_in_bulk}`. |
| `core::slot` bulk ops | yes | `from_array`, `take_array`, `move_from`, `copy_from`, `clone_from`, `clone_in_bulk`, `fill`, `fill_in_bulk`, `values`, `values_mut`, `with_slots`; `Slots::{from_vec, vacated, take}`. |
| Multi-word int & bit ops | yes | `carrying_add`, `borrowing_sub`, `carrying_mul`, `carrying_mul_add`, `lowest_one`, `highest_one`, `bit_width`, `NonZero<T>`, `FloatCast` (saturating float→int incl. `u128`/`i128`), `f64::rounded_from`. |
| `Simd` `*_faithful` & `f64::*_nearest` | yes | `Simd<f32/f64, N>` has `{exp,exp2,ln,log2,log10,sin,cos,tanh,powf}_faithful` (table-free, proved within 1 ULP; faster only with FMA on 64-bit targets, else slower than scalar calls, and it doesn't build for 32 bits) and `core::simd::Elementary`. `f64` has 19 proven-exact `*_nearest` + 4 `*_almost_nearest` transcendentals. |
| Extra `Simd` ops | partial | `strict_add/sub`, `unsafe unchecked_add/sub/mul`, `interleave`, `deinterleave`, `extract`, `resize`, `ToBytes`, `Mask::{from_bitmask, to_bitmask, first_set}`. `mir2rs` refuses MIR `gather`, `masked_load/store`, dynamic block `swizzle`, and `sha256_*`; note `core::simd`'s `load_or`/`gather_or`/`swizzle_dyn_within` are scalar loops in `core` and do translate. |
| Verified x86-64 `asm fn` | native | `rattle/logic/assembly`: AnTT-generated machine code proved against the Rattle reference body. Models scalar + **BMI1/BMI2** (`pext`, `pdep`, `mulx`, `rorx`, `bzhi`), **SSE/AVX/AVX2/FMA3**, and **AVX-512** (`--processor x86-64-v4+vbmi2+vnni+vpopcntdq`: `vpdpbusd` VNNI, `vpermb`/`vpcompress*` VBMI2, `vpopcnt{d,q}`, `vpternlog`). **No** AES-NI, PCLMULQDQ, SHA-NI, ADX, `div`, calls, or constant-time guarantees. |
| Unexposed MIR ops | — | `Syntax.antt` already defines `carryless_mul`, `widening_carryless_mul`, `bit_deposit`, `bit_extract`, `funnel_{shl,shr}`, `prefetch`, `sha256_{rounds,schedule}`, `gather`/`scatter`, `masked_{load,store}`, but `core/src/intrinsics.rt` does not expose them yet. |

## Pinning, linear `Future`s and Linux syscalls (native Rattle only)

| Feature | Trans. | Path / API and caveats |
|---|---|---|
| Language pinning & linear `Future`s | native | Built-in `&pin mut T`, `pin` struct fields, `PinBox<T>`, `PinDyn`. `Future<level m>` has `fn finish(pin self)` (linear futures without `Drop`), `canceled { .. }` clauses on `async fn`/blocks (proving cancellation safety at every `.await`), and `ghost suspends` (total async loops without measures on suspending turns). `mir2rs` refuses coroutines. |
| `std::os::linux` (~205 syscalls) | native | Verified raw wrappers with `limited_to` and `io` contracts: **Landlock** (`landlock_create_ruleset`, `landlock_add_rule_{path_beneath,net_port}`, `landlock_restrict_self`; `rattle/lockdown` is the proven example, and its network rules don't cover UDP), `prctl_set_no_new_privs`, `capset`, `epoll*`, `timerfd*`, `eventfd*`, `signalfd4`, `inotify*`, `sendfile`, `splice`, `copy_file_range`, `memfd_create` + `fcntl_add_seals`, ~50 typed `setsockopt`/`getsockopt` (`SO_REUSEPORT`, `TCP_INFO`, `TCP_NODELAY`, `TCP_QUICKACK`), `getrandom`, `clock_*`. **No** `io_uring`, `sendmmsg`/`recvmmsg`, `seccomp`, `mmap`, `fork`, `execve`. |
| Vectored IO, `Signals`, `Logged` FS, DNS, zero-syscall `env` | native | `std::io::{read_vectored*, write_vectored*, send_message, receive_message}` (up to 1024 iovecs, no ancillary `cmsg` so UDP GSO stays foreign), `std::signal::Signals` (`signalfd4`), `std::fs::logged::Logged<l>` (claim-verified files), `std::net::dns::Resolver` (RFC 1035 stub resolver), `std::env` (reads `core::operations::inputs()` with zero syscalls). |

## Proof modularity, type-system and compiler levers

| Feature | Trans. | Path / API and caveats |
|---|---|---|
| `core::marker::Brand` | yes | Zero-sized type for runtime-chosen ghost values: implement a methodless ghost-only trait for `Brand`; callers pick its values in `Invariants.antt`. |
| `Model::{given, facts}` & `NAME-short_slices` | yes | `Model`'s `ghost facts` injects type invariants into every caller's goals automatically; `ghost given` ties models to `#[keyed_by]` / const params; `NAME-short_slices` proves `slice.len() <= isize::MAX` for non-scalar slices. |
| Proof separation & scoped tactics | yes | `m-default_tactic` (longest prefix wins) scopes tactics per module; `specs/Impls.antt` supplies ghost members; `proofs/Impls.antt` holds opaque law proofs (edits do not recheck downstream crates); `lemmas/` exports public lemmas; `#![total(derives)]` totals derives/constants/closures without totaling bodies. |
| Custom `spec`, `requires*`/`ensures*`, `#[may_dangle]` | yes | Multi-triple `spec { .. }`, `spec defaults`, `spec rows`, starred separation-logic clauses, labeled `'label:` proof-by-hand blocks (`BY_HAND.md`), `#[may_dangle]`, `bounds-end`/`bounds-panic`, `core::operations` raw MIR ops, `core::hint::{assert_unchecked, unreachable_unchecked, spin_loop}`, `core::mem::forget_linear`. |
| Custom `dyn` pointers & `#[macro_derive]` | yes | `#[dyn_form]`, `#[tail_form]`, `#[tail_ref_form]` for custom `dyn`-capable smart pointers; `macro_rules!` can emit contracts/ghost fields and `#[macro_derive(attributes(..))]` provides non-proc derives (`MACROS.md`). |
| `#![dialect(Rust)]` & `std::lang::rust::native` | yes | Compile `.rt` files with `#![dialect(Rust)]` in Rattle's Rust dialect (panicking arith, loose traits, `cfg`) and opt back into lawful native traits selectively via `std::lang::rust::native`. |
| Native build levers (PGO, LTO, incremental) | native | `o3`, `whole_program` (LTO), `profile` (PGO), `--processor`, `rattle build --unproved --incremental/--watch`, `tools/frames` (inlined O3 profile symbols), classical axioms (`Prim.Axiom.{lem,ac}`). |

## Exports

- `&[u128]`: `[rs]` can't export a function that takes it for armv7, where Rust aligns its elements less than Rattle does, and `[c]` refuses it on every target.
- A program's `[rs]` can export a library's functions by name (`origin_judge::lag::budget` in [`moq_origin`](/rattle/moq_origin/snek.toml)), without wrappers.
