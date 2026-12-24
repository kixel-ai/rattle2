# Writing native Rattle here

What the [`rattle`](../.agents/skills/rattle/SKILL.md) and [`antt`](../.agents/skills/antt/SKILL.md) skills leave out: which primitives to reach for in place of a Rust port, and how to make code both fast and provable. Read those first for syntax, invariants and goals. [PORTING.md](PORTING.md) has the plan for `moq-net`, [KUIC_PORTING.md](KUIC_PORTING.md) for `kuic`, and [AUTH_PORTING.md](AUTH_PORTING.md) for `moq-auth`.

Paths that start with `$R` are in the pinned checkout, `~/.cache/rattle2/<commit>/src/rattle`. Each Rattle block here was proven once, inside a small crate at the pinned commit, and no test repeats that.

## Work in this order

1. **Write the contract and the plainest version.** That is your oracle.
2. **Run, test and time it unproved.** `just prove --unproved path/to/bin` writes `.tmp/proofs/NAME-unproved`, which runs by `rattle/sandbox.sh --offline --proofs /proofs/NAME-unproved`. Such a build checks no index and no overflow, so a wrong one is undefined behavior and not a panic: assert each `requires` that you plan.
3. **Write the fast version under the same contract,** and compare the two.
4. **Prove once the code's shape holds still,** since each edit renames goals. `just check CRATE --only FUNCTION` tries one function in seconds and proves nothing. `just prove CRATE` gives the verdict. Name a crate that no program uses by its folder, after those below it. Verify behavioral parity against the original crate and Rattle's interpreter rather than writing mutant suites.

**Rattle's optimizer isn't what ships.** `mir2rs` hands MIR to `rustc`, so time the final claim on the generated Rust, as `just comb sim` does. What carries over, and what doesn't:

| Carries over to our Rust | Doesn't |
|---|---|
| Data layout, fewer branches, fixed-width loads, `Simd`, no bounds checks | A `&mut` that is unique: MIR passes raw pointers, so LLVM can't assume that. Copy fields to locals, and look a thing up once: [that gave more](../README.md#what-each-lever-is-worth) than `noalias` could |
| `#[inline]`, `#[inline(always)]`, `#[inline(never)]` and `#[cold]` | |
| `core::hint::select_unpredictable`, which Rattle's own compiler makes an ordinary `if` for now | |

`mir2rs` also refuses to spawn a thread (so `thread::join` too), files, the network and other system calls. Keep those in Rust.

## Primitives to reach for

### Room for values: `std::slot`

`Slot<T>` is a `MaybeUninit<T>` in safe code, with no flag. A contract sees `Option T`, so "is it full?" is a proof and not a branch. `Slots<T>` is a heap block of them, seen as `List (Option T)`. Use them for slabs, rings and buffers instead of raw pointers or `Vec<Option<T>>`.

```rattle
let mut slots = Slots::with_capacity(1);
slots.put(0, value);
slots.as_mut_slice()[0].take() // a second `take` is refused: `IsFull` is open
```

- `put`, `get`, `get_mut`, `take`, `clear` on a `Slot`; `put`, `at`, `at_mut`, `try_grow`, `into_vec` on `Slots`. `Slots::try_with_capacity` gives an `Err` where `with_capacity` aborts.
- `slot::move_within` is `memmove`. `slot::with_slots` lends a full `&mut [T]` as slots, which the closure has to fill again. `slot::empty_array()` needs no heap.
- **It never drops a value.** Whatever is full when it goes away leaks, so empty it first.
- Say which are full in a type invariant, such as `ghost packed: { len ≤ 8 × specs.AreFullIn slots 0 len }`. An invariant that mentions a `T` also owes `NAME-is_parametric`. Copy `$R/tests/programs/by_hand/slots`.

### Linearity is the default

A type with neither `Drop` nor `Copy` has to be used up, so a lost ticket, guard or reply doesn't compile. That is a proof for free: leave `Drop` off whatever mustn't be forgotten.

```rattle
#[never_panics]
pub fn redeem_all(mut tickets: Vec<Ticket>) {
    while let Some(ticket) = tickets.pop() {
        ticket.redeem();
    }
    tickets.destroy_empty();
}
```

- Plain data takes `#[derive(Drop)]`, which asks `T: Drop`. `#[derive_where(Drop)]` doesn't, as for a `PhantomData<T>`.
- `fn drop(&mut self);` with no body drops the fields, and a pattern can still take the type apart. A real body rules that out.
- `for` drops its iterator, so take linear items by `while let`.
- `Some(_) => unreachable!()` loses a linear value. Write `Some(_x) => unreachable!()`.
- Safe Rust can forget anything, so `mir2rs` refuses a public linear type. Use it inside, as [`wait`](wait/src/ticket.rt) does.

### Borrows and what a clause sees

| Where | `xs: &T` | `v: &mut T` |
|---|---|---|
| Clause | `xs.now` | `v.old` at the call, `v.new` when the borrow ends |
| Invariant | `now.xs.now` | `now.v.old` is the current value, `now.args.v.old` the one on entry |
| Measure | `now.xs` | `now.v`, the current value |

`v.new` is a prophecy: a callee that returns a `&mut` into `v` says what `v` ends as in terms of what that one ends as.

### Invariants, models and cuts

- A `ghost` field states a fact once, and every method may assume it. Prefer it to repeating a `requires`, and `mir2rs` can export such a type where it refuses a `requires`.
- `impl Model` hides the fields behind the value that callers reason about. Forget there what is only for speed, such as a cache or a hint.
- `#[keyed_by(Trait)]` lets a ghost field cite the members of a bound, as in `#[keyed_by(Ord)] struct Heap<T: Ord>`.
- `prove! { l + r < 256 };` proves a fact once, in the body, for all later goals. It never runs.
- `unsafe impl Owns` gives raw memory a meaning, and needs a proof by hand. Try `Slot` first.

### Ghost state

All of it takes no room and does nothing at run time.

| Type | For |
|---|---|
| `std::cell::Seen<T>` | A snapshot. After `Seen::of(&x)`, its `.1` is what `x` was, also in an invariant. |
| `std::algebra::Half` | Two halves that agree on a number. Keep one under a lock and one outside, and the outside knows a fact about the locked value. |
| `std::algebra::{Algebra, Element}` | The same for an algebra of your own, such as a log and its prefixes, which [`history`](history/src/lib.rt) has for any item |

A contract sees nothing in a `Cell`, a `RefCell` or a plain `Mutex`. `KeyedCell<T>` and `KeyedMutex<T>` keep a `HasKey` key of their value the same, which a contract does see. `KeyedMutex` has only `with`, and no level.

### Locks that can't deadlock

```rattle
pub fn bump() -> u32
    total_if { 1 < this-call.lock_limit }
    panics_only_if { ⊥ }
{
    let count = Mutex::with_level(0u32);
    let mut guard = count.lock();
    *guard = guard.wrapping_add(1);
    guard.unlock();
    count.into_inner()
}
```

```antt
abbrev pub bump {𝓁} : bump-given {𝓁}
bump = record { with_level-count-ghosts = record { level = some 0 } }
```

- `Mutex<T, Leveled>` and `RwLock<T, Leveled>` are taken from the highest level to the lowest. A call while one is held has to be total.
- **Never `drop(guard)`.** Through that bound it pays no debt, and `owes_nothing` stays open. End the scope, or call `guard.unlock()`, which only a `Mutex`'s guard has.
- Nothing is poisoned: `lock()` gives the guard and a thread's `join()` its value, with no `unwrap()`.
- Take what you need, unlock, and only then wake or call back.
- **A drop that locks says so,** as in `fn drop(&mut self) total_if { 4 < this-call.lock_limit };`, and so does each type that owns one. Then dropping the last `Arc` under that lock is refused, as [`hls/bugs.py`](hls/bugs.py) shows. Put each lock's level in a `ghost` field, and `auto` does the rest.
- `Weak::upgrade` isn't total, so call it under no lock with a level. Under one, keep an `Arc` to a part that has no way back, and prune by `strong_count`.
- `Condvar::wait` is never total. `std::sync::promise` is: `with_brand` gives a `Brand`, and `Condvar::promise` a `Promise` that has to be kept, a `Waiter` to sleep on and a `Flag` for the lock. Copy `$R/tests/library/promised`.

### Collections and lawful traits

- Look-ups take `K: HashKey<Q>, Q: HashQuery` or `K: OrdKey<Q>, Q: OrdQuery`, with a sized query such as `&str`, in place of `Borrow<Q>` and `Q: ?Sized`. Your own keys owe `keeps_eq` and `keeps_hash`, or `keeps_cmp`.
- To know which entry `range(..=k).next_back()` or `range(k..).next()` of a `BTreeMap` gives, call `at_or_before` or `at_or_after` of [`rattle/rangemap`](rangemap/src/one_sided.rt), or cite `yields_before` or `yields_after`. `auto` proves that such a range never panics. If its `-ends` goal is open, the key's derived `Ord` isn't `#[total]`: put that on the type. If an `is_backward` goal is, `one_sided` in the `default_tactic` proves it.
- **`HashMap::new()` has a fixed seed, so a peer can flood it.** `RandomState::new()` makes a system call, so it is `#[unconfined]` and `mir2rs` refuses it. A `BuildHasher` of your own that calls `DefaultHasher::new_with_keys` compiles, but `HashMap`'s contracts then say nothing: they ask that all hashers of a type give a key the same number. So take the keys from Rust, and look up a tag that they made: copy [`SeededState` and `Tagged`](moq_data/src/seeds.rt).

```rattle
let seeds = SeededState::new(key0, key1);
let mut index: HashMap<Tagged<Vec<u8>>, usize> = HashMap::new();
index.insert(seeds.tag(key), node);
```

- A written `Eq`, `Ord` or `Hash` proves its laws. `impl Ord for T as ByX` is a second order for one type, with no newtype.
- Generic `clone()` says nothing by default. Add `ExactClone`, or for `Copy` types call `extend_from_copies` and `resize_with_copies`. `extend_zeroed` can skip the `memset`.
- `core::slice::pairs_mut` lends the values and shows that the keys stay. `core::slice::chunk_at_mut` lends `N` items as an array. (`chunk_at_mut` isn't in `std::slice`.)
- Mark a trait's provided method `final` if no impl overrides it. Otherwise each impl proves it again.

### Numbers

- **An `as` between integers never truncates. It is a goal that the value fits.** The default tactic closes a widening `as` and a masked `(x & 0xff) as u8`. For the rest use `cast_signed` and `cast_unsigned` for a change of sign, `to_be_bytes` for bytes, and `try_from` for input.
- `+`, `-`, `*`, `<<`, `/` and `[i]` are goals too. For input from a peer, use `checked_` or `saturating_`, or parse once into a type with the bound as an invariant.
- Each operator on an `f32` or `f64` owes that the result isn't a NaN, even `x * 2.0`. `MaybeNan<f32>` and `Simd<T, N>` (up to 64 lanes) owe nothing: integer lanes wrap, and float lanes may be NaN. An integer lane's `/` or `%` by zero still panics.
- `exp2_nearest`, `log2_nearest` and their kin give the nearest float, so the answer is the same everywhere. They are slower than `exp2`.

### Allocators

`arena::Arena<P>` (lock-free CAS) and `arena::local::Arena<P>` (single-threaded `Cell`) take every block back at once (and `Arena::<NoParent>::from_block` wraps bare memory), and `bump::PerThread` is a global allocator that never frees. **Neither is in our standard library bundle,** so list it as a crate of its own: `just prove $R/library/bump path/to/crate`. `arena`'s files are links that the sandbox can't follow, so copy it first by `cp -RL`. Use `std::thread_local!`, and not `access::thread_local!` (which is total and works in destructors, for native binaries). Only `Vec` and `Box` take an allocator. `Vec::zeroed` (`Zeroable`) gets OS zero pages lazily without `memset`.

### Non-advertised low-level features

Full paths, caveats and `mir2rs` support live in [`.agents/skills/rattle/references/features.md`](../.agents/skills/rattle/references/features.md). Reach for these before reaching for a `Mutex` or `unsafe`:

- **Lock-free concurrency**: prefer single-owner per worker over lock-free rings when the architecture allows it; target atomics at one-shot cells, stats counters, and audio rings. Available primitives: generic `core::sync::atomic::Atomic<T>` (no weaker ordering than acquire/release, which cost up to 4.2% on ARM64 in one lock benchmark), `SetOnce<T>`, `TakeOnce<T>`, `KeyedOnce<K, T>` (`Suits<K>` proves `get()` satisfies a key predicate with zero runtime key storage), `AtomicInvariant` / `history_row`, `os::semaphore`, and `Condvar::listen` (wait with a `Leveled` mutex without losing deadlock freedom). `acquiring`/`releasing` + `OnAccount` transfer lock/promise debt across helper functions and closures.
- **OOM-abort freedom**: `specs/Allows.antt` (`no_more` / `fallible_allocations`) and `limited_to` can ban `heap_aborts` when paired with `Box::try_new_in`, `Vec::push_within_capacity`, `BTreeMap::try_put`, and `Slots::try_with_capacity` / `try_grow`.
- **Fast slice, math and bulk ops**: `core::slice::get_disjoint_mut`, `core::slice::words::{find_byte, rfind_byte}` (SIMD + SWAR), `are_bytes`, `eq_in_bulk` / `clone_in_bulk`, `core::slot` bulk helpers (`move_from`, `copy_from`, `fill_in_bulk`, `values_mut`), `carrying_add` / `borrowing_sub` / `carrying_mul_add`, `FloatCast`, and `Simd` `*_faithful` transcendentals (1 ULP, ~2× faster for `f32`).
- **Proof modularity**: `core::marker::Brand` (runtime-chosen ghost parameters), `Model::{given, facts}`, `NAME-short_slices`, scoped `m-default_tactic`, `proofs/Impls.antt` (opaque law proofs that don't recheck downstream crates), `#![total(derives)]`, `#[macro_derive]`, `ArcTail` (`Arc<Mutex<dyn Trait>>`), and `#[dialect(Rust)]` with `std::lang::rust::native`.
- **Native Rattle binary only** (refused by `mir2rs`): verified x86-64 `asm fn` (BMI1/BMI2, AVX2, FMA3, AVX-512 VNNI/VBMI2/VPOPCNTDQ; no AES-NI/SHA-NI/PCLMULQDQ/CT), language `&pin mut` + linear `Future::finish(pin self)` + `canceled { .. }` clauses, `Scope::defer` (borrow `'env` into a worker pool), ordered `os::thread_local!`, ~205 `std::os::linux` syscalls (Landlock, `timerfd`, `signalfd4` / `std::signal::Signals`, `sendfile`/`splice`, `sendmsg`/`recvmsg` without ancillary `cmsg` so UDP GSO/batching stays foreign, `setsockopt`; no `io_uring`/`mmap`/`sendmmsg`), `std::fs::logged::Logged`, `std::net::dns::Resolver`, and PGO (`profile`) / LTO (`whole_program`).

### Foreign calls

What `std` lacks can come from C or Rust, by an `unsafe extern` block. Each contract there is an axiom, and a verdict with one covers the MIR and not the executable. [`native_ffi.sh`](native_ffi.sh) has the steps, `snek prove --foreign`, a link and `snek prove --image FILE --axiom CRATE`, and the [README](../README.md#foreign-calls) what they cost.

- **Ask for as few clauses as you can.** A `&mut [T]` keeps its length by its type, and a `u8` needs no bound. Leave out what the caller can check, and say nothing of the foreign side's own state.
- **Test each axiom,** as [`native/tests/contracts`](../native/tests/contracts) does, and see a false one caught there. Rattle proves whatever it implies.
- Mark each `#[total]`, or its callers can't be. That is an axiom too, so nothing may block.
- A verdict refuses a callback, an export, a `dyn` and a clause about IO, and `extern "Rust"` takes no struct by value. Hide a `Box<dyn ..>` in an opaque type.

## Fast and provable: four patterns from Rattle's examples

**`chunks`: split, prove the halves, and join.** `split_at_mut` gives two disjoint `&mut` with no copy. State the claim over a chunk (`AllDone`), and prove once that a list's chunks are those of its halves. The same shape fits a buffer with a published front and a writable rest. Its threads don't translate, but the proof is the same with none.

**`zlib`: guess freely, and check in one place.**

- A search or a heuristic needs bounds and an end, and no `ensures`. Only a narrow sink, whose `requires` asks for validity, can emit. A bad guess then costs speed and never correctness.
- Check the slack once, run a fixed-width loop, and leave the rest to a simple tail in a function of its own:

```rattle
#[total]
pub fn mask(bytes: &mut [u8], word: u64) {
    let mut at = 0;
    'words: while bytes.len() - at >= 8 {
        let chunk: &mut [u8; 8] = chunk_at_mut(bytes, at);
        *chunk = (u64::from_le_bytes(*chunk) ^ word).to_le_bytes();
        at += 8;
    }
    let key = word.to_le_bytes();
    'tail: while at < bytes.len() {
        bytes[at] ^= key[at % 8];
        at += 1;
    }
}
```

```antt
abbrev pub mask {𝓁} : mask-given {𝓁, _}
mask = record {
  words = λ now. now.at ≤ length now.bytes.old;
  words-measure = λ now. length now.bytes - now.at;
  tail = λ now. now.at ≤ length now.bytes.old;
  tail-measure = λ now. length now.bytes - now.at;
}
```

- `auto` proves the rest of that. `>= 7` in place of `>= 8` leaves `chunk_at_mut`'s `requires` open.
- With no branch: always write, and move on by 0 or 1. `tokens[count] = x; count += more;` needs one spare slot and `more ≤ 1`.
- Copy the fields of a `&mut self` to locals before a hot loop, and write them back after it.
- Put wide loads and stores (`load64`, `store16`) in a small crate, each with one contract. Copy `$R/examples/zlib/bytes`.

**`ray_tracer`: claim a tolerance, and not bits.** `Near size error a x` says that the float `a` stands for the real `x`. Prove one lemma for each operation, and compose them. Wrap lanes in a `Copy` struct with a `Model` (`lanes/src/floats.rt`), and lay out data as arrays of structs of eight lanes. Use `Simd` and not `asm fn`, whose machine code is only for x86-64.

**`rounding`: keep rare cases out of line.** A rare fix-up goes in a `#[cold] #[inline(never)]` function, so that it stays a branch that is predicted and not a select that the result waits for. Our Rust has the same attributes, but `rustc` decides on its own, so look at what it made.

## Proofs that scale

- **Split crates at about 1,000 lines.** Every edit proves the whole crate again, and one of 3,000 generated functions takes over half of a step limit that can't be raised. Derives and closures count too.
- A declaration has 50,000,000 steps, and a tactic call 10,000,000 (`steps n` at its end raises that). Hitting one says nothing of the goal. Cut the answer into typed steps with `only (..)`.
- `abbrev pub` lets clauses and tactics see inside. Use `unfoldable pub` for a large definition, with `unfolding NAME` where it matters. A plain `pub` is shut outside its file.
- Label every loop. `'scan: while` names its fields `scan` and `scan-measure`, whatever its condition becomes.
- In a large `match`, write `=> return x`, so that the arms don't join.
- Put the mathematics in lemmas that cite no goal, and add those to the `default_tactic`.

## Pitfalls

| You write | What happens |
|---|---|
| `Some LIMIT ↦ ⊤` in a clause | `LIMIT` is a fresh variable that matches anything. Write `result ≡ Some types.LIMIT`. |
| `a - b` on `ℕ` | It stops at 0, so state `b ≤ a` as well. |
| `a+b`, `[1, 2]` in AnTT | `a+b` is one name. Write `a + b` and `[ 1, 2 ]`. |
| `#[never_panics]` on a generic function | It assumes that every method of its bounds never panics, and each caller owes that. If it calls none, write `panics_only_if { ⊥ }`. |
| `xs.iter().map(\|x\| v.push(*x))` | A captured `&mut` is lost to the proof. Use a `for` loop. |
| An index loop where `for x in xs` would do | `now.x-iterator` is the list that is left, which `auto` handles by itself. |
| `antt` by hand, with an old cache | AnTT has accepted false statements from a stale cache. `just prove` starts each step without one, and only `just check`, which proves nothing, keeps one. Don't go around them. |
| `Relaxed` | It acts as an acquire or a release, so it can cost more on ARM64. |
