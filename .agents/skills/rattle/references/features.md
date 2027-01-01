# Low-level and non-advertised Rattle features

Features in the pinned Rattle checkout (`~/.cache/snek/rattle/<commit>/src/rattle`) that `GUIDE.md` and `SKILL.md` omit or only mention in passing. **Trans.** says whether `mir2rs` translates it to Rust (`yes`, `partial`, or `native` for Rattle's x86-64 binary only).

## Language and FFI

Paths below start at `$R`, the pinned `rattle/` source. A source feature still needs each operation in its MIR to translate. Rattle proves MIR, and the translators are tested.

| Need | Write or check |
|---|---|
| One cleanup on every exit | `do { work()? } finally { ticket.end() }`. The compiler copies cleanup onto fallthrough, `?`, `return`, `break` and cancellation at `await`. The cleanup can't jump out, return or await. Panic aborts without unwinding. Ordinary exits need no new operation in `mir2rs`, `mir2llvm` or `mir2llvm-tv`. See `compiler/body/README.md` and `reference/RULES.md`. |
| Keep a local type on one thread or pinned | `impl !Send for T {}`, `impl !Sync for T {}`, `impl !Unpin for T {}`. In this repo `rattle/mirtext/src/interface.rt` records the compiler's `is_send` and `is_sync` for `snek-ffi`. `!Unpin` controls moves out of pinned places. |
| Return or take `Self` through `dyn` | A call opens the existential and gives its hidden type a local scope. Rust's object-safety check doesn't apply. A `dyn Clone` can yield a clone, and `dyn PartialEq` can compare values of the **same opening**. Two arbitrary objects needn't have the same hidden type. Generic and `final` methods work too. See `tests/language/hidden`. |
| Prove a `dyn` coercion | The call can type-check while the coercion still owes `as_hidden-` goals. For `PartialEq` supply `dyn-PartialEq` (including `eq` and its laws) in `proofs/Invariants.antt`. See `compiler/proving/proof-terms/tests/examples/dyns/proofs/Invariants.antt` for the record pattern. Generated proofs refuse unboxed results of async methods through `dyn` (an async body boxes them automatically) and coercions from generic or non-`'static` types with such methods. See `compiler/proving/proof-terms/README.md`. |
| Avoid blanket bounds | `#[derive_where(Clone, Drop)]` asks nothing of type parameters. Fields must still support the operation. The built-ins are `Clone`, `Copy`, `Default`, `Drop`, `Eq`, `Hash`, `Ord`, `PartialEq` and `PartialOrd` (`compiler/resolve/src/steps/derived.rt`). |
| Derive with helper attributes | Put `#[macro_derive(attributes(error, from, source))]` on `macro_rules!` and match `derive() (…) => { … }`. Helpers follow the derive or go on fields or variants. See `docs/MACROS.md` and this repo's `rattle/thiserror/src/lib.rt`. |
| Fix layout | `#[repr(align(N))]` takes a power of two through 4096. `#[repr(C)]` keeps struct field order. `#[repr(transparent)]` stands alone on a struct with one field apart from `()` and `PhantomData`. Check C argument support separately. Nonempty enums take an integer tag such as `#[repr(u8)]` or `#[repr(i64)]` through 64 bits, no `repr(C)`. See `compiler/resolve/src/headers/type_definition/repr.rt`. |
| Tune one closure or port one module | `#[cold]` or `#[inline(always)]` goes before the closure expression (`compiler/syntax/src/parser/hints.rt`). A child module's `#![dialect(Rattle)]` restores native rules inside `#![dialect(Rust)]`. |
| Supply an extern body | A later crate's `#[unsafe(defines(path))] fn` implements the declaration in `unsafe extern "Rattle"` and owes its contract (`compiler/backend/abi/ffi/README.md`). For actual foreign code `RattleForeign.Verified.IsVerifiedBeside` makes the MIR verdict conditional on foreign functions honoring their contracts. Test those assumptions. |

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
| Fallible allocation APIs | yes | `Box::try_new_in`, `Vec::push_within_capacity` (no effects), `Vec::try_reserve*`, `BTreeMap::try_put`, `BTreeSet::try_put`, `Slots::try_with_capacity` (`try_grow` counts as `allocations`), `alloc::alloc::try_allocate_bytes`. The pinned `VecDeque` and `HashMap` have none, but [our fork's do](https://github.com/kixel-ai/rattle/issues/3). Pair with `no_more` / `fallible_allocations` to prove zero OOM aborts. |
| `core::alloc::Allocator` & `#[global_allocator]` | yes | Verified receipt-based `Allocator` (`allocate`, `deallocate`, `allocate_zeroed`, `reallocate`) on `Vec<T, A>` and `Box<T, A>`. `alloc::global_allocator!` works through `mir2rs`. |
| `arena::Arena<P>`, `arena::local::Arena<P>`, `Arena::from_block` | yes | Always-available stdlib crate `arena` (the crate name is reserved). It provides lock-free CAS `arena::Arena<P>`, single-threaded `Cell`-based `arena::local::Arena<P>`, and bare-memory `unsafe Arena::<NoParent>::from_block(start, size)`. `reset()` reclaims all blocks including leaked ones. |
| `bump::PerThread` & `heap::Heap` | native | `bump::PerThread` (unbundled global per-thread bump, `map_pages`); `heap::Heap` (verified mimalloc-style segmented slab allocator with `heap::trim` and `heap::release_kept`). |
| `Zeroable` & `Vec::zeroed` | yes | `alloc::vec::Zeroable`, `Vec::zeroed(len)`, `Vec::one_zeroed()`, `ExtendZeroed`: obtains OS zero pages lazily (>4 MiB without `memset`) under Rattle's `heap::Heap`; `mir2rs` delegates to Rust's `std::alloc::alloc_zeroed`, which may clear eagerly depending on the Rust allocator. Aborts if memory runs out: it has no fallible form, nor have `VecDeque` and `HashMap`. |

## Slices, slots, arithmetic, SIMD and verified `asm fn`

| Feature | Trans. | Path / API and caveats |
|---|---|---|
| `core::slice` fast/disjoint helpers | yes | `get_disjoint_mut` (`usize`, `Range`, `RangeInclusive` with write-back proofs), `words::{find_byte, rfind_byte}` (32-byte SIMD + SWAR with exact specs; for one search, not for a loop over a peer's bytes), `are_bytes` (injects `< 256`), `copy_chunk_at`, `split_{first,last}_chunk{,_mut}`, `array_windows`. |
| Edit a vector in place | yes | `alloc::Gap<T, A>`. `Gap::whole(vec)` starts with all items in the middle. `keep_first` and `drop_first` advance through it. `close()` returns the front, remaining middle and tail in one `Vec`. |
| Copy, fill or sort with explicit storage | yes | `core::slice::copy_run(items, source, target, count)` permits overlap and requires both ranges to fit. `fill_bytes` takes a byte slice and `fill_copies` takes `T: Copy`. In `core::slice::sort`, pass `sort_stably(items, spare, order)` a `&mut [Slot<T>]` of length `spare_len::<T>(items.len())`, or use `sort_heap(items, order)` without that buffer **on an existing heap** (`IsHeapFrom cmp items.old 0`). |
| Bulk trait fast-paths | yes | `PartialEq::{eq_in_bulk, contains_in_bulk}`, `PartialOrd::partial_cmp_in_bulk`, `Ord::cmp_in_bulk`, `Clone::{clone_in_bulk, fill_in_bulk}`. |
| `core::slot` bulk ops | yes | `from_array`, `take_array`, `move_from`, `copy_from`, `clone_from`, `clone_in_bulk`, `fill`, `fill_in_bulk`, `values`, `values_mut`, `with_slots`; `Slots::{from_vec, vacated, take}`. |
| Multi-word int & bit ops | yes | `carrying_add`, `borrowing_sub`, `carrying_mul`, `carrying_mul_add`, `lowest_one`, `highest_one`, `bit_width`, `NonZero<T>`, `FloatCast` (saturating float→int incl. `u128`/`i128`), `f64::rounded_from`. |
| `Simd` `*_faithful` & `f64::*_nearest` | yes | `Simd<f32/f64, N>` has `{exp,exp2,ln,log2,log10,sin,cos,tanh,powf}_faithful` (table-free, proved within 1 ULP; faster only with FMA on 64-bit targets, else slower than scalar calls, and it doesn't build for 32 bits) and `core::simd::Elementary`. `f64` has 19 proven-exact `*_nearest` + 4 `*_almost_nearest` transcendentals. |
| Extra `Simd` ops | partial | `strict_add/sub`, `unsafe unchecked_add/sub/mul`, `interleave`, `deinterleave`, `extract`, `resize`, `ToBytes`, `Mask::{from_bitmask, to_bitmask, first_set}`. `mir2rs` refuses MIR `gather`, `masked_load/store`, and dynamic block `swizzle`. `core::simd`'s `load_or`/`gather_or`/`swizzle_dyn_within` are scalar loops in `core` and do translate. |
| Verified x86-64 `asm fn` | native | `rattle/logic/assembly`: AnTT-generated machine code proved against the Rattle reference body. Models scalar + **BMI1/BMI2** (`pext`, `pdep`, `mulx`, `rorx`, `bzhi`), **SSE/AVX/AVX2/FMA3**, and **AVX-512** (`--processor x86-64-v4+vbmi2+vnni+vpopcntdq`: `vpdpbusd` VNNI, `vpermb`/`vpcompress*` VBMI2, `vpopcnt{d,q}`, `vpternlog`). **No** AES-NI, PCLMULQDQ, SHA-NI, ADX, `div`, calls, or constant-time guarantees. |
| MIR operations exposed by `core` | yes | `core::simd::sha256::{rounds,schedule}` computes four SHA-256 rounds or four message-schedule words with exact FIPS 180-4 contracts. `core::num::Unsigned::{carryless_mul,widening_carryless_mul,bit_deposit,bit_extract,funnel_{shl,shr}}` and `core::hint::prefetch` are also safe wrappers. `mir2rs` and `mir2llvm` translate these operations. They still refuse `gather`/`scatter` and `masked_{load,store}`. |

## Pinning, linear `Future`s and Linux syscalls (native Rattle only)

| Feature | Trans. | Path / API and caveats |
|---|---|---|
| Language pinning & linear `Future`s | native | Built-in `&pin mut T`, `pin` struct fields, `PinBox<T>`, `PinDyn`. `Future<level m>` has `fn finish(pin self)` (linear futures without `Drop`), `canceled { .. }` clauses on `async fn`/blocks (proving cancellation safety at every `.await`), and `ghost suspends` (total async loops without measures on suspending turns). `mir2rs` refuses coroutines. |
| `std::os::linux` (~205 syscalls) | native | Verified raw wrappers with `limited_to` and `io` contracts: **Landlock** (`landlock_create_ruleset`, `landlock_add_rule_{path_beneath,net_port}`, `landlock_restrict_self`; `rattle/lockdown` is the proven example, and its network rules don't cover UDP), `prctl_set_no_new_privs`, `capset`, `epoll*`, `timerfd*`, `eventfd*`, `signalfd4`, `inotify*`, `sendfile`, `splice`, `copy_file_range`, `memfd_create` + `fcntl_add_seals`, ~50 typed `setsockopt`/`getsockopt` (`SO_REUSEPORT`, `TCP_INFO`, `TCP_NODELAY`, `TCP_QUICKACK`), `getrandom`, `clock_*`. **No** `io_uring`, `sendmmsg`/`recvmmsg`, `seccomp`, `mmap`, `fork`, `execve`. |
| Vectored IO, `Signals`, `Logged` FS, DNS, zero-syscall `env` | native | `std::io::{read_vectored*, write_vectored*, send_message, receive_message}` (up to 1024 iovecs, no ancillary `cmsg` so UDP GSO stays foreign), `std::signal::Signals` (`signalfd4`), `std::fs::logged::Logged<l>` (claim-verified files), `std::net::dns::Resolver` (RFC 1035 stub resolver), `std::env` (reads `core::operations::inputs()` with zero syscalls). |
| Fallible time and environment | native | `std::time::Instant::try_now()` is partial and unconfined, returning `io::Result<Instant>` on clock access. `std::env::try_args()` copies all arguments into owned strings and reports invalid UTF-8. `std::env::var_bytes(name: &[u8])` borrows the first match as `Option<&'static [u8]>`. |

## Models and generated proofs

Read `compiler/proving/{statements,derivation,proof-terms}/README.md` for restrictions. `X`, `f`, `CALL` and `GOAL` stand for the names printed by `just check`.

| Need | Where to put it |
|---|---|
| A fact for every value, including in other crates | In `impl Model` or `impl Owns`, `ghost facts` can see `target` and `T-facts`. Prove `X-facts-by_hand` once using only other crates' stated facts. Goals see `x-facts`. Copy `tests/prover/facts/parity` for `from RattleTyping.Rules.StatedFacts use by_decoding`. |
| Compare a modeled type by its fields | `#[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]` and related derives need to recover the fields. For a nonstandard model or enum write `abbrev pub NAME-fields` in `specs/Lib.antt`. A model that forgets a compared field can't do this. See `tests/prover/derives/models`. |
| Parameterize a model | `ghost given` passes bound members or const parameters after the fields to each variant's model. It precludes recursion, levels and `facts` (`tests/prover/given`). Separately, a recursive model with a recursive field in every variant needs `ghost any` for the empty case. |
| Initialize another crate's hidden type in a static | Export `X-first_value` from `specs/Lib.antt` to describe the const result, then prove `X-first-invariants`. See `compiler/proving/proof-terms/tests/examples/constants/registry`. |
| Use a derive's postcondition | `T: Clone + ExactClone` gives `T-Clone-exact`. Derived `Default::is_default` describes fields or the default variant. Derived `Debug::shows` can describe variant and field text. Check the premises on field impls. Recursive and modeled types get no derived text guarantee. |
| Fit a slice length in `isize` | In `proofs/Invariants.antt` give `NAME-short_slices : Unit {0}` with value `tt` for the function. This extends the fact to references and aggregates containing a number or reference. Zero-sized elements can have arbitrary length. |
| Choose ghosts from generic or lifetime-bearing arguments | Move `CALL-ghosts` out of `f-given` into `f-CALL-ghosts {𝓁} : f-CALL-ghosts-given {𝓁}` in `Invariants.antt`. `CALL-ghosts-settled` checks independence from a borrow's last value. |
| Justify a termination measure | `f-loop-i-bound` in `Invariants.antt` bounds the initial measure using generics and ghosts alone. Prove `loop-i-bounded`. For recursion, `X-size-settled` proves once that a size ignores last values. See `compiler/proving/proof-terms/tests/examples/recursion/{bounded,forests}`. |
| Share a goal's context | Type the helper's facts as `needs.f-at-GOAL`. Numbered records from holes may change. For IO, `prove! { io.now ≡ io.old };` asks whether the current trace still equals the entry trace. |
| Separate test proofs | With `--tests` use `specs/ForTests.antt` (called `ForTests` in clauses), `proofs/ForTests.antt` and `Invariants/ForTests.antt` or `Impls/ForTests.antt` under their usual parents. Keep the default tactic in `proofs/Lib.antt`. See `tests/runner/README.md`. |
| Check the exact claim of a program | In `proofs/Guarantee.antt` compare `main-guarantee` from `Rattle.CRATE.contracts` with the intended claim by `refl`. This optional test catches a weakened claim. Copy `tests/programs/allowing/frugal/proofs/Guarantee.antt`. |
| Account for a racing `close` | `always_with_early_closes` and `ensures_with_early_closes` in `RattleReordering.Proofs.Claims` let a separate proof count `close` at request time. See `tests/programs/reopen/proofs/Race.antt` and the limits in `logic/reordering/README.md`, including no foreign code and trace-independent replies. |

## Contracts and higher-order code

| Need | Write or check |
|---|---|
| Combine automatic and manual steps | Keep ordinary clauses. For a `requires*` or `ensures*` call, state the resources left afterward as `f-CALL*-rest` in `proofs/Invariants.antt`. Use `from RattleChecker.Starred use RestAfterCall` and copy `compiler/proving/proof-terms/tests/examples/resources/starred`. |
| Keep the default guarantees | `total_if` can cite `bounds-end` (all bound methods end), and `panics_only_if` can cite `bounds-panic` (some may panic). `spec defaults { record { ends = …; panics = … } }` proves that custom clauses imply the usual `#[total]` guarantees. |
| Give callers a choice | Conjoin triples with `×` under `spec { λ run. … }`. A caller chooses one with the ghost argument `triple`. `main` and closures take one triple only. See `tests/programs/triples`. |
| Call through `dyn` | `CallsEnd this-call x` implies `CallsNeverPanic x` for nongeneric methods borrowing `self`. By-value methods need separate reasoning. For box destruction see `DropEnds` and `DropNeverPanics`. |
| Call `step: fn(u8) -> u8` | `step-fn` names the contract. Require `step-fn-is_total ≡ true` for a total call. Pointers of one type share a contract and flag. With ambiguous names use `the-fn` and `the-fn-is_total` for the first type. See `tests/programs/steps`. |
| Forward `f: &F` with `F: Fn(u32) -> u32` | Use `F-Fn.pre f.now x`, `F-Fn.post f.now x result` and `F-Fn.call-allows this-call f x panic` as in `tests/programs/forks`. Write `requires { ⊤ }` on a closure to keep precondition goals inside, or `ensures { ⊤ }` to suppress inference. A written `requires` precludes `Unconditional`. |
| Name captured or returned state | In `FnMut` postconditions, `after.x` is the final capture. A written `ensures` gets `keeps-x` for a named read-only capture unless it mentions `after.x`. `result-Trait` exposes ghost members of the first returned `impl Trait` when unambiguous. |
| Quantify over universes | Bind levels as in `fn f<level l, level m>()`, after lifetimes and before types. `where m >= l + 1` constrains the second. Write `Fn<m>(u8)` to pick a level. Omitted levels default to the logic level in headers and are inferred in bodies. |

## Proof modularity, type-system and compiler levers

| Feature | Trans. | Path / API and caveats |
|---|---|---|
| `core::marker::Brand` | yes | Zero-sized type for runtime-chosen ghost values: implement a methodless ghost-only trait for `Brand`; callers pick its values in `Invariants.antt`. |
| Proof separation & scoped tactics | yes | `m-default_tactic` (longest prefix wins) scopes tactics per module; `specs/Impls.antt` supplies ghost members; `proofs/Impls.antt` holds opaque law proofs (edits do not recheck downstream crates); `lemmas/` exports public lemmas; `#![total(derives)]` totals derives/constants/closures without totaling bodies. |
| Proofs by hand and `#[may_dangle]` | yes | `spec rows`, labeled `'label:` proof-by-hand blocks (`BY_HAND.md`), `#[may_dangle]`, `core::operations` raw MIR ops, `core::hint::{assert_unchecked, unreachable_unchecked, spin_loop}`, `core::mem::forget_linear`. |
| Custom `dyn` pointers | yes | `#[dyn_form]`, `#[tail_form]`, `#[tail_ref_form]` for custom `dyn`-capable smart pointers. |
| `#![dialect(Rust)]` & `std::lang::rust::native` | yes | Legacy: `just ci` refuses it outside the allowlisted files, as [VISION.md](../../../../VISION.md) rules the dialect out. Compile `.rt` files with `#![dialect(Rust)]` in Rattle's Rust dialect (panicking arith, loose traits, `cfg`) and opt back into lawful native traits selectively via `std::lang::rust::native`. |
| Native build levers (PGO, LTO, incremental) | native | `o3`, `whole_program` (LTO), `profile` (PGO), `--processor`, `rattle build --unproved --incremental/--watch`, `tools/frames` (inlined O3 profile symbols), classical axioms (`Prim.Axiom.{lem,ac}`). |

## Tools in the pinned source

These are upstream tools, outside the `snek` CLI. Read their `README.md` files before use.

| Tool | When to use it |
|---|---|
| `tools/float-constants` | Fit tables and polynomial coefficients at Chebyshev nodes with Lawson weighting. For [wasm32 without FMA](https://github.com/kixel-ai/snek/issues/608), fit for the chosen interval and check the error of the actual multiply/add sequence separately. The generator proves no approximation bound. |
| `tools/stack-depth` (native x86-64) | `stack_test` reads MIR and baseline objects. Sizes apply only to a proved `baseline = True` program. `as_baseline = True` still estimates baseline sizes. It trusts supplied recursion bounds, refuses `with_witness` and has no proof of its answers. |
| `tools/tracer` (native x86-64 Linux) | `tracer instrument` adds probes to an executable copy. `report` shows waits and the longest chain, `json` writes trace events. Inlined calls can be missed. Each run overwrites the trace. No theorem covers the instrumented copy. |

## Exports

- `&[u128]`: `[rs]` can't export a function that takes it for armv7, where Rust aligns its elements less than Rattle does, and `[c]` refuses it on every target.
- A program's `[rs]` can export a library's functions by name (`origin_judge::lag::budget` in [`moq_origin`](/rattle/moq_origin/snek.toml)), without wrappers.
